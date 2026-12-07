use super::{
    Anchor, CellPicture, CellRef, Color, EngineError, Image, Json, MAX_OBJECT_OFFSET, ObjKind, ObjRef, PROTECTED, Result, Session, Shape, ShapeKind,
    Sparkline, SparklineKind, anchor_mode_name, anchor_mode_param, bad, bool_param, cell_param, edit, f64_param, json, locked_cell_error, ok,
    size_cap, str_param, u32_param,
};

#[cfg(test)]
pub(super) fn compiled() -> bool {
    true
}

pub(super) fn insert_sparkline(s: &mut Session, p: &Json) -> Result<Json> {
    let src = str_param(p, "range").ok_or_else(|| bad("insert.sparkline", "missing `range`"))?.to_string();
    // One sparkline reads one row or one column ([MS-XLSX] CT_Sparkline): Excel refuses a file
    // whose sparkline reads a block of several rows and columns.
    let (sheet_name, body) = gridcraft_core::split_sheet(src.trim());
    let area = match sheet_name {
        Some(name) if name.is_empty() => None,
        _ => gridcraft_core::RangeRef::parse(body),
    };
    let area = area.ok_or_else(|| bad("insert.sparkline", "`range` is not a valid reference"))?;
    if area.height() > 1 && area.width() > 1 {
        return Err(EngineError::Other("Data reference is not valid.".into()));
    }
    let loc = cell_param(s, p, "location")?.ok_or_else(|| bad("insert.sparkline", "missing `location`"))?;
    let kind = match str_param(p, "type") {
        Some("column") => SparklineKind::Column,
        Some("winLoss") => SparklineKind::WinLoss,
        _ => SparklineKind::Line,
    };
    let markers = bool_param(p, "markers").unwrap_or(false);
    let sheet = s.doc()?.wb.active_sheet();
    edit(s, |cx| {
        let sh = cx.sheet_mut(sheet)?;
        sh.sparklines.retain(|x| x.cell != loc);
        // A new Win/Loss sparkline shows its losses in the negative-points colour.
        let group = gridcraft_model::SparklineGroup { negative: kind == SparklineKind::WinLoss, ..Default::default() };
        sh.sparklines.push(Sparkline { cell: loc, source: src.clone(), kind, color: Color::Theme(4, 0), markers, group });
        Ok(Json::Null)
    })
}

pub(super) fn insert_picture(s: &mut Session, p: &Json) -> Result<Json> {
    let placement = str_param(p, "placement").unwrap_or("overCells");
    if !matches!(placement, "cell" | "overCells") {
        return Err(bad("insert.picture", "placement must be cell or overCells"));
    }
    let data = if let Some(b) = str_param(p, "base64") {
        crate::io::base64_decode(b).ok_or_else(|| bad("insert.picture", "invalid base64"))?
    } else if let Some(path) = str_param(p, "path") {
        crate::io::read_file(path)?
    } else {
        s.ui_requests.push(crate::UiRequest::Dialog("insertPicture".into(), json!({"placement": placement})));
        return ok();
    };
    if placement == "cell" {
        let mime = validate_cell_picture(&data)?;
        let d = s.doc()?;
        let sheet = d.wb.active_sheet();
        let sh = d.wb.active().ok_or(EngineError::NoDocument)?;
        let at = match str_param(p, "at") {
            Some(a) => CellRef::parse(a).ok_or_else(|| bad("insert.picture", "invalid cell address"))?,
            None => d.selection.active,
        };
        let at = sh.merge_at(at).map(|r| r.start).unwrap_or(at);
        let style = sh.style_id(at);
        if sh.is_protected() && d.wb.styles.get(style).protection.locked && locked_cell_error(sh, at, &d.unlocked_ranges).is_some() {
            return Err(EngineError::Other("The cell you're trying to change is on a protected sheet.".into()));
        }
        let picture = CellPicture { data, mime: mime.into(), alt: str_param(p, "alt").unwrap_or("").into(), sizing: Default::default() };
        return edit(s, |cx| {
            cx.sheet_mut(sheet)?.set_picture(at, std::sync::Arc::new(picture));
            cx.touch(sheet, at);
            Ok(json!({"cell": at.a1(), "placement": "cell"}))
        });
    }
    if data.len() > 64 * 1024 * 1024 {
        return Err(bad("insert.picture", "image larger than 64 MB"));
    }
    let mime = str_param(p, "mime")
        .map(str::to_string)
        .unwrap_or_else(|| if data.starts_with(&[0x89, b'P', b'N', b'G']) { "image/png".into() } else { "image/jpeg".into() });
    let (w, h) = crate::io::image_size(&data).unwrap_or((320, 240));
    let d = s.doc()?;
    // Sheet protection locks drawing objects, as for a text box's text.
    if d.wb.active().is_some_and(|sh| sh.is_protected()) {
        return Err(EngineError::Other(PROTECTED.into()));
    }
    let id = d.wb.next_object_id();
    let at = cell_param(s, p, "at")?.unwrap_or(d.selection.active);
    let scale = (640.0 / w.max(1) as f32).min(1.0);
    let img = Image {
        macro_name: None,
        crop: [0.0; 4],
        camera: None,
        locks: None,
        hidden: false,
        no_print: false,
        hyperlink: None,
        name: None,
        id,
        anchor: Anchor {
            cell: at,
            dx: 0.0,
            dy: 0.0,
            width: f64_param(p, "width").map(|v| v as f32).unwrap_or(w as f32 * scale),
            height: f64_param(p, "height").map(|v| v as f32).unwrap_or(h as f32 * scale),
            // Excel inserts pictures as "Move but don't size with cells" (`editAs="oneCell"`).
            mode: anchor_mode_param(p).unwrap_or(gridcraft_model::AnchorMode::MoveOnly),
            hidden_end: None,
        },
        data: data.into(),
        mime,
        alt: str_param(p, "alt").unwrap_or("").into(),
        blip_ext: Vec::new(),
        border: None,
        link: None,
    };
    let sheet = d.wb.active_sheet();
    edit(s, |cx| {
        cx.sheet_mut(sheet)?.images.push(img);
        Ok(json!({"image": id}))
    })
}

/// Validate before mutating the workbook; header dimensions alone do not prove the pixels decode.
fn validate_cell_picture(data: &[u8]) -> Result<&'static str> {
    if data.len() > 16 * 1024 * 1024 {
        return Err(bad("insert.picture", "cell pictures must be at most 16 MiB"));
    }
    let format = image::guess_format(data).map_err(|_| bad("insert.picture", "choose a valid PNG or JPEG picture"))?;
    let mime = match format {
        image::ImageFormat::Png => "image/png",
        image::ImageFormat::Jpeg => "image/jpeg",
        _ => return Err(bad("insert.picture", "cell pictures support PNG and JPEG")),
    };
    let (width, height) = image::ImageReader::with_format(std::io::Cursor::new(data), format)
        .into_dimensions()
        .map_err(|_| bad("insert.picture", "invalid image dimensions"))?;
    if width == 0 || height == 0 || width > 8192 || height > 8192 || u64::from(width) * u64::from(height) > 16_000_000 {
        return Err(bad("insert.picture", "cell pictures are limited to 8192 pixels per side and 16 million pixels"));
    }
    let mut reader = image::ImageReader::with_format(std::io::Cursor::new(data), format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    reader.decode().map_err(|_| bad("insert.picture", "picture cannot be decoded within the 64 MiB limit"))?;
    Ok(mime)
}

pub(super) fn insert_shape(s: &mut Session, p: &Json) -> Result<Json> {
    // A preset the renderer draws; `kind` stays the closest kind GridCraft draws without it.
    let geometry = match p.get("preset") {
        None | Some(Json::Null) => None,
        Some(_) if p.get("kind").is_some_and(|k| !k.is_null()) => return Err(bad("insert.shape", "give `kind` or `preset`, not both")),
        Some(Json::String(preset)) if super::shape_gallery::drawn(preset) => Some(super::shape_gallery::preset_geometry(preset)),
        Some(_) => return Err(bad("insert.shape", "`preset` must be a preset shape GridCraft draws (see insert.shapeGallery)")),
    };
    let kind = match geometry.as_ref().map(|g| g.preset.as_str()) {
        Some("triangle") => "triangle",
        Some(_) => "rectangle",
        None => str_param(p, "kind").unwrap_or("rectangle"),
    };
    let kind = match kind {
        "roundedRectangle" => ShapeKind::RoundedRectangle,
        "ellipse" | "oval" => ShapeKind::Ellipse,
        "triangle" => ShapeKind::Triangle,
        "line" => ShapeKind::Line,
        "arrow" => ShapeKind::Arrow,
        "textBox" => ShapeKind::TextBox,
        _ => ShapeKind::Rectangle,
    };
    let d = s.doc()?;
    let id = d.wb.next_object_id();
    let at = cell_param(s, p, "at")?.unwrap_or(d.selection.active);
    let fill = crate::cmd::format::color_param(p.get("fill")).unwrap_or(if kind == ShapeKind::TextBox {
        Color::rgb(255, 255, 255)
    } else {
        Color::Theme(4, 0)
    });
    let line = crate::cmd::format::color_param(p.get("line")).unwrap_or(if kind == ShapeKind::TextBox {
        Color::rgb(0x80, 0x80, 0x80)
    } else {
        Color::Theme(4, -250)
    });
    let shape = Shape {
        macro_name: None,
        alt: String::new(),
        hidden: false,
        no_print: false,
        unlocked: false,
        alt_title: String::new(),
        hyperlink: None,
        name: None,
        flip_h: false,
        flip_v: false,
        math: Default::default(),
        text_link: None,
        id,
        kind,
        geometry,
        anchor: Anchor {
            cell: at,
            dx: 0.0,
            dy: 0.0,
            width: f64_param(p, "width").unwrap_or(144.0) as f32,
            height: f64_param(p, "height").unwrap_or(if kind == ShapeKind::Line { 0.0 } else { 96.0 }) as f32,
            mode: anchor_mode_param(p).unwrap_or_default(),
            hidden_end: None,
        },
        fill,
        line,
        text: str_param(p, "text").unwrap_or("").into(),
        format: Default::default(),
        rotation: 0.0,
    };
    let sheet = d.wb.active_sheet();
    edit(s, |cx| {
        cx.sheet_mut(sheet)?.shapes.push(shape);
        Ok(json!({"shape": id}))
    })
}

/// A text box holds at most as many characters as a cell.
const SHAPE_TEXT_MAX_CHARS: usize = 32_767;

pub(super) fn shape_set_text(s: &mut Session, p: &Json) -> Result<Json> {
    let id =
        p.get("id").and_then(Json::as_u64).and_then(|id| u32::try_from(id).ok()).ok_or_else(|| bad("shape.setText", "`id` must be a text box id"))?;
    let text = str_param(p, "text").ok_or_else(|| bad("shape.setText", "`text` must be a string"))?;
    if text.chars().nth(SHAPE_TEXT_MAX_CHARS).is_some() {
        return Err(bad("shape.setText", "`text` is longer than 32,767 characters"));
    }
    let d = s.doc()?;
    let sheet = d.wb.active_sheet();
    let sh = d.wb.active().ok_or_else(|| bad("shape.setText", "no such text box"))?;
    let shape = sh.shapes.iter().find(|shape| shape.id == id).ok_or_else(|| bad("shape.setText", "no such text box"))?;
    if !matches!(shape.kind, ShapeKind::TextBox | ShapeKind::WordArt) {
        return Err(bad("shape.setText", "the shape is not a text box"));
    }
    if shape.kind == ShapeKind::WordArt && text.is_empty() {
        return Err(bad("shape.setText", "WordArt text must not be empty"));
    }
    if shape.kind == ShapeKind::WordArt && text.chars().nth(crate::cmd::wordart::MAX_CHARS).is_some() {
        return Err(bad("shape.setText", format!("`text` is longer than {} characters", crate::cmd::wordart::MAX_CHARS)));
    }
    // Sheet protection locks drawing objects (there is no "edit objects" allowance yet).
    if sh.is_protected() {
        return Err(EngineError::Other(PROTECTED.into()));
    }
    // Typing text into a box linked to a cell replaces the link with that text, even the text
    // the box already shows.
    if shape.text == text && shape.text_link.is_none() {
        return ok();
    }
    edit(s, |cx| {
        let shape = cx.sheet_mut(sheet)?.shapes.iter_mut().find(|shape| shape.id == id).ok_or_else(|| bad("shape.setText", "no such text box"))?;
        shape.text = text.into();
        shape.text_link = None;
        Ok(Json::Null)
    })
}

/// The floating object a `{kind, id}` command names on the active sheet. Unknown kinds and
/// objects are errors, so a stale id never succeeds silently.
fn object_param(s: &Session, p: &Json, cmd: &str) -> Result<(usize, ObjRef)> {
    let id = u32_param(p, "id").ok_or_else(|| bad(cmd, "missing `id`"))?;
    let kind =
        str_param(p, "kind").and_then(ObjKind::parse).ok_or_else(|| bad(cmd, "kind must be chart, image, shape, slicer, equation or control"))?;
    let d = s.doc()?;
    let sheet = d.wb.active_sheet();
    let o = ObjRef::new(kind, id);
    if !d.wb.sheet(sheet).is_some_and(|sh| sh.has_object(o)) {
        return Err(bad(cmd, "no such object"));
    }
    // A locked form control on a protected sheet stays as it is.
    crate::cmd::controls::check_objects_unlocked(s, sheet, kind, &[id])?;
    Ok((sheet, o))
}

/// The floating objects an `objects: [{kind, id}, ...]` parameter names on the active sheet, in
/// order and without repeats; `None` when the parameter is absent. A malformed entry, an object
/// that is not there or a locked control on a protected sheet is an error, so nothing changes.
pub(crate) fn objects_param(s: &Session, p: &Json, cmd: &str) -> Result<Option<(usize, Vec<ObjRef>)>> {
    let Some(list) = p.get("objects") else { return Ok(None) };
    let list = list.as_array().ok_or_else(|| bad(cmd, "`objects` must be an array of {kind, id}"))?;
    let d = s.doc()?;
    let sheet = d.wb.active_sheet();
    let sh = d.wb.sheet(sheet).ok_or(EngineError::NoDocument)?;
    let mut out: Vec<ObjRef> = Vec::with_capacity(list.len());
    for entry in list {
        let id = u32_param(entry, "id").ok_or_else(|| bad(cmd, "each object needs an `id`"))?;
        let kind = str_param(entry, "kind")
            .and_then(ObjKind::parse)
            .ok_or_else(|| bad(cmd, "kind must be chart, image, shape, slicer, equation or control"))?;
        let o = ObjRef::new(kind, id);
        if !sh.has_object(o) {
            return Err(bad(cmd, format!("no such object: {} {id}", kind.name())));
        }
        if !out.contains(&o) {
            out.push(o);
        }
    }
    for o in &out {
        crate::cmd::controls::check_objects_unlocked(s, sheet, o.kind, &[o.id])?;
    }
    Ok(Some((sheet, out)))
}

pub(super) fn delete_object(s: &mut Session, p: &Json) -> Result<Json> {
    if let Some((sheet, list)) = objects_param(s, p, "object.delete")? {
        return edit(s, |cx| {
            let sh = cx.sheet_mut(sheet)?;
            for o in &list {
                sh.remove_object(*o);
            }
            Ok(json!({"deleted": list}))
        });
    }
    let (sheet, o) = object_param(s, p, "object.delete")?;
    edit(s, |cx| {
        cx.sheet_mut(sheet)?.remove_object(o);
        Ok(json!({"deleted": o}))
    })
}

pub(super) fn move_object(s: &mut Session, p: &Json) -> Result<Json> {
    let (sheet, o) = object_param(s, p, "object.move")?;
    let at = cell_param(s, p, "at")?;
    let rotation = f64_param(p, "rotation").filter(|v| v.is_finite());
    if rotation.is_some() {
        let ink = s.doc()?.wb.sheet(sheet).is_some_and(|sh| sh.shapes.iter().any(|x| x.id == o.id && x.kind == ShapeKind::Ink));
        if o.kind != ObjKind::Shape || ink {
            return Err(bad("object.move", "only shapes other than ink rotate"));
        }
        if s.doc()?.wb.sheet(sheet).is_some_and(|sh| sh.is_protected()) {
            return Err(EngineError::Other(PROTECTED.into()));
        }
    }
    edit(s, |cx| {
        let sh = cx.sheet_mut(sheet)?;
        let ink = o.kind == ObjKind::Shape && sh.shapes.iter().any(|x| x.id == o.id && x.kind == ShapeKind::Ink);
        let Some(a) = sh.object_anchor_mut(o) else { return Err(bad("object.move", "no such object")) };
        let old_size = (a.width, a.height);
        let moved_cell = at.is_some_and(|cell| cell != a.cell);
        let horizontal = !moved_cell && (p.get("dx").is_some() || p.get("width").is_some());
        let vertical = !moved_cell && (p.get("dy").is_some() || p.get("height").is_some());
        if moved_cell {
            a.hidden_end = None;
        }
        if let Some(at) = at {
            a.cell = at;
        }
        if let Some(v) = f64_param(p, "dx") {
            a.dx = v.clamp(-MAX_OBJECT_OFFSET, MAX_OBJECT_OFFSET) as f32;
        }
        if let Some(v) = f64_param(p, "dy") {
            a.dy = v.clamp(-MAX_OBJECT_OFFSET, MAX_OBJECT_OFFSET) as f32;
        }
        if let Some(v) = f64_param(p, "width") {
            a.width = v.clamp(1.0, size_cap(a.width)) as f32;
        }
        if let Some(v) = f64_param(p, "height") {
            a.height = v.clamp(0.0, size_cap(a.height)) as f32;
        }
        if ink {
            // A stroke keeps at least one point in each axis, so a later resize can bring it back.
            a.width = a.width.max(1.0);
            a.height = a.height.max(1.0);
        }
        let snapshot = *a;
        if let Some(end) = snapshot.hidden_end {
            // A resize along an axis whose far marker is hidden moves that marker with it.
            let end = crate::cmd::sheet::update_hidden_end(sh, &snapshot, end, horizontal, vertical);
            if let Some(a) = sh.object_anchor_mut(o) {
                a.hidden_end = end;
            }
        }
        if ink
            && (snapshot.width, snapshot.height) != old_size
            && let Some(shape) = sh.shapes.iter_mut().find(|x| x.id == o.id)
        {
            // The stroke's points are relative to its frame: they scale with it (undo restores the
            // whole sheet, so the original points come back exactly).
            crate::cmd::draw::resize_ink(shape, old_size, (snapshot.width, snapshot.height));
        }
        if let Some(r) = rotation
            && let Some(shape) = cx.sheet_mut(sheet)?.shapes.iter_mut().find(|x| x.id == o.id)
        {
            shape.rotation = r.rem_euclid(360.0) as f32;
        }
        Ok(Json::Null)
    })
}

/// Sets an object's anchor mode (Excel's "Move and size with cells" / "Move but don't size with
/// cells" / "Don't move or size with cells"), so it follows — or ignores — its rows and columns
/// when the sheet is sorted or edited structurally.
pub(super) fn set_anchor_mode(s: &mut Session, p: &Json) -> Result<Json> {
    let (sheet, o) = object_param(s, p, "object.setAnchorMode")?;
    let mode = anchor_mode_param(p).ok_or_else(|| bad("object.setAnchorMode", "mode must be moveAndSize, moveOnly or absolute"))?;
    edit(s, |cx| {
        let Some(a) = cx.sheet_mut(sheet)?.object_anchor_mut(o) else { return Err(bad("object.setAnchorMode", "no such object")) };
        if a.mode != mode {
            a.mode = mode;
            a.hidden_end = None;
        }
        Ok(json!({"mode": anchor_mode_name(mode)}))
    })
}

/// The widest outline Excel's Format Shape width box takes, in points.
const SHAPE_OUTLINE_MAX_PT: f64 = 1584.0;
/// EMU per point (ECMA-376 Part 1 §20.1.2.1, `ST_LineWidth` is in EMU).
const EMU_PER_PT: f64 = 12_700.0;

/// The id of a shape on the active sheet, checked the way `shape_set_text` checks it: the shape
/// exists and the sheet is not protected. Returns the sheet index and the shape's kind.
fn shape_for_format(s: &Session, p: &Json, cmd: &str) -> Result<(usize, u32, ShapeKind)> {
    let id = p.get("id").and_then(Json::as_u64).and_then(|id| u32::try_from(id).ok()).ok_or_else(|| bad(cmd, "`id` must be a shape id"))?;
    let d = s.doc()?;
    let sheet = d.wb.active_sheet();
    let sh = d.wb.active().ok_or_else(|| bad(cmd, "no such shape"))?;
    let kind = sh.shapes.iter().find(|shape| shape.id == id).map(|shape| shape.kind).ok_or_else(|| bad(cmd, "no such shape"))?;
    // Sheet protection locks drawing objects (there is no "edit objects" allowance yet).
    if sh.is_protected() {
        return Err(EngineError::Other(PROTECTED.into()));
    }
    Ok((sheet, id, kind))
}

/// `true` for the `"none"` colour that turns a fill or outline off. Checked before
/// `color_param`, which reads "none" as the automatic colour.
fn is_none_color(v: Option<&Json>) -> bool {
    v.and_then(Json::as_str).is_some_and(|c| c.trim().eq_ignore_ascii_case("none"))
}

/// Shape Format > Shape Fill: a colour fills the shape, `"none"` takes the fill away (and keeps
/// the colour for when it comes back).
pub(super) fn shape_set_fill(s: &mut Session, p: &Json) -> Result<Json> {
    const CMD: &str = "shape.setFill";
    let off = is_none_color(p.get("color"));
    let color = if off {
        None
    } else {
        match crate::cmd::format::color_param(p.get("color")) {
            Some(c) if c != Color::Auto => Some(c),
            _ => return Err(bad(CMD, "missing or invalid `color` (a hex colour, {theme, tint} or \"none\")")),
        }
    };
    let (sheet, id, kind) = shape_for_format(s, p, CMD)?;
    if matches!(kind, ShapeKind::Line | ShapeKind::Arrow) {
        return Err(bad(CMD, "a line has no fill"));
    }
    edit(s, |cx| {
        let shape = cx.sheet_mut(sheet)?.shapes.iter_mut().find(|shape| shape.id == id).ok_or_else(|| bad(CMD, "no such shape"))?;
        match color {
            Some(c) => {
                shape.fill = c;
                shape.format.no_fill = false;
            }
            None => shape.format.no_fill = true,
        }
        Ok(Json::Null)
    })
}

/// Shape Format > Shape Outline: a colour, `"none"` (No Outline) and/or a weight in points
/// (Weight menu). A weight or colour turns the outline back on.
pub(super) fn shape_set_outline(s: &mut Session, p: &Json) -> Result<Json> {
    const CMD: &str = "shape.setOutline";
    let off = is_none_color(p.get("color"));
    let color = match p.get("color") {
        None => None,
        Some(_) if off => None,
        Some(v) => match crate::cmd::format::color_param(Some(v)) {
            Some(c) if c != Color::Auto => Some(c),
            _ => return Err(bad(CMD, "invalid `color` (a hex colour, {theme, tint} or \"none\")")),
        },
    };
    let width = match p.get("weight") {
        None => None,
        Some(w) => match w.as_f64() {
            Some(pt) if pt.is_finite() && pt > 0.0 && pt <= SHAPE_OUTLINE_MAX_PT => Some((pt * EMU_PER_PT).round() as i32),
            _ => return Err(bad(CMD, "`weight` must be a number of points above 0 and at most 1584")),
        },
    };
    if !off && color.is_none() && width.is_none() {
        return Err(bad(CMD, "give `color` or `weight`"));
    }
    let (sheet, id, _) = shape_for_format(s, p, CMD)?;
    edit(s, |cx| {
        let shape = cx.sheet_mut(sheet)?.shapes.iter_mut().find(|shape| shape.id == id).ok_or_else(|| bad(CMD, "no such shape"))?;
        if let Some(c) = color {
            shape.line = c;
        }
        if let Some(w) = width {
            shape.format.line_width_emu = Some(w);
        }
        shape.format.no_line = off;
        Ok(Json::Null)
    })
}
