//! DrawingML spreadsheet drawings (`xl/drawings/drawingN.xml`): anchors, pictures, shapes,
//! equations and chart frames.
//!
//! An equation is written as `mc:AlternateContent`: the `a14` choice is a text box holding the
//! equation as Office Math (`a14:m`), the fallback the same text box holding the LaTeX as plain
//! text. Both carry the source in `descr="gridcraft:latex:…"`, which wins on reading; without it,
//! Office Math in the subset `omml` reads is converted back to LaTeX.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::sync::Arc;

use gridcraft_core::{CellRef, MAX_COLS, MAX_ROWS};
use gridcraft_model::{
    Anchor, AnchorEnd, AnchorMode, CameraTool, Color, DiagramFrame, DrawingHyperlink, DrawingIdentity, GeometryPath, Image, KeptDmlColor, LineDash,
    ObjKind, ObjRef, PathCommand, PathShade, PictureBorder, PictureLocks, Shape, ShapeFormat, ShapeGeometry, ShapeKind, ShapeTextAlign,
    ShapeTextAnchor, ShapeTextAutofit, ShapeTextHorzOverflow, ShapeTextVert, ShapeTextVertOverflow, ShapeTextWrap, Sheet, Theme, Workbook,
};

use crate::IoError;
use crate::read::Ctx;
use crate::tables::EMU_PER_PX;
use crate::xml::{El, esc, esc_attr};

mod blip_ext;
pub use blip_ext::write as write_blip_ext;
mod ink;
mod kept_text;
mod line_effects;
pub(crate) mod shape_style;

/// The chart's own theme is optional and stays opaque (ECMA-376 Part 1 §14.2.8).
fn read_theme_override(cx: &mut Ctx<'_>, chart_part: &str) -> Result<Option<Arc<Vec<u8>>>, IoError> {
    let Some(rel) = cx.pkg.rels(chart_part)?.into_iter().find(|r| r.kind == "themeOverride" && !r.external) else {
        return Ok(None);
    };
    match cx.pkg.read_optional_limited(&rel.target, 4 * 1024 * 1024) {
        Ok(Some(bytes)) if valid_theme_override(&bytes) => Ok(Some(Arc::new(bytes))),
        Ok(None) => Ok(None),
        Ok(Some(_)) => {
            cx.warn(format!("chart theme override {} was dropped: invalid XML or root element", rel.target));
            Ok(None)
        }
        Err(e) => {
            cx.warn(format!("chart theme override {} was dropped: {e}", rel.target));
            Ok(None)
        }
    }
}

fn valid_theme_override(bytes: &[u8]) -> bool {
    use quick_xml::events::Event;

    // The general XML reader recovers truncated parts. Overrides must instead be complete
    // documents, with one root, matching end tags and bounded nesting.
    let data = crate::xml::to_utf8(bytes);
    let mut reader = quick_xml::Reader::from_reader(data.as_ref());
    let mut depth = 0usize;
    let mut seen_root = false;
    loop {
        match reader.read_event() {
            Ok(Event::Empty(e)) if depth == 0 => {
                if seen_root || e.local_name().as_ref() != "themeOverride" || e.attributes().any(|a| a.is_err()) {
                    return false;
                }
                seen_root = true;
            }
            Ok(Event::Start(e)) if depth == 0 => {
                if seen_root || e.local_name().as_ref() != "themeOverride" || e.attributes().any(|a| a.is_err()) {
                    return false;
                }
                seen_root = true;
                depth = 1;
            }
            Ok(Event::Start(e)) => {
                if e.attributes().any(|a| a.is_err()) {
                    return false;
                }
                depth = depth.saturating_add(1);
                if depth > 256 {
                    return false;
                }
            }
            Ok(Event::Empty(e)) if e.attributes().any(|a| a.is_err()) => return false,
            Ok(Event::CData(_) | Event::GeneralRef(_)) if depth == 0 => return false,
            Ok(Event::End(_)) => depth = depth.saturating_sub(1),
            Ok(Event::Text(t)) if depth == 0 && !t.as_bytes().iter().all(u8::is_ascii_whitespace) => return false,
            Ok(Event::Eof) => return seen_root && depth == 0,
            Err(_) => return false,
            _ => {}
        }
    }
}

// ---------------------------------------------------------------- reading

fn emu_px(v: Option<i64>) -> f32 {
    v.map(|e| (e as f64 / EMU_PER_PX).clamp(-1e7, 1e7) as f32).unwrap_or(0.0)
}

pub(crate) fn marker(e: &El) -> (CellRef, f32, f32) {
    let num = |n: &str| e.child(n).and_then(|c| c.text.trim().parse::<i64>().ok());
    let col = num("col").unwrap_or(0).clamp(0, MAX_COLS as i64 - 1) as u32;
    let row = num("row").unwrap_or(0).clamp(0, MAX_ROWS as i64 - 1) as u32;
    (CellRef::new(row, col), emu_px(num("colOff")).max(0.0), emu_px(num("rowOff")).max(0.0))
}

fn ext_px(e: Option<&El>) -> (f32, f32) {
    match e {
        Some(x) => (emu_px(x.attr_i64("cx")).max(0.0), emu_px(x.attr_i64("cy")).max(0.0)),
        None => (0.0, 0.0),
    }
}

fn read_anchor(a: &El, sheet: &Sheet) -> Option<Anchor> {
    match a.name.as_str() {
        "twoCellAnchor" => {
            let (cell, dx, dy) = marker(a.child("from")?);
            let (to, tdx, tdy) = a.child("to").map(marker).unwrap_or((cell, dx, dy));
            let x1 = sheet.col_left(cell.col) + dx as f64;
            let y1 = sheet.row_top(cell.row) + dy as f64;
            let x2 = sheet.col_left(to.col) + tdx as f64;
            let y2 = sheet.row_top(to.row) + tdy as f64;
            // Excel stores "Move and size with cells" as a plain twoCellAnchor, "Move but don't
            // size" as editAs="oneCell", and "Don't move or size" as editAs="absolute".
            let mode = match a.attr("editAs") {
                Some("absolute") => AnchorMode::Absolute,
                Some("oneCell") => AnchorMode::MoveOnly,
                _ => AnchorMode::MoveAndSize,
            };
            // A "move and size" object whose far marker sits in a hidden line keeps that marker, so
            // unhiding the line gives the object its size back.
            let hidden_end = (mode == AnchorMode::MoveAndSize && (sheet.is_row_hidden(to.row) || sheet.is_col_hidden(to.col))).then_some(AnchorEnd {
                cell: to,
                dx: tdx,
                dy: tdy,
            });
            Some(Anchor { cell, dx, dy, width: (x2 - x1).max(0.0) as f32, height: (y2 - y1).max(0.0) as f32, mode, hidden_end })
        }
        "oneCellAnchor" => {
            let (cell, dx, dy) = marker(a.child("from")?);
            let (width, height) = ext_px(a.child("ext"));
            Some(Anchor { cell, dx, dy, width, height, mode: AnchorMode::MoveOnly, hidden_end: None })
        }
        "absoluteAnchor" => {
            let pos = a.child("pos");
            let x = emu_px(pos.and_then(|p| p.attr_i64("x"))).max(0.0) as f64;
            let y = emu_px(pos.and_then(|p| p.attr_i64("y"))).max(0.0) as f64;
            let col = sheet.col_at(x);
            let row = sheet.row_at(y);
            let (width, height) = ext_px(a.child("ext"));
            Some(Anchor {
                cell: CellRef::new(row, col),
                dx: (x - sheet.col_left(col)).max(0.0) as f32,
                dy: (y - sheet.row_top(row)).max(0.0) as f32,
                width,
                height,
                mode: AnchorMode::Absolute,
                hidden_end: None,
            })
        }
        _ => None,
    }
}

/// A picture's `a:srcRect` (ECMA-376 Part 1 §20.1.8.55) as the fractions cut off its left, top,
/// right and bottom. The attributes are ST_Percentage in thousandths of a percent (100000 is the
/// whole picture), negative for an outset; a missing or unreadable one is 0. Kept within -10..1.
fn src_rect(e: Option<&El>) -> [f32; 4] {
    let Some(e) = e else { return [0.0; 4] };
    ["l", "t", "r", "b"].map(|k| {
        e.attr(k).and_then(|v| v.trim().parse::<f64>().ok()).filter(|v| v.is_finite()).map_or(0.0, |v| (v / 100_000.0).clamp(-10.0, 1.0) as f32)
    })
}

/// `a:srcRect` for a crop, with only the sides that are cut (or outset); empty when none is.
fn src_rect_xml(crop: &[f32; 4]) -> String {
    let mut out = String::new();
    for (k, c) in ["l", "t", "r", "b"].into_iter().zip(crop) {
        let v = if c.is_finite() { (f64::from(*c) * 100_000.0).round() as i64 } else { 0 };
        if v != 0 {
            let _ = write!(out, " {k}=\"{v}\"");
        }
    }
    if out.is_empty() { out } else { format!("<a:srcRect{out}/>") }
}

/// Colour of a DrawingML colour choice inside `e` (e.g. a `solidFill`).
pub fn dml_color(e: &El) -> Option<Color> {
    if let Some(c) = e.child("srgbClr").and_then(|c| c.attr("val")) {
        return Color::from_hex(c);
    }
    if let Some(c) = e.child("sysClr").and_then(|c| c.attr("lastClr")) {
        return Color::from_hex(c);
    }
    if let Some(c) = e.child("schemeClr").and_then(|c| c.attr("val")) {
        let i = match c {
            "bg1" | "lt1" => 0,
            "tx1" | "dk1" => 1,
            "bg2" | "lt2" => 2,
            "tx2" | "dk2" => 3,
            "accent1" => 4,
            "accent2" => 5,
            "accent3" => 6,
            "accent4" => 7,
            "accent5" => 8,
            "accent6" => 9,
            "hlink" => 10,
            "folHlink" => 11,
            _ => return None,
        };
        return Some(Color::Theme(i, 0));
    }
    None
}

/// Colour of a DrawingML colour choice inside `e`, like [`dml_color`], with the `shade` and
/// `tint` children of `a:srgbClr` / `a:schemeClr` applied in document order. A transformed colour
/// is resolved against the theme colours (lt1, dk1, lt2, dk2, accent1..6, hlink, folHlink) to RGB;
/// an untransformed one is returned as [`dml_color`] reads it.
pub(crate) fn dml_color_resolved(e: &El, theme: &[u32; 12]) -> Option<Color> {
    let base = dml_color(e)?;
    let el = if e.child("srgbClr").is_some_and(|c| c.attr("val").is_some()) {
        e.child("srgbClr")
    } else if e.child("sysClr").is_some_and(|c| c.attr("lastClr").is_some()) {
        None
    } else {
        e.child("schemeClr")
    };
    let Some(el) = el else { return Some(base) };
    let transforms: Vec<(bool, f64)> = el
        .children
        .iter()
        .filter(|c| c.name == "shade" || c.name == "tint")
        .filter_map(|c| {
            let v = c.attr("val")?.trim().parse::<f64>().ok().filter(|v| v.is_finite())?;
            Some((c.name == "shade", (v / 100_000.0).clamp(0.0, 1.0)))
        })
        .collect();
    if transforms.is_empty() {
        return Some(base);
    }
    let rgb = match base {
        Color::Rgb(v) => v,
        Color::Theme(i, _) => theme.get(i as usize).copied().unwrap_or(0),
        Color::Auto => return Some(base),
    };
    let channels = [(rgb >> 16) & 0xFF, (rgb >> 8) & 0xFF, rgb & 0xFF].map(|c| srgb_to_linear(c as u8));
    let out = channels.map(|mut l| {
        for &(shade, k) in &transforms {
            l = if shade { l * k } else { 1.0 - (1.0 - l) * k };
        }
        linear_to_srgb(l)
    });
    Some(Color::rgb(out[0], out[1], out[2]))
}

/// ST_SchemeColorVal (ECMA-376 Part 1 §20.1.10.54).
pub(crate) const SCHEME_COLOR_VALS: [&str; 17] = [
    "bg1", "tx1", "bg2", "tx2", "accent1", "accent2", "accent3", "accent4", "accent5", "accent6", "hlink", "folHlink", "phClr", "dk1", "lt1", "dk2",
    "lt2",
];

/// The colour transform elements (ECMA-376 Part 1 §20.1.2.3) and whether each has a `val`.
pub(crate) const DML_COLOR_TRANSFORMS: [(&str, bool); 28] = [
    ("tint", true),
    ("shade", true),
    ("comp", false),
    ("inv", false),
    ("gray", false),
    ("alpha", true),
    ("alphaOff", true),
    ("alphaMod", true),
    ("hue", true),
    ("hueOff", true),
    ("hueMod", true),
    ("sat", true),
    ("satOff", true),
    ("satMod", true),
    ("lum", true),
    ("lumOff", true),
    ("lumMod", true),
    ("red", true),
    ("redOff", true),
    ("redMod", true),
    ("green", true),
    ("greenOff", true),
    ("greenMod", true),
    ("blue", true),
    ("blueOff", true),
    ("blueMod", true),
    ("gamma", false),
    ("invGamma", false),
];

/// The colour choice in `e` (a `solidFill`) to write back as the file gave it: an `a:schemeClr`
/// with a known scheme name, or an `a:srgbClr` with colour transforms, with the transforms kept
/// in document order. The element is rebuilt from parsed values. `color` is what was read from it.
fn kept_dml_color(e: &El, color: Color) -> Option<KeptDmlColor> {
    // The same choice `dml_color` reads: srgbClr, then sysClr, then schemeClr.
    let (el, val) = if let Some(c) = e.child("srgbClr").filter(|c| c.attr("val").is_some()) {
        let Some(Color::Rgb(v)) = c.attr("val").and_then(Color::from_hex) else { return None };
        (c, format!("{:06X}", v & 0xFF_FFFF))
    } else if e.child("sysClr").is_some_and(|c| c.attr("lastClr").is_some()) {
        return None;
    } else {
        let c = e.child("schemeClr")?;
        let v = c.attr("val")?;
        let v = SCHEME_COLOR_VALS.iter().find(|s| **s == v)?;
        (c, (*v).to_string())
    };
    let mut kids = String::new();
    for k in &el.children {
        let Some(&(name, has_val)) = DML_COLOR_TRANSFORMS.iter().find(|(n, _)| *n == k.name) else { continue };
        if has_val {
            let Some(v) = k.attr("val").and_then(|v| v.trim().parse::<i64>().ok()) else { continue };
            let _ = write!(kids, "<a:{name} val=\"{v}\"/>");
        } else {
            let _ = write!(kids, "<a:{name}/>");
        }
    }
    let tag = if el.name == "srgbClr" { "srgbClr" } else { "schemeClr" };
    if tag == "srgbClr" && kids.is_empty() {
        return None;
    }
    let xml = if kids.is_empty() { format!("<a:{tag} val=\"{val}\"/>") } else { format!("<a:{tag} val=\"{val}\">{kids}</a:{tag}>") };
    Some(KeptDmlColor { color, xml })
}

/// An sRGB channel as linear light, 0..=1 (IEC 61966-2-1).
fn srgb_to_linear(c: u8) -> f64 {
    let c = c as f64 / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

/// Linear light (0..=1) back to an sRGB channel.
fn linear_to_srgb(l: f64) -> u8 {
    let l = l.clamp(0.0, 1.0);
    let c = if l <= 0.0031308 { 12.92 * l } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 };
    (c * 255.0).round().clamp(0.0, 255.0) as u8
}

pub(crate) fn mime_for(name: &str) -> &'static str {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" | "jpe" => "image/jpeg",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "tif" | "tiff" => "image/tiff",
        "svg" => "image/svg+xml",
        "emf" => "image/x-emf",
        "wmf" => "image/x-wmf",
        "webp" => "image/webp",
        _ => "application/octet-stream",
    }
}

fn read_hyperlink(props: Option<&El>, rels: &[crate::package::Rel]) -> Option<DrawingHyperlink> {
    let link = props?.child("hlinkClick")?;
    let rid = link.attr("id")?;
    let rel = rels.iter().find(|r| r.id == rid && r.kind == "hyperlink" && (r.external || r.target.starts_with('#')))?;
    Some(DrawingHyperlink { target: rel.target.clone(), tooltip: link.attr("tooltip").map(str::to_string) })
}

/// An object's file identity: its `cNvPr id` (0 when missing or not a number), its stacking
/// position and, with `named`, its `cNvPr name`.
fn identity(kind: ObjKind, id: u32, cnvpr: Option<&El>, z: u32, named: bool) -> DrawingIdentity {
    DrawingIdentity {
        obj: ObjRef::new(kind, id),
        cnvpr_id: cnvpr.and_then(|p| p.attr("id")).and_then(|v| v.trim().parse().ok()).unwrap_or(0),
        z,
        name: if named { cnvpr.and_then(|p| p.attr("name")).map(str::to_string) } else { None },
    }
}

pub fn read_drawing(cx: &mut Ctx<'_>, part: &str, sheet: &mut Sheet) -> Result<(), IoError> {
    let Some(x) = cx.optional_xml(part)? else { return Ok(()) };
    let rels = cx.pkg.rels(part)?;
    // Blip extensions (picture effects) are kept as written: scan the raw XML for them, matched
    // to the parsed `a:blip` elements by position.
    let blips = blip_ext::blips(&x);
    let blip_exts = if blips.iter().any(|b| b.child("extLst").is_some()) {
        let scanned = cx.pkg.read(part)?.as_deref().and_then(blip_ext::scan);
        match scanned {
            Some(v) if v.len() == blips.len() => v,
            _ => {
                cx.warn(format!("picture effects could not be read and were dropped ({part})"));
                vec![]
            }
        }
    } else {
        vec![]
    };
    let mut lookup = blip_ext::Lookup::default();
    for (n, a) in x.children.iter().enumerate() {
        let Some(anchor) = read_anchor(a, sheet) else { continue };
        // The anchor's place in the part: later anchors draw on top (ECMA-376 Part 1 §20.5.2).
        let z = u32::try_from(n).unwrap_or(u32::MAX);
        let n = n + 1;
        // "Print object" off (ECMA-376 Part 1 §20.5.2.3, `fPrintsWithSheet`, default true).
        let no_print = a.child("clientData").is_some_and(|c| !c.flag("fPrintsWithSheet", true));
        // "Locked" off (the same element, `fLocksWithSheet`, default true).
        let unlocked = a.child("clientData").is_some_and(|c| !c.flag("fLocksWithSheet", true));
        // Objects in markup-compatibility blocks: the first choice (chartex frames, or Office Math
        // that converts to LaTeX), else the fallback.
        let objs: Vec<&El> = a
            .children
            .iter()
            .flat_map(|o| match o.name.as_str() {
                "AlternateContent" => o
                    .child("Choice")
                    .filter(|c| {
                        // Office Math is taken only when the box holds one equation that
                        // converts: otherwise the fallback (a picture or text from the writer)
                        // keeps everything visible.
                        c.child("graphicFrame").is_some()
                            || c.child("sp").and_then(|sp| sp.child("txBody")).and_then(crate::omml::equation_source).is_some()
                    })
                    .or_else(|| o.child("Fallback"))
                    .map(|c| c.children.iter().collect())
                    .unwrap_or_default(),
                _ => vec![o],
            })
            .collect();
        for obj in objs {
            match obj.name.as_str() {
                "pic" => {
                    let blip = obj.path(&["blipFill", "blip"]);
                    // A linked picture names its image by `r:link` (an external relationship);
                    // "Link and Insert" carries both, the embedded copy and the link.
                    let link = blip.and_then(|b| b.attr("link")).and_then(|rid| {
                        let rel = rels.iter().find(|r| r.id == rid && r.external)?;
                        Some(rel.target.clone())
                    });
                    let embed = blip.and_then(|b| b.attr("embed"));
                    let (target, data) = match embed {
                        Some(rid) => {
                            let Some(rel) = rels.iter().find(|r| r.id == rid && !r.external) else {
                                cx.warn("a linked (not embedded) picture was skipped");
                                continue;
                            };
                            let target = rel.target.clone();
                            let Some(data) = cx.pkg.read(&target)? else {
                                cx.warn(format!("missing picture {target}"));
                                continue;
                            };
                            (target, data)
                        }
                        None => match &link {
                            Some(target) => (target.clone(), Vec::new()),
                            None => continue,
                        },
                    };
                    let alt = obj.path(&["nvPicPr", "cNvPr"]).and_then(|c| c.attr("descr")).unwrap_or("").to_string();
                    let exts = blip
                        .and_then(|b| blips.iter().position(|e| std::ptr::eq(*e, b)))
                        .and_then(|i| blip_exts.get(i))
                        .map(Vec::as_slice)
                        .unwrap_or_default();
                    let blip_ext = blip_ext::read(cx, part, &mut lookup, exts)?;
                    let id = cx.next_object_id();
                    sheet.drawing_identity.push(identity(ObjKind::Image, id, obj.path(&["nvPicPr", "cNvPr"]), z, false));
                    // A tiled fill (`a:tile`) is drawn stretched like the rest, so its source
                    // rectangle is not applied.
                    let crop = if obj.path(&["blipFill", "tile"]).is_some() { [0.0; 4] } else { src_rect(obj.path(&["blipFill", "srcRect"])) };
                    sheet.images.push(Image {
                        macro_name: assigned_macro(obj),
                        crop,
                        camera: obj.path(&["nvPicPr", "cNvPicPr", "extLst"]).and_then(|list| {
                            let camera = list
                                .kids("ext")
                                .filter(|ext| ext.attr("uri") == Some("{84589F7E-364E-4C9E-8A38-B11213B215E9}"))
                                .find_map(|ext| ext.child("cameraTool"))?;
                            Some(CameraTool { cell_range: camera.attr("cellRange")?.to_string(), spid: camera.attr("spid")?.to_string() })
                        }),
                        locks: obj.path(&["nvPicPr", "cNvPicPr"]).map(|p| {
                            p.child("picLocks")
                                .map(|l| PictureLocks {
                                    no_grp: l.flag("noGrp", false),
                                    no_select: l.flag("noSelect", false),
                                    no_rot: l.flag("noRot", false),
                                    no_change_aspect: l.flag("noChangeAspect", false),
                                    no_move: l.flag("noMove", false),
                                    no_resize: l.flag("noResize", false),
                                    no_edit_points: l.flag("noEditPoints", false),
                                    no_adjust_handles: l.flag("noAdjustHandles", false),
                                    no_change_arrowheads: l.flag("noChangeArrowheads", false),
                                    no_change_shape_type: l.flag("noChangeShapeType", false),
                                    no_crop: l.flag("noCrop", false),
                                })
                                .unwrap_or_default()
                        }),
                        hidden: obj.path(&["nvPicPr", "cNvPr"]).is_some_and(|p| p.flag("hidden", false)),
                        no_print,
                        hyperlink: read_hyperlink(obj.path(&["nvPicPr", "cNvPr"]), &rels),
                        name: obj.path(&["nvPicPr", "cNvPr"]).and_then(|p| p.attr("name")).map(str::to_string),
                        id,
                        anchor,
                        data: data.into(),
                        mime: mime_for(&target).to_string(),
                        alt,
                        link,
                        blip_ext,
                        border: obj.child("spPr").and_then(|sp| read_picture_border(sp, &cx.theme_colors)),
                    });
                }
                "graphicFrame" => {
                    let Some(gd) = obj.path(&["graphic", "graphicData"]) else { continue };
                    let uri = gd.attr("uri").unwrap_or("");
                    if let Some(rid) = gd.child("chart").and_then(|c| c.attr("id")) {
                        let Some(rel) = rels.iter().find(|r| r.id == rid) else {
                            cx.warn(format!("a chart without its chart part was skipped ({part}, object {n})"));
                            continue;
                        };
                        let target = rel.target.clone();
                        if let Some(cx_xml) = cx.optional_xml(&target)? {
                            let chartex = uri.contains("chartex");
                            let was_exceeded = cx.chart_budget.exceeded;
                            let read = if chartex {
                                crate::chartex::read_chartex(&cx_xml).map(|c| (c, Vec::new()))
                            } else {
                                crate::chart::read_chart_with_budget(&cx_xml, &mut cx.chart_budget)
                            };
                            match read {
                                Some((mut ch, caches)) => {
                                    if !chartex {
                                        ch.theme_override = read_theme_override(cx, &target)?;
                                    }
                                    ch.id = cx.next_object_id();
                                    ch.anchor = anchor;
                                    if !was_exceeded && cx.chart_budget.exceeded {
                                        cx.warn("cached chart points were dropped after the workbook's chart import budget was exceeded");
                                    }
                                    if !caches.is_empty() {
                                        cx.pivot_charts.push((ch.id, caches));
                                    }
                                    if !chartex {
                                        cx.chart_parts.push((ch.id, target.clone()));
                                    }
                                    ch.hidden = obj.path(&["nvGraphicFramePr", "cNvPr"]).is_some_and(|p| p.flag("hidden", false));
                                    ch.no_print = no_print;
                                    ch.unlocked = unlocked;
                                    let cnvpr = obj.path(&["nvGraphicFramePr", "cNvPr"]);
                                    ch.alt = cnvpr.and_then(|p| p.attr("descr")).unwrap_or("").to_string();
                                    ch.alt_title = cnvpr.and_then(|p| p.attr("title")).unwrap_or("").to_string();
                                    sheet.drawing_identity.push(identity(ObjKind::Chart, ch.id, cnvpr, z, true));
                                    sheet.charts.push(ch);
                                }
                                None => cx.warn(format!("chart {target} has no supported plot and was skipped")),
                            }
                        } else {
                            cx.warn(format!("chart {target} is missing from the package and was skipped ({part}, object {n})"));
                        }
                    } else if uri == "http://schemas.openxmlformats.org/drawingml/2006/diagram"
                        || uri == "http://purl.oclc.org/ooxml/drawingml/diagram"
                    {
                        // SmartArt: kept as it is by the pass-through reader, which reports it.
                        // Not drawn here, but its place counts toward the printed range.
                        sheet.diagram_frames.push(DiagramFrame {
                            anchor,
                            hidden: obj.path(&["nvGraphicFramePr", "cNvPr"]).is_some_and(|p| p.flag("hidden", false)),
                            no_print,
                        });
                    } else if uri.contains("chartex") || uri.contains("chartEx") {
                        cx.warn(format!("a histogram, waterfall, treemap… chart without its chart part was skipped ({part}, object {n})"));
                    } else {
                        cx.warn(format!("an embedded object (SmartArt, OLE…) was skipped ({part}, object {n})"));
                    }
                }
                "sp" | "cxnSp" => {
                    if let Some(mut s) = read_shape(obj, anchor, &cx.theme_colors, &cx.format_scheme) {
                        let tf = obj.path(&["spPr", "xfrm"]);
                        let on = |k: &str| tf.and_then(|x| x.attr(k)).is_some_and(|v| v == "1" || v == "true");
                        s.flip_h = on("flipH");
                        s.flip_v = on("flipV");
                        s.hidden =
                            obj.path(&["nvSpPr", "cNvPr"]).or_else(|| obj.path(&["nvCxnSpPr", "cNvPr"])).is_some_and(|p| p.flag("hidden", false));
                        s.no_print = no_print;
                        s.unlocked = unlocked;
                        s.macro_name = assigned_macro(obj);
                        s.alt_title = obj
                            .path(&["nvSpPr", "cNvPr"])
                            .or_else(|| obj.path(&["nvCxnSpPr", "cNvPr"]))
                            .and_then(|p| p.attr("title"))
                            .unwrap_or("")
                            .to_string();
                        s.hyperlink = read_hyperlink(obj.path(&["nvSpPr", "cNvPr"]).or_else(|| obj.path(&["nvCxnSpPr", "cNvPr"])), &rels);
                        s.name = obj
                            .path(&["nvSpPr", "cNvPr"])
                            .or_else(|| obj.path(&["nvCxnSpPr", "cNvPr"]))
                            .and_then(|p| p.attr("name"))
                            .map(str::to_string);
                        // An equation's description is its LaTeX marker, not alternative text.
                        let descr =
                            obj.path(&["nvSpPr", "cNvPr"]).or_else(|| obj.path(&["nvCxnSpPr", "cNvPr"])).and_then(|p| p.attr("descr")).unwrap_or("");
                        if s.kind != ShapeKind::Equation && !descr.starts_with(LATEX_DESCR) {
                            s.alt = descr.to_string();
                        }
                        let id = cx.next_object_id();
                        let cnvpr = obj.path(&["nvSpPr", "cNvPr"]).or_else(|| obj.path(&["nvCxnSpPr", "cNvPr"]));
                        sheet.drawing_identity.push(identity(ObjKind::Shape, id, cnvpr, z, false));
                        sheet.shapes.push(Shape { id, ..s });
                    }
                }
                // Groups are kept as they are by the pass-through, which reports them.
                "grpSp" => {}
                _ => {}
            }
        }
    }
    Ok(())
}

/// A shape's `a:prstGeom`: the preset it was read with and its adjust guides when it kept them,
/// else the kind's own preset without guides.
fn write_preset_geometry(s: &mut String, prst: &str, geometry: Option<&ShapeGeometry>) {
    let Some(g) = geometry.filter(|g| !g.preset.is_empty()) else {
        let _ = write!(s, "<a:prstGeom prst=\"{prst}\"><a:avLst/></a:prstGeom>");
        return;
    };
    let _ = write!(s, "<a:prstGeom prst=\"{}\">", esc_attr(&g.preset));
    if g.adjust.is_empty() {
        s.push_str("<a:avLst/>");
    } else {
        s.push_str("<a:avLst>");
        for (name, fmla) in &g.adjust {
            let _ = write!(s, "<a:gd name=\"{}\" fmla=\"{}\"/>", esc_attr(name), esc_attr(fmla));
        }
        s.push_str("</a:avLst>");
    }
    s.push_str("</a:prstGeom>");
}

/// A shape's custom geometry paths (`a:custGeom/a:pathLst/a:path`, ECMA-376 Part 1 §20.1.9.15),
/// coordinates as written. `None` without a path, or when a coordinate is a guide name rather than
/// a number (guides aren't evaluated) or a command is unknown: the shape then keeps the rectangle
/// fallback.
fn read_custom_paths(geom: &El) -> Option<Vec<GeometryPath>> {
    let mut paths = Vec::new();
    for path in geom.child("pathLst")?.children.iter().filter(|p| p.name == "path") {
        let pt = |c: &El| c.attr_i64("x").zip(c.attr_i64("y"));
        let pts = |c: &El| c.children.iter().filter(|p| p.name == "pt").map(pt).collect::<Option<Vec<_>>>();
        let mut commands = Vec::new();
        for c in &path.children {
            commands.push(match c.name.as_str() {
                "moveTo" => {
                    let (x, y) = c.child("pt").and_then(pt)?;
                    PathCommand::MoveTo(x, y)
                }
                "lnTo" => {
                    let (x, y) = c.child("pt").and_then(pt)?;
                    PathCommand::LineTo(x, y)
                }
                "cubicBezTo" => PathCommand::CubicBezTo(pts(c)?.try_into().ok()?),
                "quadBezTo" => PathCommand::QuadBezTo(pts(c)?.try_into().ok()?),
                "arcTo" => {
                    PathCommand::ArcTo { w_r: c.attr_i64("wR")?, h_r: c.attr_i64("hR")?, st_ang: c.attr_i64("stAng")?, sw_ang: c.attr_i64("swAng")? }
                }
                "close" => PathCommand::Close,
                _ => return None,
            });
        }
        let size = |k: &str| match path.attr(k) {
            None => Some(0),
            Some(_) => path.attr_i64(k).filter(|v| *v >= 0),
        };
        paths.push(GeometryPath {
            w: size("w")?,
            h: size("h")?,
            fill: path.attr("fill") != Some("none"),
            stroke: path.attr_bool("stroke").unwrap_or(true),
            shade: match path.attr("fill") {
                Some("lighten") => PathShade::Lighten,
                Some("lightenLess") => PathShade::LightenLess,
                Some("darken") => PathShade::Darken,
                Some("darkenLess") => PathShade::DarkenLess,
                _ => PathShade::Norm,
            },
            commands,
        });
    }
    (!paths.is_empty()).then_some(paths)
}

/// A shape's geometry: a freeform's custom paths, else its preset.
fn write_geometry(s: &mut String, prst: &str, sh: &Shape) {
    match sh.geometry.as_ref().filter(|g| sh.kind == ShapeKind::Freeform && !g.paths.is_empty()) {
        Some(g) => write_custom_geometry(s, &g.paths),
        None => write_preset_geometry(s, prst, sh.geometry.as_ref()),
    }
}

/// A freeform's `a:custGeom`: its paths as read, no guides, the text box the whole shape.
fn write_custom_geometry(s: &mut String, paths: &[GeometryPath]) {
    s.push_str("<a:custGeom><a:avLst/><a:gdLst/><a:ahLst/><a:cxnLst/><a:rect l=\"l\" t=\"t\" r=\"r\" b=\"b\"/><a:pathLst>");
    for p in paths {
        let _ = write!(s, "<a:path w=\"{}\" h=\"{}\"", p.w, p.h);
        let shade = match p.shade {
            PathShade::Norm => None,
            PathShade::Lighten => Some("lighten"),
            PathShade::LightenLess => Some("lightenLess"),
            PathShade::Darken => Some("darken"),
            PathShade::DarkenLess => Some("darkenLess"),
        };
        if !p.fill {
            s.push_str(" fill=\"none\"");
        } else if let Some(mode) = shade {
            let _ = write!(s, " fill=\"{mode}\"");
        }
        if !p.stroke {
            s.push_str(" stroke=\"0\"");
        }
        s.push('>');
        let pt = |s: &mut String, (x, y): (i64, i64)| {
            let _ = write!(s, "<a:pt x=\"{x}\" y=\"{y}\"/>");
        };
        for c in &p.commands {
            match c {
                PathCommand::MoveTo(x, y) => {
                    s.push_str("<a:moveTo>");
                    pt(s, (*x, *y));
                    s.push_str("</a:moveTo>");
                }
                PathCommand::LineTo(x, y) => {
                    s.push_str("<a:lnTo>");
                    pt(s, (*x, *y));
                    s.push_str("</a:lnTo>");
                }
                PathCommand::CubicBezTo(ps) => {
                    s.push_str("<a:cubicBezTo>");
                    ps.iter().for_each(|p| pt(s, *p));
                    s.push_str("</a:cubicBezTo>");
                }
                PathCommand::QuadBezTo(ps) => {
                    s.push_str("<a:quadBezTo>");
                    ps.iter().for_each(|p| pt(s, *p));
                    s.push_str("</a:quadBezTo>");
                }
                PathCommand::ArcTo { w_r, h_r, st_ang, sw_ang } => {
                    let _ = write!(s, "<a:arcTo wR=\"{w_r}\" hR=\"{h_r}\" stAng=\"{st_ang}\" swAng=\"{sw_ang}\"/>");
                }
                PathCommand::Close => s.push_str("<a:close/>"),
            }
        }
        s.push_str("</a:path>");
    }
    s.push_str("</a:pathLst></a:custGeom>");
}

/// A picture's border (`spPr/a:ln`, ECMA-376 Part 1 §20.1.2.2.24): only a line with a solid fill
/// whose colour resolves. A `w` outside ST_LineWidth and an unknown or solid dash are dropped.
fn read_picture_border(sp: &El, theme: &[u32; 12]) -> Option<PictureBorder> {
    let ln = sp.child("ln")?;
    let fill = ln.child("solidFill")?;
    let color = dml_color_resolved(fill, theme)?;
    let width_emu = ln.attr("w").and_then(|w| w.parse::<i32>().ok()).filter(|w| (0..=20_116_800).contains(w));
    let dash = ln
        .child("prstDash")
        .and_then(|d| d.attr("val"))
        .and_then(|v| crate::chart::DASHES.iter().find(|(_, n)| *n == v))
        .map(|(d, _)| *d)
        .filter(|d| *d != LineDash::Solid);
    Some(PictureBorder { source: kept_dml_color(fill, color), color, width_emu, dash })
}

/// The picture border's `a:ln`, or nothing for a picture without one.
fn write_picture_border(border: Option<&PictureBorder>, theme: &Theme) -> String {
    let Some(b) = border else { return String::new() };
    let Some(color) = kept_or_srgb(b.source.as_ref(), &b.color, theme) else { return String::new() };
    let w = b.width_emu.map(|w| format!(" w=\"{w}\"")).unwrap_or_default();
    let dash = b
        .dash
        .filter(|d| *d != LineDash::Solid)
        .and_then(|d| crate::chart::DASHES.iter().find(|(k, _)| *k == d))
        .map(|(_, n)| format!("<a:prstDash val=\"{n}\"/>"))
        .unwrap_or_default();
    format!("<a:ln{w}><a:solidFill>{color}</a:solidFill>{dash}</a:ln>")
}

/// The `macro` attribute of a `pic` / `sp` / `cxnSp` (Assign Macro), kept verbatim; blank is none.
fn assigned_macro(obj: &El) -> Option<String> {
    obj.attr("macro").filter(|m| !m.trim().is_empty()).map(str::to_string)
}

fn read_shape(obj: &El, anchor: Anchor, theme: &[u32; 12], scheme: &shape_style::FormatScheme) -> Option<Shape> {
    let sp = obj.child("spPr")?;
    if let Some(shape) = ink::read(obj, anchor) {
        return Some(shape);
    }
    // A freeform (custom geometry with at least one path that isn't an ink stroke).
    let custom = sp.child("custGeom").and_then(read_custom_paths);
    let prst = sp.child("prstGeom").and_then(|g| g.attr("prst")).unwrap_or("rect");
    let tx_box = obj.path(&["nvSpPr", "cNvSpPr"]).is_some_and(|c| c.flag("txBox", false));
    let ln = sp.child("ln");
    let arrow = ln.is_some_and(|l| l.child("tailEnd").or_else(|| l.child("headEnd")).is_some_and(|t| t.attr("type").is_some_and(|v| v != "none")));
    // WordArt: our marker, a text body with the non-warping text warp `textNoShape`, on a rectangle
    // that is a text box (as the writer saves it) or has no fill and no outline of its own (as
    // WordArt usually comes). `textNoShape` is the standard "no warp" value, so on an ordinary
    // shape (an ellipse, a filled rectangle) it, like any other warp, leaves the shape what its
    // geometry says.
    let word_art = prst == "rect"
        && (tx_box || (sp.child("noFill").is_some() && ln.is_none_or(|l| l.child("solidFill").is_none())))
        && obj.path(&["txBody", "bodyPr", "prstTxWarp"]).is_some_and(|w| w.attr("prst") == Some("textNoShape"));
    let kind = match prst {
        _ if custom.is_some() => ShapeKind::Freeform,
        _ if word_art => ShapeKind::WordArt,
        _ if tx_box => ShapeKind::TextBox,
        "roundRect" => ShapeKind::RoundedRectangle,
        "ellipse" => ShapeKind::Ellipse,
        "triangle" => ShapeKind::Triangle,
        "line" | "straightConnector1" if arrow => ShapeKind::Arrow,
        "line" | "straightConnector1" => ShapeKind::Line,
        _ => ShapeKind::Rectangle,
    };
    // A preset the kind doesn't name (a star, a callout, a flowchart box), or one with adjust
    // values, is kept as read so Save writes it back unchanged.
    let custom = custom.map(|paths| ShapeGeometry { paths, ..ShapeGeometry::default() });
    let geometry = custom.or_else(|| {
        sp.child("prstGeom").and_then(|g| {
            let adjust: Vec<(String, String)> = g
                .child("avLst")
                .map(|av| {
                    av.children
                        .iter()
                        .filter(|gd| gd.name == "gd")
                        .map(|gd| (gd.attr("name").unwrap_or("").to_string(), gd.attr("fmla").unwrap_or("").to_string()))
                        .collect()
                })
                .unwrap_or_default();
            let known = matches!(prst, "rect" | "roundRect" | "ellipse" | "triangle" | "line" | "straightConnector1");
            (!known || !adjust.is_empty()).then(|| ShapeGeometry { preset: prst.to_string(), adjust, paths: Vec::new() })
        })
    });
    // An equation: GridCraft's own source while the marker in the description still matches the
    // body (another application that edits the Office Math, or the text of a box without Office
    // Math, leaves the description alone, as Excel does), else the Office Math converted back to
    // LaTeX. A box without Office Math whose text was edited is a text box with the edited text,
    // not the stale source, which the next save would write over the edit; as the marker joins
    // run text across paragraphs, such a box must also hold the paragraphs the writer wrote.
    let descr = obj.path(&["nvSpPr", "cNvPr"]).and_then(|c| c.attr("descr")).unwrap_or("");
    let tb = obj.child("txBody");
    let has_math = tb.is_some_and(|tb| crate::omml::find_math(tb, 0).is_some());
    // The description's source is GridCraft's own only while its marker matches; the saved frame
    // ink belongs to that body alone, not to Office Math another application rewrote.
    let mut own = false;
    let source = match (has_math, described_source(descr)) {
        (_, Some((marker, src))) if tb.is_some_and(|tb| crate::omml::body_marker(tb) == marker && (has_math || holds_written_text(tb, src))) => {
            own = true;
            Some(src.to_string())
        }
        (true, _) => tb.and_then(crate::omml::equation_source),
        (false, _) => None,
    };
    if let Some(text) = source {
        let ink = equation_ink(tb, &text, own, has_math);
        return Some(Shape {
            macro_name: None,
            hidden: false,
            no_print: false,
            unlocked: false,
            alt_title: String::new(),
            hyperlink: None,
            name: None,
            alt: String::new(),
            id: 0,
            kind: ShapeKind::Equation,
            geometry: None,
            anchor,
            fill: Color::Auto,
            line: ink,
            text,
            format: Default::default(),
            flip_h: false,
            flip_v: false,
            rotation: 0.0,
            math: Default::default(),
            text_link: None,
        });
    }
    let fill = sp.child("solidFill").and_then(|f| dml_color_resolved(f, theme)).unwrap_or_default();
    let line = ln.and_then(|l| l.child("solidFill")).and_then(|f| dml_color_resolved(f, theme)).unwrap_or_default();
    let text = tb.map(|tb| if has_math { math_body_text(tb) } else { body_text(tb) }).unwrap_or_default();
    let mut format = read_text_format(obj.child("txBody"));
    format.fill_source = sp.child("solidFill").and_then(|f| kept_dml_color(f, fill));
    format.line_source = ln.and_then(|l| l.child("solidFill")).and_then(|f| kept_dml_color(f, line));
    format.no_line = ln.is_some_and(|l| l.child("noFill").is_some());
    format.no_fill = sp.child("noFill").is_some();
    // ST_LineWidth: 0..=20116800 EMU; anything else keeps the default width.
    format.line_width_emu = ln.and_then(|l| l.attr("w")).and_then(|w| w.parse::<i32>().ok()).filter(|w| (0..=20_116_800).contains(w));
    line_effects::read(sp, ln, &mut format);
    format.style = obj.child("style").map(|st| shape_style::read(st, sp, ln, theme, scheme));
    // The body as the file gave it (several runs, bullets, list styles), kept for Save while the
    // text is unedited. A linked text box's text is the cell's, so its body is not kept.
    let text_link = obj.attr("textlink").map(|l| l.trim()).map(|l| l.strip_prefix('=').unwrap_or(l).trim()).filter(|l| !l.is_empty());
    let linked = text_link.is_some();
    format.kept_text = obj.child("txBody").filter(|_| !linked && !text.is_empty()).and_then(|tb| kept_text::kept(tb, &text, &format));
    let rotation = sp
        .child("xfrm")
        .and_then(|x| x.attr("rot"))
        .and_then(|r| r.parse::<f64>().ok())
        .filter(|r| r.is_finite())
        .map_or(0.0, |r| ((r / 60000.0).rem_euclid(360.0)) as f32);
    Some(Shape {
        macro_name: None,
        hidden: false,
        no_print: false,
        unlocked: false,
        alt_title: String::new(),
        hyperlink: None,
        name: None,
        alt: String::new(),
        id: 0,
        kind,
        geometry,
        anchor,
        fill,
        line,
        text,
        format,
        flip_h: false,
        flip_v: false,
        rotation,
        math: Default::default(),
        text_link: text_link.map(str::to_string),
    })
}

/// A shape's text formatting: vertical anchor (`a:bodyPr anchor`), the first paragraph's
/// alignment and direction (`a:pPr algn`, `rtl`) and the first run's properties (`a:rPr` over the
/// `a:defRPr` defaults: size, bold, italic, fill, outline, typeface).
fn read_text_format(body: Option<&El>) -> ShapeFormat {
    let mut f = ShapeFormat::default();
    let Some(body) = body else { return f };
    f.anchor = body.child("bodyPr").and_then(|b| b.attr("anchor")).map(|a| match a {
        "ctr" => ShapeTextAnchor::Middle,
        "b" => ShapeTextAnchor::Bottom,
        _ => ShapeTextAnchor::Top,
    });
    if let Some(b) = body.child("bodyPr") {
        // ST_Coordinate32 / ST_Angle: signed 32-bit integers; anything else is dropped.
        let int = |k: &str| b.attr(k).and_then(|v| v.parse::<i32>().ok());
        f.inset_left = int("lIns");
        f.inset_top = int("tIns");
        f.inset_right = int("rIns");
        f.inset_bottom = int("bIns");
        f.text_rotation = int("rot");
        f.wrap = b.attr("wrap").and_then(|w| match w {
            "none" => Some(ShapeTextWrap::None),
            "square" => Some(ShapeTextWrap::Square),
            _ => None,
        });
        f.vert = b.attr("vert").and_then(ShapeTextVert::from_xml);
        f.vert_overflow = b.attr("vertOverflow").and_then(ShapeTextVertOverflow::from_xml);
        f.horz_overflow = b.attr("horzOverflow").and_then(ShapeTextHorzOverflow::from_xml);
        f.upright = b.flag("upright", false);
        // The first autofit child wins; a value outside the schema is dropped.
        f.autofit = b.children.iter().find_map(|c| match c.name.as_str() {
            "noAutofit" => Some(ShapeTextAutofit::None),
            "normAutofit" => Some(ShapeTextAutofit::Normal {
                font_scale: c.attr("fontScale").and_then(|v| v.parse().ok()),
                line_reduction: c.attr("lnSpcReduction").and_then(|v| v.parse().ok()),
            }),
            "spAutoFit" => Some(ShapeTextAutofit::Shape),
            _ => None,
        });
    }
    let ppr = body.kids("p").next().and_then(|p| p.child("pPr"));
    f.align = ppr.and_then(|p| p.attr("algn")).map(|a| match a {
        "ctr" => ShapeTextAlign::Center,
        "r" => ShapeTextAlign::Right,
        _ => ShapeTextAlign::Left,
    });
    f.rtl = ppr.is_some_and(|p| p.flag("rtl", false));
    // Run properties resolve through the cascade: the run's `a:rPr`, then its paragraph's
    // `a:pPr/a:defRPr`, then the list style's `a:lvl1pPr/a:defRPr` and `a:defPPr/a:defRPr`.
    // The first level that states a property wins.
    let first = body
        .kids("p")
        .find_map(|p| p.children.iter().filter(|r| r.name == "r" || r.name == "fld").find_map(|r| r.child("rPr")).map(|r| (p, Some(r))))
        .or_else(|| body.kids("p").next().map(|p| (p, None)));
    let lst = body.child("lstStyle");
    let levels: Vec<&El> = [
        first.and_then(|(_, r)| r),
        first.and_then(|(p, _)| p.child("pPr")).and_then(|p| p.child("defRPr")),
        lst.and_then(|l| l.child("lvl1pPr")).and_then(|p| p.child("defRPr")),
        lst.and_then(|l| l.child("defPPr")).and_then(|p| p.child("defRPr")),
    ]
    .into_iter()
    .flatten()
    .collect();
    // `sz` is in hundredths of a point (100..=400000 in the schema).
    f.font_size = levels.iter().find_map(|r| r.attr_f64("sz").filter(|v| v.is_finite())).map(|v| (v / 100.0).clamp(1.0, 4000.0) as f32);
    f.bold = levels.iter().find(|r| r.attr("b").is_some()).is_some_and(|r| r.flag("b", false));
    f.italic = levels.iter().find(|r| r.attr("i").is_some()).is_some_and(|r| r.flag("i", false));
    // The first usable typeface: `a:latin`, then `a:ea`, then `a:cs`; theme placeholders (`+mn-lt`)
    // and empty names are skipped.
    f.font = levels.iter().find_map(|r| {
        ["latin", "ea", "cs"]
            .iter()
            .find_map(|k| r.child(k).and_then(|l| l.attr("typeface")).filter(|t| !t.is_empty() && !t.starts_with('+')))
            .map(str::to_string)
    });
    const FILLS: [&str; 6] = ["noFill", "solidFill", "gradFill", "blipFill", "pattFill", "grpFill"];
    f.text_color = levels
        .iter()
        .find_map(|r| r.children.iter().find(|c| FILLS.contains(&c.name.as_str())))
        .filter(|c| c.name == "solidFill")
        .and_then(dml_color);
    f.text_shadow = levels.iter().find_map(|r| r.child("effectLst")).and_then(|e| e.child("outerShdw")).and_then(dml_color);
    f.text_outline = levels.iter().find_map(|r| r.child("ln")).and_then(|l| {
        let fill = l.child("solidFill").filter(|c| !transparent(c))?;
        let c = dml_color(fill)?;
        // Width in EMU (12700 per point); Excel's default hairline is 0.75 pt.
        let w = l.attr_f64("w").filter(|w| w.is_finite()).map_or(0.75, |w| (w / 12700.0).clamp(0.0, 100.0)) as f32;
        Some((c, w))
    });
    f
}

/// Whether a fill element's colour is fully transparent (an `a:alpha` of 0 or less on it).
fn transparent(fill: &El) -> bool {
    fill.children.iter().any(|c| c.kids("alpha").any(|a| a.attr_f64("val").is_some_and(|v| v <= 0.0)))
}

/// The `descr` prefix that carries an equation's LaTeX source, as
/// `gridcraft:latex:<marker>:<source>`: the marker is [`crate::omml::body_marker`] of the text
/// body written beside it, 16 hex digits.
const LATEX_DESCR: &str = "gridcraft:latex:";

/// The marker and source of a `gridcraft:latex:<marker>:<source>` description; `None` for any
/// other description, a malformed marker or a blank source.
fn described_source(descr: &str) -> Option<(&str, &str)> {
    let rest = descr.strip_prefix(LATEX_DESCR)?;
    let (marker, src) = (rest.get(..16)?, rest.get(17..)?);
    (rest.as_bytes().get(16) == Some(&b':') && marker.bytes().all(|b| b.is_ascii_hexdigit()) && !src.trim().is_empty()).then_some((marker, src))
}

/// The colour an equation's frame carries (its "ink": the colour of everything the source does
/// not colour itself). GridCraft saves it on its own Office Math paragraph's `a:endParaRPr`;
/// another writer's paragraph-end formatting is not that convention, so its first run's colour
/// stands in, as do the runs of a body without Office Math (one colour throughout: the plain-text
/// box of an equation outside the subset). The runs of GridCraft's own Office Math cannot stand
/// in when the source colours some of them (`{\color{green}a}+d` would read back green), so such
/// a source with no saved ink reads as Automatic, unless every run carries the same colour: that
/// is how earlier versions saved an explicit ink (on each run, with no paragraph-end fill).
fn equation_ink(tb: Option<&El>, source: &str, own: bool, has_math: bool) -> Color {
    let Some(tb) = tb else { return Color::default() };
    if own && has_math {
        if let Some(c) = tb.kids("p").find_map(|p| p.child("endParaRPr")).and_then(|e| e.child("solidFill")).and_then(dml_color) {
            return c;
        }
        if source.contains("\\color") || source.contains("\\textcolor") {
            return uniform_run_color(tb).unwrap_or_default();
        }
    }
    first_run_color(tb, 0).unwrap_or_default()
}

/// The colour every run under `e` carries, or `None` when there is no run, a run has no fill or
/// the runs differ.
fn uniform_run_color(e: &El) -> Option<Color> {
    let mut found: Option<Color> = None;
    let mut mixed = false;
    collect_run_colors(e, 0, &mut found, &mut mixed);
    if mixed { None } else { found }
}

fn collect_run_colors(e: &El, depth: usize, found: &mut Option<Color>, mixed: &mut bool) {
    if depth > 12 || *mixed {
        return;
    }
    if e.name == "rPr" {
        // Office Math's own run style (`m:rPr`: bold, plain, script) sits beside the DrawingML one
        // that carries the fill, and the parser drops the prefix that tells them apart
        if is_math_run_style(e) {
            return;
        }
        match (e.child("solidFill").and_then(dml_color), *found) {
            (None, _) => *mixed = true,
            (Some(c), None) => *found = Some(c),
            (Some(c), Some(f)) if c != f => *mixed = true,
            _ => {}
        }
        return;
    }
    for c in &e.children {
        collect_run_colors(c, depth + 1, found, mixed);
    }
}

/// Whether `e` is an Office Math `m:rPr` (only style children such as `m:sty`), not the DrawingML
/// `a:rPr` of the run, which holds the fill and the font.
fn is_math_run_style(e: &El) -> bool {
    const MATH_STYLE: [&str; 6] = ["nor", "sty", "scr", "lit", "aln", "brk"];
    !e.children.is_empty() && e.children.iter().all(|c| MATH_STYLE.contains(&c.name.as_str()))
}

/// The colour of the first run (DrawingML `rPr` with a fill) under `e`.
fn first_run_color(e: &El, depth: usize) -> Option<Color> {
    if depth > 12 {
        return None;
    }
    if e.name == "rPr"
        && let Some(c) = e.child("solidFill").and_then(dml_color)
    {
        return Some(c);
    }
    e.children.iter().find_map(|c| first_run_color(c, depth + 1))
}

// ---------------------------------------------------------------- writing

/// The size, in points, of the plain-text box that stands in for an equation.
const PLAIN_TEXT_PT: f32 = 11.0;

/// An equation shape (inside the anchor): Office Math with a plain-text fallback when the source
/// is in the subset OMML covers, else the plain-text box alone. Both carry the source.
fn write_equation(s: &mut String, sh: &Shape, id: usize, theme: &Theme) {
    // The font size the equation is drawn at (it scales with its frame), in points.
    let size_pt = sh
        .math
        .get(&sh.text)
        .and_then(Result::ok)
        .map(|l| {
            let (w, h) = (l.width.max(0.01), l.total_height().max(0.01));
            ((sh.anchor.width - 8.0) / w).min((sh.anchor.height - 8.0) / h) * 72.0 / 96.0
        })
        .filter(|v| v.is_finite() && *v >= 1.0)
        .unwrap_or(11.0)
        .min(409.0);
    let fill = srgb(&sh.line, theme).map(|c| format!("<a:solidFill>{c}</a:solidFill>")).unwrap_or_default();
    let sz = (size_pt * 100.0).round() as u32;
    // Each box carries the marker of its own body beside the source in its description, the
    // Office Math box and the plain-text fallback alike; the reader takes the source only while
    // the body it reads still matches its marker.
    let tx = |body: &str| {
        format!(
            "<xdr:txBody><a:bodyPr wrap=\"none\" lIns=\"0\" tIns=\"0\" rIns=\"0\" bIns=\"0\" rtlCol=\"0\" anchor=\"ctr\" anchorCtr=\"1\"/><a:lstStyle/>{body}</xdr:txBody>"
        )
    };
    let marker = |tx: &str| crate::xml::parse(tx.as_bytes()).map(|e| crate::omml::body_marker(&e)).unwrap_or_else(|_| "0".repeat(16));
    let sp = |tx: &str, marker: &str| {
        format!(
            "<xdr:sp macro=\"\" textlink=\"\"><xdr:nvSpPr><xdr:cNvPr id=\"{id}\" name=\"Equation {}\" descr=\"{}\"/><xdr:cNvSpPr txBox=\"1\"/></xdr:nvSpPr><xdr:spPr>{}<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom><a:noFill/></xdr:spPr>{tx}</xdr:sp>",
            id - 1,
            esc_attr(&format!("{LATEX_DESCR}{marker}:{}", sh.text)),
            xfrm(&sh.anchor, "a:xfrm")
        )
    };
    // The plain text is the LaTeX source, much wider than the typeset equation: at the equation's
    // size it would overflow the frame in Excel, so it uses a normal text size (11 pt, Excel's
    // default for a text box), smaller only when the frame itself is.
    let plain_sz = (size_pt.min(PLAIN_TEXT_PT) * 100.0).round() as u32;
    let plain = plain_paragraphs(&sh.text, &format!("<a:rPr lang=\"en-US\" sz=\"{plain_sz}\">{fill}</a:rPr>"));
    match gridcraft_math::to_omml(&sh.text, size_pt, sh.line.resolve(theme)) {
        Ok(omml) => {
            let math = format!(
                "<a:p><a:pPr algn=\"ctr\"/><a14:m><m:oMathPara xmlns:m=\"http://schemas.openxmlformats.org/officeDocument/2006/math\"><m:oMathParaPr><m:jc m:val=\"centerGroup\"/></m:oMathParaPr>{omml}</m:oMathPara></a14:m><a:endParaRPr lang=\"en-US\" sz=\"{sz}\">{fill}</a:endParaRPr></a:p>"
            );
            let _ = write!(
                s,
                "<mc:AlternateContent xmlns:mc=\"http://schemas.openxmlformats.org/markup-compatibility/2006\"><mc:Choice xmlns:a14=\"http://schemas.microsoft.com/office/drawing/2010/main\" Requires=\"a14\">{}</mc:Choice><mc:Fallback>{}</mc:Fallback></mc:AlternateContent>",
                sp(&tx(&math), &marker(&tx(&math))),
                sp(&tx(&plain), &marker(&tx(&plain)))
            );
        }
        Err(_) => s.push_str(&sp(&tx(&plain), &marker(&tx(&plain)))),
    }
}

/// The paragraphs of an equation's plain text, one per line of `text`, each a run with `rpr` as
/// its properties: the fallback body, and the body of an equation outside the Office Math subset.
fn plain_paragraphs(text: &str, rpr: &str) -> String {
    text.split('\n').map(|line| format!("<a:p><a:pPr algn=\"ctr\"/><a:r>{rpr}<a:t>{}</a:t></a:r></a:p>", esc(line))).collect()
}

/// The text of a text body: the runs of each paragraph, paragraphs joined with newlines.
/// A text body's paragraphs, one per line. Text fields (`a:fld`, such as the `TxLink` field of a
/// shape linked to a cell) are text runs too.
fn body_text(tb: &El) -> String {
    tb.kids("p")
        .map(|p| {
            p.children.iter().filter(|r| r.name == "r" || r.name == "fld").filter_map(|r| r.child("t")).map(|t| t.text.as_str()).collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A rejected Office Math box still needs its visible run text. Do not reinterpret
/// that text as LaTeX. Keep traversal and output bounded independently of conversion.
fn math_body_text(tb: &El) -> String {
    const MAX_BYTES: usize = 1 << 20;
    fn append(text: &str, out: &mut String) {
        let mut end = text.len().min(MAX_BYTES.saturating_sub(out.len()));
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        out.push_str(&text[..end]);
    }
    fn visit(e: &El, depth: usize, left: &mut usize, out: &mut String) {
        if depth > 64 || *left == 0 || out.len() >= MAX_BYTES {
            return;
        }
        *left -= 1;
        if e.name.ends_with("Pr") {
            return;
        }
        if e.name == "t" {
            append(&e.text, out);
        } else if e.name == "AlternateContent" {
            // Choice and fallback describe the same content, not two text runs.
            if let Some(c) = e.child("Fallback").or_else(|| e.child("Choice")) {
                visit(c, depth + 1, left, out);
            }
        } else {
            for child in &e.children {
                visit(child, depth + 1, left, out);
                if *left == 0 || out.len() >= MAX_BYTES {
                    break;
                }
            }
        }
    }
    let mut out = String::new();
    let mut left = 100_000;
    for (i, p) in tb.kids("p").enumerate() {
        if left == 0 || out.len() >= MAX_BYTES {
            break;
        }
        if i > 0 {
            append("\n", &mut out);
        }
        visit(p, 0, &mut left, &mut out);
    }
    out
}

/// Whether a body without Office Math still holds the text the writer wrote for `src`: the same
/// paragraphs, read back through the same parser. The marker joins run text across paragraphs,
/// so a paragraph split that changes no character passes it; the text does not.
fn holds_written_text(tb: &El, src: &str) -> bool {
    let written = format!("<xdr:txBody xmlns:xdr=\"x\" xmlns:a=\"a\">{}</xdr:txBody>", plain_paragraphs(src, ""));
    crate::xml::parse(written.as_bytes()).is_ok_and(|w| body_text(&w) == body_text(tb))
}

/// A shape's `xdr:txBody`: the kept body while the text is unedited, else one run per line in
/// the shape's one format. A shape without text has none.
fn write_text_body(s: &mut String, sh: &Shape, theme: &Theme, link_field: Option<&str>) {
    // A WordArt with no text still writes its body, which carries the WordArt marker; so does a
    // shape linked to a cell, which Excel can't open without one.
    let word_art = sh.kind == ShapeKind::WordArt;
    if sh.text.is_empty() && !word_art && link_field.is_none() {
        return;
    }
    let f = &sh.format;
    let anchor = match f.anchor {
        Some(ShapeTextAnchor::Top) => " anchor=\"t\"",
        Some(ShapeTextAnchor::Middle) => " anchor=\"ctr\"",
        Some(ShapeTextAnchor::Bottom) => " anchor=\"b\"",
        None if sh.kind == ShapeKind::TextBox => " anchor=\"t\"",
        None => "",
    };
    s.push_str("<xdr:txBody>");
    write_body_pr(s, f, anchor, word_art);
    match (link_field, f.kept_text_xml(&sh.text)) {
        (Some(id), _) => write_link_text(s, &sh.text, id, f, theme),
        (None, Some(kept)) => s.push_str(kept),
        (None, None) => write_plain_text(s, &sh.text, f, theme),
    }
    s.push_str("</xdr:txBody>");
}

/// The text of a shape linked to a cell: the cell's displayed text in one `TxLink` text field
/// (`a:fld`, ECMA-376 Part 1 §21.1.2.2.4) with id `id`, in the one format `f`.
fn write_link_text(s: &mut String, text: &str, id: &str, f: &ShapeFormat, theme: &Theme) {
    s.push_str("<a:lstStyle/>");
    let algn = match f.align {
        None => "",
        Some(ShapeTextAlign::Left) => " algn=\"l\"",
        Some(ShapeTextAlign::Center) => " algn=\"ctr\"",
        Some(ShapeTextAlign::Right) => " algn=\"r\"",
    };
    let rtl = if f.rtl { " rtl=\"1\"" } else { "" };
    let ppr = if algn.is_empty() && rtl.is_empty() { String::new() } else { format!("<a:pPr{algn}{rtl}/>") };
    let (rpr_attrs, rpr_body) = run_props(f, theme);
    let rpr = if rpr_body.is_empty() {
        format!("<a:rPr lang=\"en-US\"{rpr_attrs}/>")
    } else {
        format!("<a:rPr lang=\"en-US\"{rpr_attrs}>{rpr_body}</a:rPr>")
    };
    let _ = write!(
        s,
        "<a:p>{ppr}<a:fld id=\"{}\" type=\"TxLink\">{rpr}<a:pPr/><a:t>{}</a:t></a:fld><a:endParaRPr lang=\"en-US\"{rpr_attrs}/></a:p>",
        esc_attr(id),
        esc(text)
    );
}

/// The `textlink` a shape on sheet `host` is written with: its link when that names a cell of the
/// workbook (Excel requires a cell or range reference there), else none.
fn written_text_link<'a>(wb: &Workbook, host: usize, sh: &'a Shape) -> Option<&'a str> {
    sh.text_link.as_deref().filter(|l| wb.text_link_cell(host, l).is_some())
}

/// Brings the text of shapes linked to a cell in the General (or text) format up to date with the
/// cell's value, so a file whose stored text is stale saves the cell's text. The engine refreshes
/// every linked shape, any number format applied, when it recalculates.
pub(crate) fn refresh_general_text_links(wb: &mut Workbook) {
    for si in 0..wb.sheets.len() {
        let Some(sheet) = wb.sheet(si) else { continue };
        let updates: Vec<(usize, String)> = sheet
            .shapes
            .iter()
            .enumerate()
            .filter_map(|(i, sh)| {
                let (ts, c) = wb.text_link_cell(si, sh.text_link.as_deref()?)?;
                let target = wb.sheet(ts)?;
                let code = wb.styles.get(target.style_id(c)).num_fmt.as_str();
                let general = code.eq_ignore_ascii_case("general");
                let text = match target.cell(c).map(|cell| &cell.value) {
                    None | Some(gridcraft_core::Value::Empty) => String::new(),
                    Some(gridcraft_core::Value::Text(t)) if general || code == "@" => t.to_string(),
                    Some(v @ (gridcraft_core::Value::Number(_) | gridcraft_core::Value::Bool(_) | gridcraft_core::Value::Error(_))) if general => {
                        v.display()
                    }
                    _ => return None,
                };
                (text != sh.text).then_some((i, text))
            })
            .collect();
        if updates.is_empty() {
            continue;
        }
        let Some(sheet) = wb.sheet_mut(si) else { continue };
        for (i, text) in updates {
            if let Some(sh) = sheet.shapes.get_mut(i) {
                sh.text = text;
            }
        }
    }
}

/// The `a:lstStyle` and paragraphs written for `text` in the one format `f`: one paragraph and
/// one run per line.
fn write_plain_text(s: &mut String, text: &str, f: &ShapeFormat, theme: &Theme) {
    s.push_str("<a:lstStyle/>");
    let algn = match f.align {
        None => "",
        Some(ShapeTextAlign::Left) => " algn=\"l\"",
        Some(ShapeTextAlign::Center) => " algn=\"ctr\"",
        Some(ShapeTextAlign::Right) => " algn=\"r\"",
    };
    let rtl = if f.rtl { " rtl=\"1\"" } else { "" };
    let ppr = if algn.is_empty() && rtl.is_empty() { String::new() } else { format!("<a:pPr{algn}{rtl}/>") };
    let (rpr_attrs, rpr_body) = run_props(f, theme);
    for line in text.split('\n') {
        if line.is_empty() {
            let _ = write!(s, "<a:p>{ppr}<a:endParaRPr lang=\"en-US\"{rpr_attrs}/></a:p>");
        } else if rpr_body.is_empty() {
            let _ = write!(s, "<a:p>{ppr}<a:r><a:rPr lang=\"en-US\"{rpr_attrs}/><a:t>{}</a:t></a:r></a:p>", esc(line));
        } else {
            let _ = write!(s, "<a:p>{ppr}<a:r><a:rPr lang=\"en-US\"{rpr_attrs}>{rpr_body}</a:rPr><a:t>{}</a:t></a:r></a:p>", esc(line));
        }
    }
}

/// A shape's `a:bodyPr`: text rotation, overflow, direction, wrapping, insets, upright text and
/// the autofit child as read (absent ones stay absent) and the vertical anchor attribute `anchor`.
/// `word_art` adds our WordArt marker: a (non-warping) text warp, which the reader maps back to
/// WordArt.
fn write_body_pr(s: &mut String, f: &ShapeFormat, anchor: &str, word_art: bool) {
    s.push_str("<a:bodyPr");
    if let Some(r) = f.text_rotation {
        let _ = write!(s, " rot=\"{r}\"");
    }
    if let Some(v) = f.vert_overflow {
        let _ = write!(s, " vertOverflow=\"{}\"", v.xml());
    }
    if let Some(v) = f.horz_overflow {
        let _ = write!(s, " horzOverflow=\"{}\"", v.xml());
    }
    if let Some(v) = f.vert {
        let _ = write!(s, " vert=\"{}\"", v.xml());
    }
    // Square wrapping is the schema default, so an absent `wrap` stays absent.
    match f.wrap {
        Some(ShapeTextWrap::None) => s.push_str(" wrap=\"none\""),
        Some(ShapeTextWrap::Square) => s.push_str(" wrap=\"square\""),
        None if word_art => s.push_str(" wrap=\"square\""),
        None => {}
    }
    for (k, v) in [("lIns", f.inset_left), ("tIns", f.inset_top), ("rIns", f.inset_right), ("bIns", f.inset_bottom)] {
        if let Some(v) = v {
            let _ = write!(s, " {k}=\"{v}\"");
        }
    }
    let _ = write!(s, " rtlCol=\"0\"{anchor}");
    if f.upright {
        s.push_str(" upright=\"1\"");
    }
    // ECMA-376 Part 1 §21.1.2.1.1: `prstTxWarp` comes before the autofit child.
    let warp = if word_art { "<a:prstTxWarp prst=\"textNoShape\"><a:avLst/></a:prstTxWarp>" } else { "" };
    match f.autofit {
        None if word_art => {
            let _ = write!(s, ">{warp}</a:bodyPr>");
        }
        None => s.push_str("/>"),
        Some(ShapeTextAutofit::None) => {
            let _ = write!(s, ">{warp}<a:noAutofit/></a:bodyPr>");
        }
        Some(ShapeTextAutofit::Shape) => {
            let _ = write!(s, ">{warp}<a:spAutoFit/></a:bodyPr>");
        }
        Some(ShapeTextAutofit::Normal { font_scale, line_reduction }) => {
            let _ = write!(s, ">{warp}<a:normAutofit");
            if let Some(v) = font_scale {
                let _ = write!(s, " fontScale=\"{v}\"");
            }
            if let Some(v) = line_reduction {
                let _ = write!(s, " lnSpcReduction=\"{v}\"");
            }
            s.push_str("/></a:bodyPr>");
        }
    }
}

/// The opening `<xdr:twoCellAnchor>` for a model anchor, carrying Excel's `editAs` when the mode
/// is not the default: omitted for "Move and size with cells", `editAs="oneCell"` for "Move but
/// don't size", `editAs="absolute"` for "Don't move or size". (Excel writes pictures this way;
/// the standalone `oneCellAnchor`/`absoluteAnchor` elements are read on import but not written.)
/// Returns the opening tag and the matching closing tag.
fn anchor_open(sheet: &Sheet, a: &Anchor) -> (String, &'static str) {
    let px = |v: f64| ((v.max(0.0)) * EMU_PER_PX).round() as i64;
    let x1 = sheet.col_left(a.cell.col) + a.dx as f64;
    let y1 = sheet.row_top(a.cell.row) + a.dy as f64;
    let (tc, tr, tdx, tdy) = match a.hidden_end {
        Some(end) if sheet.is_row_hidden(end.cell.row) || sheet.is_col_hidden(end.cell.col) => {
            (end.cell.col, end.cell.row, end.dx as f64, end.dy as f64)
        }
        _ => {
            let x2 = x1 + a.width.max(0.0) as f64;
            let y2 = y1 + a.height.max(0.0) as f64;
            let tc = sheet.col_at(x2);
            let tr = sheet.row_at(y2);
            (tc, tr, x2 - sheet.col_left(tc), y2 - sheet.row_top(tr))
        }
    };
    let edit = match a.mode {
        AnchorMode::MoveAndSize => "",
        AnchorMode::MoveOnly => " editAs=\"oneCell\"",
        AnchorMode::Absolute => " editAs=\"absolute\"",
    };
    let open = format!(
        "<xdr:twoCellAnchor{edit}><xdr:from><xdr:col>{}</xdr:col><xdr:colOff>{}</xdr:colOff><xdr:row>{}</xdr:row><xdr:rowOff>{}</xdr:rowOff></xdr:from><xdr:to><xdr:col>{tc}</xdr:col><xdr:colOff>{}</xdr:colOff><xdr:row>{tr}</xdr:row><xdr:rowOff>{}</xdr:rowOff></xdr:to>",
        a.cell.col,
        px(a.dx as f64),
        a.cell.row,
        px(a.dy as f64),
        px(tdx),
        px(tdy)
    );
    (open, "</xdr:twoCellAnchor>")
}

/// A shape's `<a:xfrm>`, with its rotation and flips (ECMA-376 Part 1 §20.1.7.6) when it has them.
fn shape_xfrm(sh: &Shape) -> String {
    // `xfrm_rot` writes `rot` (when turned); the flips go in after it.
    let plain = xfrm_rot(&sh.anchor, "a:xfrm", sh.rotation);
    let mut attrs = String::new();
    if sh.flip_h {
        attrs.push_str(" flipH=\"1\"");
    }
    if sh.flip_v {
        attrs.push_str(" flipV=\"1\"");
    }
    match plain.strip_prefix("<a:xfrm") {
        Some(rest) if !attrs.is_empty() => match rest.split_once('>') {
            // Keep any `rot` attribute ahead of the flips: `<a:xfrm rot=".."` + flips + `>`.
            Some((rot, tail)) => format!("<a:xfrm{rot}{attrs}>{tail}"),
            None => plain,
        },
        _ => plain,
    }
}

fn xfrm(a: &Anchor, tag: &str) -> String {
    xfrm_rot(a, tag, 0.0)
}

/// `deg` is written as `rot`, in 60000ths of a degree.
fn xfrm_rot(a: &Anchor, tag: &str, deg: f32) -> String {
    let e = |v: f32| ((v.max(0.0) as f64) * EMU_PER_PX).round() as i64;
    let rot = (f64::from(deg.rem_euclid(360.0)) * 60000.0).round() as i64;
    let rot = if rot > 0 { format!(" rot=\"{rot}\"") } else { String::new() };
    format!("<{tag}{rot}><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{}\" cy=\"{}\"/></{tag}>", e(a.width), e(a.height))
}

/// The kept colour element when the shape still has the colour read with it, else [`srgb`].
fn kept_or_srgb(kept: Option<&KeptDmlColor>, c: &Color, theme: &Theme) -> Option<String> {
    match kept {
        Some(k) if k.color == *c => Some(k.xml.clone()),
        _ => srgb(c, theme),
    }
}

pub fn srgb(c: &Color, theme: &Theme) -> Option<String> {
    let [r, g, b] = c.resolve(theme)?;
    Some(format!("<a:srgbClr val=\"{r:02X}{g:02X}{b:02X}\"/>"))
}

/// One drawing object to write.
pub enum Obj<'a> {
    /// A picture, its image relationship id, its kept `a:extLst` (relationship ids rewritten) and
    /// the relationship id of its external link (`a:blip r:link`), if it is linked.
    Image(&'a Image, String, String, Option<String>),
    Chart(&'a gridcraft_model::Chart, String),
    Shape(&'a Shape),
}

fn write_hyperlink(link: Option<&DrawingHyperlink>, rels: &mut crate::write::Rels) -> String {
    let Some(link) = link else { return String::new() };
    let rid = if link.target.starts_with('#') { rels.add("hyperlink", &link.target) } else { rels.add_external("hyperlink", &link.target) };
    let tooltip = link.tooltip.as_ref().map(|t| format!(" tooltip=\"{}\"", esc_attr(t))).unwrap_or_default();
    format!("<a:hlinkClick r:id=\"{rid}\"{tooltip}/>")
}

/// The `cNvPr` ids used in kept anchor XML.
fn kept_ids(kept: &[(usize, String)]) -> HashSet<usize> {
    fn walk(e: &El, ids: &mut HashSet<usize>) {
        if e.name == "cNvPr"
            && let Some(id) = e.attr("id").and_then(|v| v.trim().parse::<usize>().ok())
        {
            ids.insert(id);
        }
        for c in &e.children {
            walk(c, ids);
        }
    }
    let mut ids = HashSet::new();
    for (_, x) in kept {
        if let Ok(el) = crate::xml::parse(x.as_bytes()) {
            walk(&el, &mut ids);
        }
    }
    ids
}

fn write_picture_locks(locks: &Option<PictureLocks>, camera: Option<&CameraTool>) -> String {
    let mut inner = match locks {
        None => "<a:picLocks noChangeAspect=\"1\"/>".to_string(),
        Some(l) => {
            let mut attrs = String::new();
            for (name, enabled) in [
                ("noGrp", l.no_grp),
                ("noSelect", l.no_select),
                ("noRot", l.no_rot),
                ("noChangeAspect", l.no_change_aspect),
                ("noMove", l.no_move),
                ("noResize", l.no_resize),
                ("noEditPoints", l.no_edit_points),
                ("noAdjustHandles", l.no_adjust_handles),
                ("noChangeArrowheads", l.no_change_arrowheads),
                ("noChangeShapeType", l.no_change_shape_type),
                ("noCrop", l.no_crop),
            ] {
                if enabled {
                    let _ = write!(attrs, " {name}=\"1\"");
                }
            }
            if attrs.is_empty() { String::new() } else { format!("<a:picLocks{attrs}/>") }
        }
    };
    if let Some(camera) = camera {
        let _ = write!(
            inner,
            "<a:extLst><a:ext uri=\"{{84589F7E-364E-4C9E-8A38-B11213B215E9}}\"><a14:cameraTool xmlns:a14=\"http://schemas.microsoft.com/office/drawing/2010/main\" cellRange=\"{}\" spid=\"{}\"/></a:ext></a:extLst>",
            esc_attr(&camera.cell_range),
            esc_attr(&camera.spid)
        );
    }
    if inner.is_empty() { "<xdr:cNvPicPr/>".to_string() } else { format!("<xdr:cNvPicPr>{inner}</xdr:cNvPicPr>") }
}

/// An anchor's `xdr:clientData`: `fLocksWithSheet="0"` when "Locked" is off and
/// `fPrintsWithSheet="0"` when "Print object" is off, in schema order; bare when both are at
/// their default, `true`, which is not written. Pictures keep no "Locked" setting yet.
fn client_data(o: &Obj<'_>) -> &'static str {
    let (unlocked, no_print) = match o {
        Obj::Image(i, ..) => (false, i.no_print),
        Obj::Chart(c, _) => (c.unlocked, c.no_print),
        Obj::Shape(s) => (s.unlocked, s.no_print),
    };
    match (unlocked, no_print) {
        (true, true) => "<xdr:clientData fLocksWithSheet=\"0\" fPrintsWithSheet=\"0\"/>",
        (true, false) => "<xdr:clientData fLocksWithSheet=\"0\"/>",
        (false, true) => "<xdr:clientData fPrintsWithSheet=\"0\"/>",
        (false, false) => "<xdr:clientData/>",
    }
}

/// The `hidden` attribute of an object's `cNvPr`, and its `descr` followed by its alt-text
/// `title`. Pictures write their own `descr`; an empty description or title writes none.
fn cnvpr_flags(o: &Obj<'_>) -> (&'static str, String) {
    let (hidden, descr, title) = match o {
        Obj::Image(i, ..) => (i.hidden, "", ""),
        Obj::Chart(c, _) => (c.hidden, c.alt.as_str(), c.alt_title.as_str()),
        Obj::Shape(s) => (s.hidden, s.alt.as_str(), s.alt_title.as_str()),
    };
    let hidden = if hidden { " hidden=\"1\"" } else { "" };
    let mut text = String::new();
    if !descr.is_empty() {
        let _ = write!(text, " descr=\"{}\"", esc_attr(descr));
    }
    if !title.is_empty() {
        let _ = write!(text, " title=\"{}\"", esc_attr(title));
    }
    (hidden, text)
}

/// A chart frame's `cNvPr name`, escaped: the one it was read with, else "Chart N".
fn chart_name(sheet: &Sheet, ch: &gridcraft_model::Chart, id: usize) -> String {
    match sheet.drawing_identity_of(ObjRef::new(ObjKind::Chart, ch.id)).and_then(|d| d.name.as_deref()) {
        Some(name) => esc_attr(name),
        None => format!("Chart {}", id.saturating_sub(1)),
    }
}

/// The object an [`Obj`] writes, as the sheet's [`DrawingIdentity`] entries name it.
fn obj_ref(o: &Obj<'_>) -> ObjRef {
    match o {
        Obj::Image(i, ..) => ObjRef::new(ObjKind::Image, i.id),
        Obj::Chart(c, _) => ObjRef::new(ObjKind::Chart, c.id),
        Obj::Shape(s) => ObjRef::new(ObjKind::Shape, s.id),
    }
}

/// The order to write `objs` in (indices, bottom to top, ECMA-376 Part 1 §20.5.2) with each one's
/// stacking position as read and its `cNvPr id`. Objects read from the file keep their order and
/// their id; one without an id, with 0, or with the id of an object (or kept anchor, `taken`)
/// written before it gets the next free id, as do objects inserted here, which go on top.
fn stacking(sheet: &Sheet, objs: &[Obj<'_>], taken: &HashSet<usize>) -> Vec<(usize, Option<u32>, usize)> {
    let found: Vec<Option<&DrawingIdentity>> = objs.iter().map(|o| sheet.drawing_identity_of(obj_ref(o))).collect();
    let mut order: Vec<usize> = (0..objs.len()).collect();
    order.sort_by_key(|&i| found.get(i).copied().flatten().map_or((true, 0), |d| (false, d.z)));
    let mut used = taken.clone();
    let mut ids: Vec<Option<usize>> = Vec::with_capacity(order.len());
    for &i in &order {
        let read = found.get(i).copied().flatten().map_or(0, |d| d.cnvpr_id as usize);
        ids.push((read > 0 && used.insert(read)).then_some(read));
    }
    let mut next = used.iter().copied().max().unwrap_or(1).max(1);
    order
        .iter()
        .zip(ids)
        .map(|(&i, id)| {
            let id = id.unwrap_or_else(|| {
                next = next.saturating_add(1);
                next
            });
            (i, found.get(i).copied().flatten().map(|d| d.z), id)
        })
        .collect()
}

/// The drawing part for a sheet's objects (relationship ids already assigned), with the kept
/// anchors GridCraft doesn't model (`(position, XML)`, relationship ids rewritten) back at their
/// positions. Objects are written in their stacking order with the ids and names they were read
/// with ([`stacking`]); adds click hyperlink relationships.
pub fn write_drawing(
    wb: &Workbook,
    sheet: &Sheet,
    theme: &Theme,
    objs: &[Obj<'_>],
    kept: &[(usize, String)],
    rels: &mut crate::write::Rels,
) -> String {
    let taken = kept_ids(kept);
    let mut written = 0usize;
    let mut kept = kept.iter().peekable();
    let mut s = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<xdr:wsDr xmlns:xdr=\"http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing\" xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" xmlns:c=\"http://schemas.openxmlformats.org/drawingml/2006/chart\">",
    );
    for (index, z, id) in stacking(sheet, objs, &taken) {
        let Some(o) = objs.get(index) else { continue };
        // A kept anchor goes back below the first object read after it; without positions as
        // read (objects inserted here), at its count.
        while let Some((_, x)) = kept.next_if(|(i, _)| match z {
            Some(z) => *i < z as usize,
            None => *i <= written,
        }) {
            s.push_str(x);
            written += 1;
        }
        written += 1;
        let (hidden, descr) = cnvpr_flags(o);
        let close_tag;
        match o {
            Obj::Image(img, rid, ext_list, link_rid) => {
                let blip_end = if ext_list.is_empty() { "/>".to_string() } else { format!(">{ext_list}</a:blip>") };
                let blip_ref = match (rid.is_empty(), link_rid) {
                    (false, Some(l)) => format!("r:embed=\"{rid}\" r:link=\"{l}\""),
                    (false, None) => format!("r:embed=\"{rid}\""),
                    (true, Some(l)) => format!("r:link=\"{l}\""),
                    (true, None) => String::new(),
                };
                let src_rect = src_rect_xml(&img.crop);
                let pic_macro = match img.macro_name.as_deref() {
                    Some(m) if !m.is_empty() => format!(" macro=\"{}\"", esc_attr(m)),
                    _ => String::new(),
                };
                let locks = write_picture_locks(&img.locks, img.camera.as_ref());
                let link = write_hyperlink(img.hyperlink.as_ref(), rels);
                let name = esc_attr(&img.name.clone().unwrap_or_else(|| format!("Picture {}", id - 1)));
                let (open, close) = anchor_open(sheet, &img.anchor);
                close_tag = close;
                s.push_str(&open);
                let _ = write!(
                    s,
                    "<xdr:pic{}><xdr:nvPicPr><xdr:cNvPr id=\"{id}\" name=\"{name}\" descr=\"{}\"{hidden}>{link}</xdr:cNvPr>{locks}</xdr:nvPicPr><xdr:blipFill><a:blip {blip_ref}{blip_end}{src_rect}<a:stretch><a:fillRect/></a:stretch></xdr:blipFill><xdr:spPr>{}<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom>{}</xdr:spPr></xdr:pic>",
                    pic_macro,
                    esc_attr(&img.alt),
                    xfrm(&img.anchor, "a:xfrm"),
                    write_picture_border(img.border.as_ref(), theme)
                );
            }
            Obj::Chart(ch, rid) if crate::chartex::is_chartex(ch.kind) => {
                // Chartex frames come with a fallback for readers that don't know them.
                let (open, close) = anchor_open(sheet, &ch.anchor);
                close_tag = close;
                s.push_str(&open);
                let (prefix, ns) = crate::chartex::requires(ch.kind);
                let _ = write!(
                    s,
                    "<mc:AlternateContent xmlns:mc=\"http://schemas.openxmlformats.org/markup-compatibility/2006\"><mc:Choice xmlns:{prefix}=\"{ns}\" Requires=\"{prefix}\"><xdr:graphicFrame macro=\"\"><xdr:nvGraphicFramePr><xdr:cNvPr id=\"{id}\" name=\"{}\"{descr}{hidden}/><xdr:cNvGraphicFramePr/></xdr:nvGraphicFramePr>{}<a:graphic><a:graphicData uri=\"http://schemas.microsoft.com/office/drawing/2014/chartex\"><cx:chart xmlns:cx=\"http://schemas.microsoft.com/office/drawing/2014/chartex\" r:id=\"{rid}\"/></a:graphicData></a:graphic></xdr:graphicFrame></mc:Choice><mc:Fallback><xdr:sp macro=\"\" textlink=\"\"><xdr:nvSpPr><xdr:cNvPr id=\"0\" name=\"\"{hidden}/><xdr:cNvSpPr><a:spLocks noTextEdit=\"1\"/></xdr:cNvSpPr></xdr:nvSpPr><xdr:spPr>{}<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></xdr:spPr><xdr:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr lang=\"en-US\"/><a:t>This chart type can't be shown by this application.</a:t></a:r></a:p></xdr:txBody></xdr:sp></mc:Fallback></mc:AlternateContent>",
                    chart_name(sheet, ch, id),
                    xfrm(&ch.anchor, "xdr:xfrm"),
                    xfrm(&ch.anchor, "a:xfrm")
                );
            }
            Obj::Chart(ch, rid) => {
                let (open, close) = anchor_open(sheet, &ch.anchor);
                close_tag = close;
                s.push_str(&open);
                let _ = write!(
                    s,
                    "<xdr:graphicFrame macro=\"\"><xdr:nvGraphicFramePr><xdr:cNvPr id=\"{id}\" name=\"{}\"{descr}{hidden}/><xdr:cNvGraphicFramePr/></xdr:nvGraphicFramePr>{}<a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/chart\"><c:chart r:id=\"{rid}\"/></a:graphicData></a:graphic></xdr:graphicFrame>",
                    chart_name(sheet, ch, id),
                    xfrm(&ch.anchor, "xdr:xfrm")
                );
            }
            Obj::Shape(sh) if sh.kind == ShapeKind::Equation => {
                let (open, close) = anchor_open(sheet, &sh.anchor);
                close_tag = close;
                s.push_str(&open);
                write_equation(&mut s, sh, id, theme);
            }
            Obj::Shape(sh) => {
                let link = write_hyperlink(sh.hyperlink.as_ref(), rels);
                let name = esc_attr(&sh.name.clone().unwrap_or_else(|| format!("Shape {}", id - 1)));
                let (open, close) = anchor_open(sheet, &sh.anchor);
                close_tag = close;
                s.push_str(&open);
                if let Some(xml) = ink::write(sh, theme, id, &link, &descr) {
                    s.push_str(&xml);
                    s.push_str(client_data(o));
                    s.push_str(close_tag);
                    continue;
                }
                let (prst, tx) = match sh.kind {
                    ShapeKind::Rectangle => ("rect", false),
                    ShapeKind::RoundedRectangle => ("roundRect", false),
                    ShapeKind::Ellipse => ("ellipse", false),
                    ShapeKind::Triangle => ("triangle", false),
                    ShapeKind::Line | ShapeKind::Arrow => ("line", false),
                    // Equations are written by `write_equation`; this arm keeps the match whole.
                    ShapeKind::TextBox | ShapeKind::WordArt | ShapeKind::Equation => ("rect", true),
                    ShapeKind::Icon | ShapeKind::Ink | ShapeKind::Freeform => ("rect", false),
                };
                let host = wb.sheet_index(&sheet.name).unwrap_or(0);
                let text_link = written_text_link(wb, host, sh);
                let _ = write!(
                    s,
                    "<xdr:sp macro=\"{}\" textlink=\"{}\"><xdr:nvSpPr><xdr:cNvPr id=\"{id}\" name=\"{name}\"{descr}{hidden}>{link}</xdr:cNvPr><xdr:cNvSpPr{}/></xdr:nvSpPr><xdr:spPr>{}",
                    esc_attr(sh.macro_name.as_deref().unwrap_or("")),
                    esc_attr(text_link.unwrap_or("")),
                    if tx { " txBox=\"1\"" } else { "" },
                    shape_xfrm(sh)
                );
                write_geometry(&mut s, prst, sh);
                if sh.format.no_fill {
                    s.push_str("<a:noFill/>");
                } else if let Some(c) = kept_or_srgb(sh.format.fill_source.as_ref(), &sh.fill, theme) {
                    let _ = write!(s, "<a:solidFill>{c}</a:solidFill>");
                }
                let line_c = kept_or_srgb(sh.format.line_source.as_ref(), &sh.line, theme);
                if sh.format.no_line {
                    s.push_str("<a:ln><a:noFill/></a:ln>");
                } else if line_c.is_some() || sh.kind == ShapeKind::Arrow {
                    // The width is written only when the shape has one, so a shape without it reads back the same.
                    let cap = line_effects::cap_attr(&sh.format);
                    match sh.format.line_width_emu {
                        Some(w) => {
                            let _ = write!(s, "<a:ln w=\"{w}\"{cap}>");
                        }
                        None => {
                            let _ = write!(s, "<a:ln{cap}>");
                        }
                    }
                    match line_c {
                        Some(c) => {
                            let _ = write!(s, "<a:solidFill>{c}</a:solidFill>");
                        }
                        None => s.push_str("<a:solidFill><a:srgbClr val=\"000000\"/></a:solidFill>"),
                    }
                    line_effects::write_dash_join(&mut s, &sh.format);
                    if sh.kind == ShapeKind::Arrow {
                        s.push_str("<a:tailEnd type=\"triangle\"/>");
                    }
                    s.push_str("</a:ln>");
                }
                line_effects::write_effects(&mut s, &sh.format);
                s.push_str("</xdr:spPr>");
                if let Some(st) = &sh.format.style {
                    shape_style::write(&mut s, st);
                }
                // The field id only needs to be unique within the file: the sheet and object ids make it so.
                let field = text_link.map(|_| format!("{{00000000-0000-4000-8004-{:04X}{:08X}}}", host & 0xFFFF, id & 0xFFFF_FFFF));
                write_text_body(&mut s, sh, theme, field.as_deref());
                s.push_str("</xdr:sp>");
            }
        }
        s.push_str(client_data(o));
        s.push_str(close_tag);
    }
    for (_, x) in kept {
        s.push_str(x);
    }
    s.push_str("</xdr:wsDr>");
    s
}

/// A text run's `a:rPr` attributes (size, bold, italic) and children in schema order (outline,
/// fill, effects, then the typeface on `a:latin`, `a:ea` and `a:cs`).
fn run_props(f: &ShapeFormat, theme: &Theme) -> (String, String) {
    let mut attrs = String::new();
    if let Some(sz) = f.font_size.filter(|v| v.is_finite()) {
        let _ = write!(attrs, " sz=\"{}\"", (sz.clamp(1.0, 4000.0) * 100.0).round() as u32);
    }
    if f.bold {
        attrs.push_str(" b=\"1\"");
    }
    if f.italic {
        attrs.push_str(" i=\"1\"");
    }
    let mut body = String::new();
    if let Some((c, w)) = &f.text_outline
        && let Some(c) = srgb(c, theme)
    {
        let emu = (w.clamp(0.0, 100.0) * 12700.0).round() as u32;
        let _ = write!(body, "<a:ln w=\"{emu}\"><a:solidFill>{c}</a:solidFill></a:ln>");
    }
    if let Some(c) = f.text_color.as_ref().and_then(|c| srgb(c, theme)) {
        let _ = write!(body, "<a:solidFill>{c}</a:solidFill>");
    }
    if let Some(c) = f.text_shadow.as_ref().and_then(|c| srgb(c, theme)) {
        let _ = write!(
            body,
            "<a:effectLst><a:outerShdw blurRad=\"38100\" dist=\"38100\" dir=\"2700000\" algn=\"tl\" rotWithShape=\"0\">{c}</a:outerShdw></a:effectLst>"
        );
    }
    if let Some(font) = &f.font {
        // One typeface for every script: Latin, East Asian and complex script.
        let font = esc_attr(font);
        let _ = write!(body, "<a:latin typeface=\"{font}\"/><a:ea typeface=\"{font}\"/><a:cs typeface=\"{font}\"/>");
    }
    (attrs, body)
}

/// File extension for an image MIME type.
pub fn image_ext(mime: &str, data: &[u8]) -> &'static str {
    match mime.to_ascii_lowercase().as_str() {
        "image/png" => "png",
        "image/jpeg" | "image/jpg" => "jpeg",
        "image/gif" => "gif",
        "image/bmp" => "bmp",
        "image/tiff" => "tiff",
        "image/svg+xml" => "svg",
        "image/x-emf" => "emf",
        "image/x-wmf" => "wmf",
        "image/webp" => "webp",
        _ => {
            if data.starts_with(b"\x89PNG") {
                "png"
            } else if data.starts_with(&[0xFF, 0xD8]) {
                "jpeg"
            } else if data.starts_with(b"GIF8") {
                "gif"
            } else {
                "png"
            }
        }
    }
}

pub fn image_content_type(ext: &str) -> &'static str {
    match ext {
        "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "tiff" => "image/tiff",
        "svg" => "image/svg+xml",
        "emf" => "image/x-emf",
        "wmf" => "image/x-wmf",
        "webp" => "image/webp",
        _ => "image/png",
    }
}

#[cfg(test)]
mod theme_override_tests {
    use super::{read_theme_override, valid_theme_override};
    use crate::package::Package;
    use crate::read::Ctx;
    use std::io::{Cursor, Write};

    #[test]
    fn override_requires_one_complete_xml_root() {
        assert!(valid_theme_override(b"<a:themeOverride xmlns:a=\"urn:test\"/>"));
        assert!(valid_theme_override(b"<themeOverride><fontScheme/></themeOverride>"));
        for bad in [
            "<themeOverride>",
            "<themeOverride><fontScheme></themeOverride>",
            "<themeOverride/><themeOverride/>",
            "<themeOverride/>trailing text",
            "<themeOverride bad/>",
            "<themeOverride><![CDATA[unfinished",
        ] {
            assert!(!valid_theme_override(bad.as_bytes()), "{bad}");
        }
    }

    #[test]
    fn override_size_limit_warns_and_keeps_the_workbook_readable() {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file("xl/charts/_rels/chart1.xml.rels", zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(br#"<Relationships><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/themeOverride" Target="../theme/themeOverride1.xml"/></Relationships>"#).unwrap();
        zip.start_file("xl/theme/themeOverride1.xml", zip::write::SimpleFileOptions::default()).unwrap();
        let mut payload = b"<themeOverride>".to_vec();
        payload.resize(4 * 1024 * 1024, b' ');
        payload.extend_from_slice(b"</themeOverride>");
        zip.write_all(&payload).unwrap();
        let bytes = zip.finish().unwrap().into_inner();
        let mut cx = Ctx::new(Package::open(&bytes).unwrap());
        assert!(read_theme_override(&mut cx, "xl/charts/chart1.xml").unwrap().is_none());
        assert_eq!(cx.report.warnings.len(), 1);
        assert!(cx.report.warnings.first().unwrap().contains("theme override"));
        assert!(cx.pkg.read("xl/charts/_rels/chart1.xml.rels").unwrap().is_some());
    }
}

#[cfg(test)]
mod custom_geometry_tests {
    use super::{read_custom_paths, write_custom_geometry};
    use gridcraft_model::PathCommand;

    const GEOM: &str = r#"<a:custGeom><a:pathLst><a:path w="100" h="50" fill="none" stroke="0"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:cubicBezTo><a:pt x="10" y="0"/><a:pt x="20" y="50"/><a:pt x="30" y="50"/></a:cubicBezTo><a:quadBezTo><a:pt x="40" y="0"/><a:pt x="50" y="25"/></a:quadBezTo><a:arcTo wR="10" hR="5" stAng="0" swAng="5400000"/><a:close/></a:path><a:path w="10" h="10"><a:moveTo><a:pt x="1" y="2"/></a:moveTo></a:path></a:pathLst></a:custGeom>"#;

    #[test]
    fn every_path_command_survives_a_write_and_read() {
        let el = crate::xml::parse(GEOM.as_bytes()).unwrap();
        let paths = read_custom_paths(&el).unwrap();
        assert_eq!(paths.len(), 2);
        assert!(!paths[0].fill && !paths[0].stroke && paths[1].fill && paths[1].stroke);
        assert_eq!(paths[0].commands[1], PathCommand::CubicBezTo([(10, 0), (20, 50), (30, 50)]));
        assert_eq!(paths[0].commands[3], PathCommand::ArcTo { w_r: 10, h_r: 5, st_ang: 0, sw_ang: 5_400_000 });
        let mut xml = String::new();
        write_custom_geometry(&mut xml, &paths);
        let again = read_custom_paths(&crate::xml::parse(xml.as_bytes()).unwrap()).unwrap();
        assert_eq!(again, paths);
    }

    #[test]
    fn guide_named_coordinates_keep_the_rectangle_fallback() {
        let guided = GEOM.replace(r#"<a:pt x="10" y="0"/>"#, r#"<a:pt x="x1" y="0"/>"#);
        assert!(read_custom_paths(&crate::xml::parse(guided.as_bytes()).unwrap()).is_none());
        assert!(read_custom_paths(&crate::xml::parse(b"<a:custGeom><a:pathLst/></a:custGeom>").unwrap()).is_none());
    }

    #[test]
    fn path_fill_modes_read_as_fill_and_shade() {
        use gridcraft_model::PathShade;
        let xml = r#"<a:custGeom><a:pathLst><a:path fill="norm"/><a:path fill="darken"/><a:path fill="bogus"/><a:path fill="none"/></a:pathLst></a:custGeom>"#;
        let paths = read_custom_paths(&crate::xml::parse(xml.as_bytes()).unwrap()).unwrap();
        let got: Vec<_> = paths.iter().map(|p| (p.fill, p.shade)).collect();
        assert_eq!(got, [(true, PathShade::Norm), (true, PathShade::Darken), (true, PathShade::Norm), (false, PathShade::Norm)]);
    }
}

#[cfg(test)]
mod colour_transform_tests {
    use super::dml_color_resolved;
    use gridcraft_model::{Color, Theme};

    fn resolved(fill: &str) -> Option<Color> {
        let xml = format!(r#"<a:solidFill xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">{fill}</a:solidFill>"#);
        let el = crate::xml::parse(xml.as_bytes()).unwrap();
        dml_color_resolved(&el, &Theme::default().colors)
    }

    #[test]
    fn shade_is_applied_in_linear_light() {
        assert_eq!(resolved(r#"<a:schemeClr val="lt1"><a:shade val="50000"/></a:schemeClr>"#), Some(Color::Rgb(0xBCBCBC)));
        assert_eq!(resolved(r#"<a:srgbClr val="FFFFFF"><a:shade val="85000"/></a:srgbClr>"#), Some(Color::Rgb(0xEDEDED)));
        assert_eq!(resolved(r#"<a:srgbClr val="4F81BD"><a:shade val="50000"/></a:srgbClr>"#), Some(Color::Rgb(0x385D8A)));
    }

    #[test]
    fn tint_mirrors_shade_and_plain_colours_are_unchanged() {
        assert_eq!(resolved(r#"<a:srgbClr val="000000"><a:tint val="50000"/></a:srgbClr>"#), Some(Color::Rgb(0xBCBCBC)));
        assert_eq!(resolved(r#"<a:schemeClr val="accent1"/>"#), Some(Color::Theme(4, 0)));
        assert_eq!(resolved(r#"<a:srgbClr val="FF0000"/>"#), Some(Color::Rgb(0xFF0000)));
        // Hostile values are clamped, never a crash.
        assert_eq!(resolved(r#"<a:srgbClr val="808080"><a:shade val="-5"/><a:tint val="NaN"/></a:srgbClr>"#), Some(Color::Rgb(0)));
    }
}

#[cfg(test)]
mod kept_color_tests {
    use super::kept_dml_color;
    use gridcraft_model::Color;

    fn kept(xml: &str) -> Option<String> {
        let el = crate::xml::parse(xml.as_bytes()).unwrap();
        kept_dml_color(&el, Color::Auto).map(|k| k.xml)
    }

    #[test]
    fn only_parsed_values_are_written() {
        let xml = r#"<a:solidFill><a:schemeClr val="accent3"><a:lumMod val="x&quot;/&gt;"/><a:foo val="1"/><a:inv/><a:alpha val=" 50000 "/></a:schemeClr></a:solidFill>"#;
        assert_eq!(kept(xml).as_deref(), Some(r#"<a:schemeClr val="accent3"><a:inv/><a:alpha val="50000"/></a:schemeClr>"#));
    }

    #[test]
    fn plain_rgb_and_system_colours_are_not_kept() {
        assert_eq!(kept(r#"<a:solidFill><a:srgbClr val="112233"/></a:solidFill>"#), None);
        assert_eq!(kept(r#"<a:solidFill><a:sysClr val="windowText" lastClr="000000"><a:shade val="1"/></a:sysClr></a:solidFill>"#), None);
        assert_eq!(kept(r#"<a:solidFill><a:srgbClr val="zz"><a:shade val="1"/></a:srgbClr></a:solidFill>"#), None);
        assert_eq!(kept(r#"<a:solidFill><a:schemeClr val="phClr"/></a:solidFill>"#).as_deref(), Some(r#"<a:schemeClr val="phClr"/>"#));
    }
}

#[cfg(test)]
mod math_fallback_tests {
    use super::*;

    #[test]
    fn fallback_uses_one_alternative_and_ignores_properties() {
        let tb = crate::xml::parse(br#"<txBody><p><rPr><t>hidden</t></rPr><r><t>before </t></r><AlternateContent><Choice><r><t>choice</t></r></Choice><Fallback><r><t>fallback</t></r></Fallback></AlternateContent><r><t> after</t></r></p><p><r><t>next</t></r></p></txBody>"#).unwrap();
        assert_eq!(math_body_text(&tb), "before fallback after\nnext");
    }

    #[test]
    fn fallback_output_cap_keeps_utf8_intact() {
        let xml = format!("<txBody><p><r><t>a{}</t></r></p></txBody>", "λ".repeat(1 << 19));
        let tb = crate::xml::parse(xml.as_bytes()).unwrap();
        let text = math_body_text(&tb);
        assert_eq!(text.len(), (1 << 20) - 1);
        assert!(text.starts_with('a') && text.ends_with('λ'));
    }
}
