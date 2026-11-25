//! Up/down bars of a line chart (`c:upDownBars`, ECMA-376 Part 1 §21.2.2.218): gap width
//! (§21.2.2.75), up bars (§21.2.2.219) and down bars (§21.2.2.48), each with optional shape
//! properties (solid fill, outline, inner shadow).

use std::fmt::Write as _;

use gridcraft_model::{BarOutline, ChartUpDownBars, Color, InnerShadow, Workbook};

use super::{EMU_PER_PT, SCHEME_NAMES};
use crate::drawing::{dml_color, srgb};
use crate::xml::El;

/// Excel's gap width when `c:gapWidth` is absent.
const DEFAULT_GAP: u16 = 150;
/// The largest gap width the schema allows (ST_GapAmount).
const MAX_GAP: f64 = 500.0;
/// The largest length kept, in EMU (20,116,800 EMU = 1584 pt).
const MAX_EMU: f64 = 20_116_800.0;
/// `a:innerShdw dir` units per degree.
const DIR_PER_DEG: f64 = 60_000.0;

/// A few `a:prstClr` values (ST_PresetColorVal) by their sRGB value.
const PRESETS: [(&str, u32); 14] = [
    ("black", 0x000000),
    ("white", 0xFFFFFF),
    ("red", 0xFF0000),
    ("green", 0x008000),
    ("blue", 0x0000FF),
    ("yellow", 0xFFFF00),
    ("cyan", 0x00FFFF),
    ("magenta", 0xFF00FF),
    ("orange", 0xFFA500),
    ("gray", 0x808080),
    ("grey", 0x808080),
    ("silver", 0xC0C0C0),
    ("dkGray", 0xA9A9A9),
    ("ltGray", 0xD3D3D3),
];

/// The colour element names of a DrawingML colour choice.
const COLOR_TAGS: [&str; 6] = ["srgbClr", "schemeClr", "prstClr", "sysClr", "scrgbClr", "hslClr"];

/// The colour of a colour choice inside `e`, as the other chart colours are read, plus `a:prstClr`.
fn color_of(e: &El) -> Option<Color> {
    dml_color(e).or_else(|| {
        let v = e.child("prstClr")?.attr("val")?.trim();
        PRESETS.iter().find(|(n, _)| *n == v).map(|(_, c)| Color::Rgb(*c))
    })
}

/// The `a:alpha` of the colour choice inside `e`, in percent.
fn alpha_of(e: &El) -> Option<u8> {
    let clr = e.children.iter().find(|c| COLOR_TAGS.contains(&c.name.as_str()))?;
    let v = clr.child("alpha")?.attr_f64("val").filter(|v| v.is_finite())?;
    Some((v / 1000.0).round().clamp(0.0, 100.0) as u8)
}

/// A length attribute in EMU as points, held to 0..=1584 pt.
fn pts(e: &El, attr: &str) -> Option<f32> {
    e.attr_f64(attr).filter(|v| v.is_finite()).map(|v| (v.clamp(0.0, MAX_EMU) / EMU_PER_PT) as f32)
}

type Side = (Option<Color>, Option<u8>, BarOutline, Option<InnerShadow>);

/// One side's fill, fill opacity, outline and inner shadow (`c:upBars` / `c:downBars`).
fn read_side(b: Option<&El>) -> Side {
    let Some(sp) = b.and_then(|b| b.child("spPr")) else { return (None, None, BarOutline::Auto, None) };
    let fill = sp.child("solidFill");
    let color = fill.and_then(color_of);
    let opacity = fill.filter(|_| color.is_some()).and_then(alpha_of);
    let outline = match sp.child("ln") {
        None => BarOutline::Auto,
        Some(ln) if ln.child("noFill").is_some() => BarOutline::None,
        Some(ln) => BarOutline::Solid {
            color: ln.child("solidFill").and_then(color_of),
            width: ln.attr_f64("w").filter(|w| w.is_finite() && *w >= 0.0).map(|w| (w.min(MAX_EMU) / EMU_PER_PT) as f32),
        },
    };
    let shadow = sp.path(&["effectLst", "innerShdw"]).map(|s| InnerShadow {
        blur: pts(s, "blurRad").unwrap_or(0.0),
        distance: pts(s, "dist").unwrap_or(0.0),
        direction: s.attr_f64("dir").filter(|d| d.is_finite()).map_or(0.0, |d| (d / DIR_PER_DEG).rem_euclid(360.0) as f32),
        color: color_of(s).unwrap_or(Color::Rgb(0)),
        opacity: alpha_of(s).unwrap_or(100),
    });
    (color, opacity, outline, shadow)
}

/// A chart group's `c:upDownBars`.
pub(super) fn read_up_down_bars(u: &El) -> ChartUpDownBars {
    let gap_width = u
        .child_val("gapWidth")
        .and_then(|v| v.trim().trim_end_matches('%').trim().parse::<f64>().ok())
        .filter(|v| v.is_finite())
        .map_or(DEFAULT_GAP, |v| v.round().clamp(0.0, MAX_GAP) as u16);
    let (up, up_opacity, up_outline, up_shadow) = read_side(u.child("upBars"));
    let (down, down_opacity, down_outline, down_shadow) = read_side(u.child("downBars"));
    ChartUpDownBars { gap_width, up, down, up_opacity, down_opacity, up_outline, down_outline, up_shadow, down_shadow }
}

/// A colour choice: a plain theme colour keeps its scheme name; an opacity under 100% adds `a:alpha`.
fn color_xml(c: &Color, opacity: Option<u8>, wb: &Workbook) -> Option<String> {
    let plain = match c {
        Color::Theme(i, 0) => SCHEME_NAMES.get(usize::from(*i)).map(|n| format!("<a:schemeClr val=\"{n}\"/>")),
        _ => srgb(c, &wb.theme),
    }?;
    let Some(a) = opacity.filter(|a| *a < 100) else { return Some(plain) };
    let tag = if plain.starts_with("<a:schemeClr") { "schemeClr" } else { "srgbClr" };
    let head = plain.strip_suffix("/>")?;
    Some(format!("{head}><a:alpha val=\"{}\"/></a:{tag}>", u32::from(a) * 1000))
}

/// An EMU length attribute value from points.
fn emu(p: f32) -> i64 {
    (f64::from(p) * EMU_PER_PT).round().clamp(0.0, MAX_EMU) as i64
}

/// `c:upBars` / `c:downBars`: empty when every part is the default.
fn side_xml(tag: &str, (color, opacity, outline, shadow): Side, wb: &Workbook) -> String {
    let mut sp = String::new();
    if let Some(c) = color.as_ref().and_then(|c| color_xml(c, opacity, wb)) {
        let _ = write!(sp, "<a:solidFill>{c}</a:solidFill>");
    }
    match outline {
        BarOutline::Auto => {}
        BarOutline::None => sp.push_str("<a:ln><a:noFill/></a:ln>"),
        BarOutline::Solid { color, width } => {
            sp.push_str("<a:ln");
            if let Some(w) = width.filter(|w| w.is_finite()) {
                let _ = write!(sp, " w=\"{}\"", emu(w));
            }
            match color.as_ref().and_then(|c| color_xml(c, None, wb)) {
                Some(c) => {
                    let _ = write!(sp, "><a:solidFill>{c}</a:solidFill></a:ln>");
                }
                None => sp.push_str("/>"),
            }
        }
    }
    if let Some(s) = shadow {
        let dir = if s.direction.is_finite() { (f64::from(s.direction).rem_euclid(360.0) * DIR_PER_DEG).round() as i64 % 21_600_000 } else { 0 };
        let blur = if s.blur.is_finite() { emu(s.blur) } else { 0 };
        let dist = if s.distance.is_finite() { emu(s.distance) } else { 0 };
        let c = color_xml(&s.color, Some(s.opacity), wb).unwrap_or_else(|| "<a:srgbClr val=\"000000\"/>".into());
        let _ = write!(sp, "<a:effectLst><a:innerShdw blurRad=\"{blur}\" dist=\"{dist}\" dir=\"{dir}\">{c}</a:innerShdw></a:effectLst>");
    }
    if sp.is_empty() { format!("<c:{tag}/>") } else { format!("<c:{tag}><c:spPr>{sp}</c:spPr></c:{tag}>") }
}

/// `c:upDownBars` with its gap width and both bar elements, in schema order.
pub(super) fn up_down_bars_xml(u: &ChartUpDownBars, wb: &Workbook) -> String {
    format!(
        "<c:upDownBars><c:gapWidth val=\"{}\"/>{}{}</c:upDownBars>",
        u.gap_width.min(MAX_GAP as u16),
        side_xml("upBars", (u.up, u.up_opacity, u.up_outline, u.up_shadow), wb),
        side_xml("downBars", (u.down, u.down_opacity, u.down_outline, u.down_shadow), wb)
    )
}
