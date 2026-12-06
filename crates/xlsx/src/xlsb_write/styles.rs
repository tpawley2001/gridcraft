//! The styles part of the .xlsb writer ([MS-XLSB] 2.1.7.50): number formats, fonts, fills, borders,
//! the cell style XFs (Normal and the named cell styles), one cell XF per model style in `StyleId`
//! order (so a cell's `iStyleRef` is its style id) and the BrtStyle records naming the cell styles.
//! Rich text runs add their fonts before the part is written.

use std::collections::HashMap;

use gridcraft_model::{
    BorderLine, BorderStyle, Borders, CellStyleId, Color, Fill, Font, HAlign, PatternType, Style, Underline, VAlign, VertAlign, Workbook,
};

use super::{Buf, Part};
use crate::IoError;

const BEGIN_STYLE_SHEET: u16 = 278;
const END_STYLE_SHEET: u16 = 279;
const BEGIN_FILLS: u16 = 603;
const END_FILLS: u16 = 604;
const BEGIN_FONTS: u16 = 611;
const END_FONTS: u16 = 612;
const BEGIN_BORDERS: u16 = 613;
const END_BORDERS: u16 = 614;
const BEGIN_FMTS: u16 = 615;
const END_FMTS: u16 = 616;
const BEGIN_CELL_XFS: u16 = 617;
const END_CELL_XFS: u16 = 618;
const BEGIN_STYLES: u16 = 619;
const END_STYLES: u16 = 620;
const BEGIN_CELL_STYLE_XFS: u16 = 626;
const END_CELL_STYLE_XFS: u16 = 627;
const BEGIN_DXFS: u16 = 505;
const END_DXFS: u16 = 506;
const FMT: u16 = 44;
const FONT: u16 = 43;
const FILL: u16 = 45;
const BORDER: u16 = 46;
const XF: u16 = 47;
const STYLE: u16 = 48;

/// An XF: its parts as indices into the lists, and the style for alignment and protection.
struct Xf {
    parent: u16,
    fmt: u16,
    font: u16,
    fill: u16,
    border: u16,
    style: Style,
}

pub(super) struct Styles {
    fonts: Vec<Font>,
    font_map: HashMap<Font, u16>,
    fills: Vec<Fill>,
    fill_map: HashMap<Fill, u16>,
    borders: Vec<Borders>,
    border_map: HashMap<Borders, u16>,
    formats: Vec<(u16, String)>,
    format_map: HashMap<String, u16>,
    xfs: Vec<Xf>,
    style_xfs: Vec<Xf>,
    /// The cell styles after Normal: name and identity, style XF `i + 1`.
    named: Vec<(String, CellStyleId)>,
    default_font: String,
    /// Some style uses a number format this writer can't keep (a checkbox).
    pub(super) checkbox: bool,
}

fn intern<T: Clone + Eq + std::hash::Hash>(list: &mut Vec<T>, map: &mut HashMap<T, u16>, item: &T) -> u16 {
    if let Some(&i) = map.get(item) {
        return i;
    }
    let Ok(i) = u16::try_from(list.len()) else { return 0 };
    list.push(item.clone());
    map.insert(item.clone(), i);
    i
}

impl Styles {
    pub(super) fn new(wb: &Workbook) -> Styles {
        let fills = vec![Fill::default(), Fill { pattern: PatternType::Gray125, fg: Color::Auto, bg: Color::Auto }];
        let mut s = Styles {
            fonts: vec![],
            font_map: HashMap::new(),
            fill_map: fills.iter().enumerate().map(|(i, f)| (*f, i as u16)).collect(),
            fills,
            borders: vec![Borders::default()],
            border_map: HashMap::from([(Borders::default(), 0)]),
            formats: vec![],
            format_map: HashMap::new(),
            xfs: vec![],
            style_xfs: vec![],
            named: vec![],
            default_font: crate::styles::default_font_name(wb).to_string(),
            checkbox: false,
        };
        // The default style's font is font 0.
        s.font(&wb.styles.get(gridcraft_model::StyleId::DEFAULT).font);
        let normal = Style::default();
        let base = s.xf(u16::MAX, &normal);
        s.style_xfs.push(base);
        for (name, st) in wb.cell_styles.iter().filter(|(name, _)| !name.is_empty() && name != "Normal") {
            let xf = s.xf(u16::MAX, st);
            s.style_xfs.push(xf);
            let id =
                wb.cell_style_ids.iter().find(|(n, _)| n == name).map(|(_, id)| id.clone()).unwrap_or_else(|| crate::styles::builtin_style_id(name));
            s.named.push((name.clone(), id));
        }
        for (_, st) in wb.styles.iter() {
            let parent = st
                .cell_style
                .as_deref()
                .and_then(|name| {
                    s.named.iter().position(|(n, _)| n == name).or_else(|| s.named.iter().position(|(n, _)| n.eq_ignore_ascii_case(name)))
                })
                .and_then(|p| u16::try_from(p + 1).ok())
                .unwrap_or(0);
            let xf = s.xf(parent, st);
            s.xfs.push(xf);
        }
        s
    }

    fn xf(&mut self, parent: u16, st: &Style) -> Xf {
        let font = self.font(&st.font);
        let fill = intern(&mut self.fills, &mut self.fill_map, &st.fill);
        let border = intern(&mut self.borders, &mut self.border_map, &st.borders);
        let fmt = self.format(st.num_fmt.as_str());
        Xf { parent, fmt, font, fill, border, style: st.clone() }
    }

    /// The index of `f` in the font list, added when new.
    pub(super) fn font(&mut self, f: &Font) -> u16 {
        intern(&mut self.fonts, &mut self.font_map, f)
    }

    fn format(&mut self, code: &str) -> u16 {
        if code == "checkbox" {
            self.checkbox = true;
            return 0;
        }
        if code.eq_ignore_ascii_case("General") {
            return 0;
        }
        if let Some(id) = crate::tables::builtin_id(code).and_then(|id| u16::try_from(id).ok()) {
            return id;
        }
        if let Some(&id) = self.format_map.get(code) {
            return id;
        }
        let Some(id) = u16::try_from(164 + self.formats.len()).ok().filter(|id| *id < u16::MAX) else { return 0 };
        self.formats.push((id, code.to_string()));
        self.format_map.insert(code.to_string(), id);
        id
    }

    /// The styles part.
    pub(super) fn write(&self) -> Result<Vec<u8>, IoError> {
        let mut p = Part::default();
        p.empty(BEGIN_STYLE_SHEET)?;
        p.list(BEGIN_FMTS, self.formats.len())?;
        for (id, code) in &self.formats {
            let mut b = Buf::default();
            b.u16(*id);
            b.wide(code, 32_767);
            p.rec(FMT, &b)?;
        }
        p.empty(END_FMTS)?;
        p.list(BEGIN_FONTS, self.fonts.len())?;
        for f in &self.fonts {
            p.rec(FONT, &font(f, &self.default_font))?;
        }
        p.empty(END_FONTS)?;
        p.list(BEGIN_FILLS, self.fills.len())?;
        for f in &self.fills {
            p.rec(FILL, &fill(f))?;
        }
        p.empty(END_FILLS)?;
        p.list(BEGIN_BORDERS, self.borders.len())?;
        for b in &self.borders {
            p.rec(BORDER, &border(b))?;
        }
        p.empty(END_BORDERS)?;
        p.list(BEGIN_CELL_STYLE_XFS, self.style_xfs.len())?;
        for xf in &self.style_xfs {
            p.rec(XF, &xf_record(xf))?;
        }
        p.empty(END_CELL_STYLE_XFS)?;
        p.list(BEGIN_CELL_XFS, self.xfs.len())?;
        for xf in &self.xfs {
            p.rec(XF, &xf_record(xf))?;
        }
        p.empty(END_CELL_XFS)?;
        p.list(BEGIN_STYLES, self.named.len() + 1)?;
        let normal = CellStyleId { builtin_id: Some(0), i_level: None, hidden: false, custom_builtin: false };
        p.rec(STYLE, &style_record(0, "Normal", &normal))?;
        for (i, (name, id)) in self.named.iter().enumerate() {
            p.rec(STYLE, &style_record(i + 1, name, id))?;
        }
        p.empty(END_STYLES)?;
        p.list(BEGIN_DXFS, 0)?;
        p.empty(END_DXFS)?;
        p.empty(END_STYLE_SHEET)?;
        Ok(p.into_bytes())
    }
}

/// BrtColor ([MS-XLSB] 2.4.337): `xColorType` (automatic, RGB or theme with its tint), index,
/// tint and the RGBA bytes.
pub(super) fn color(b: &mut Buf, c: &Color) {
    match *c {
        Color::Rgb(v) => {
            b.bytes(&[0x05, 0xFF, 0, 0]);
            b.bytes(&[(v >> 16) as u8, (v >> 8) as u8, v as u8, 0xFF]);
        }
        Color::Theme(i, tint) if i <= 11 => {
            let tint = (f64::from(tint) * 32767.0 / 1000.0).round().clamp(-32767.0, 32767.0) as i16;
            b.bytes(&[0x07, i]);
            b.bytes(&tint.to_le_bytes());
            b.bytes(&[0, 0, 0, 0xFF]);
        }
        _ => b.bytes(&[0x01, 0, 0, 0, 0, 0, 0, 0xFF]),
    }
}

/// BrtFont ([MS-XLSB] 2.4.690).
fn font(f: &Font, default_font: &str) -> Buf {
    let mut b = Buf::default();
    b.u16((f.size.clamp(1.0, 409.0) * 20.0).round() as u16);
    let mut flags = 0u16;
    if f.italic {
        flags |= 1 << 1;
    }
    if f.strike {
        flags |= 1 << 3;
    }
    if f.outline {
        flags |= 1 << 4;
    }
    if f.shadow == Some(true) {
        flags |= 1 << 5;
    }
    if f.condense == Some(true) {
        flags |= 1 << 6;
    }
    if f.extend == Some(true) {
        flags |= 1 << 7;
    }
    b.u16(flags);
    b.u16(if f.bold { 700 } else { 400 });
    b.u16(match f.vert {
        VertAlign::Superscript => 1,
        VertAlign::Subscript => 2,
        VertAlign::Baseline => 0,
    });
    b.u8(match f.underline {
        Underline::Single => 1,
        Underline::Double => 2,
        Underline::SingleAccounting => 0x21,
        Underline::DoubleAccounting => 0x22,
        Underline::None => 0,
    });
    b.u8(f.family.unwrap_or(2));
    b.u8(f.charset.unwrap_or(1));
    b.u8(0);
    color(&mut b, &f.color);
    b.u8(if f.major {
        1
    } else if f.minor {
        2
    } else {
        0
    });
    b.wide(crate::styles::font_name_val(&f.name, default_font), 31);
    b
}

/// BrtFill ([MS-XLSB] 2.4.681): a pattern fill, with an empty gradient.
fn fill(f: &Fill) -> Buf {
    let mut b = Buf::default();
    b.u32(match f.pattern {
        PatternType::None => 0,
        PatternType::Solid => 1,
        PatternType::Gray50 => 2,
        PatternType::Gray75 => 3,
        PatternType::Gray25 => 4,
        PatternType::DarkHorizontal => 5,
        PatternType::DarkVertical => 6,
        PatternType::DarkDown => 7,
        PatternType::DarkUp => 8,
        PatternType::DarkGrid => 9,
        PatternType::DarkTrellis => 10,
        PatternType::LightHorizontal => 11,
        PatternType::LightVertical => 12,
        PatternType::LightDown => 13,
        PatternType::LightUp => 14,
        PatternType::LightGrid => 15,
        PatternType::LightTrellis => 16,
        PatternType::Gray125 => 17,
        PatternType::Gray0625 => 18,
    });
    color(&mut b, &f.fg);
    color(&mut b, &f.bg);
    // iGradientType, xnumDegree, the four xnumFillTo values and cNumStop.
    b.u32(0);
    for _ in 0..5 {
        b.f64(0.0);
    }
    b.u32(0);
    b
}

/// Blxf ([MS-XLSB] 2.5.5).
fn line(b: &mut Buf, l: &BorderLine) {
    b.u8(match l.style {
        BorderStyle::None => 0,
        BorderStyle::Thin => 1,
        BorderStyle::Medium => 2,
        BorderStyle::Dashed => 3,
        BorderStyle::Dotted => 4,
        BorderStyle::Thick => 5,
        BorderStyle::Double => 6,
        BorderStyle::Hair => 7,
        BorderStyle::MediumDashed => 8,
        BorderStyle::DashDot => 9,
        BorderStyle::MediumDashDot => 10,
        BorderStyle::DashDotDot => 11,
        BorderStyle::MediumDashDotDot => 12,
        BorderStyle::SlantDashDot => 13,
    });
    b.u8(0);
    color(b, &l.color);
}

/// BrtBorder ([MS-XLSB] 2.4.314): diagonal flags, then top, bottom, left, right and diagonal.
fn border(x: &Borders) -> Buf {
    let mut b = Buf::default();
    let down = x.diag_down.style != BorderStyle::None;
    let up = x.diag_up.style != BorderStyle::None;
    b.u8(u8::from(down) | u8::from(up) << 1);
    for l in [&x.top, &x.bottom, &x.left, &x.right] {
        line(&mut b, l);
    }
    line(&mut b, if down { &x.diag_down } else { &x.diag_up });
    b
}

/// BrtXF ([MS-XLSB] 2.4.862).
fn xf_record(xf: &Xf) -> Buf {
    let mut b = Buf::default();
    let st = &xf.style;
    let a = &st.align;
    b.u16(xf.parent);
    b.u16(xf.fmt);
    b.u16(xf.font);
    b.u16(xf.fill);
    b.u16(xf.border);
    b.u8(match a.rotation {
        255 => 255,
        r @ 0..=90 => r as u8,
        r @ -90..=-1 => (90 - r) as u8,
        _ => 0,
    });
    b.u8(a.indent.min(250));
    let mut flags: u16 = match a.h {
        HAlign::General => 0,
        HAlign::Left => 1,
        HAlign::Center => 2,
        HAlign::Right => 3,
        HAlign::Fill => 4,
        HAlign::Justify => 5,
        HAlign::CenterAcross => 6,
        HAlign::Distributed => 7,
    };
    flags |= match a.v {
        VAlign::Top => 0,
        VAlign::Center => 1,
        VAlign::Bottom => 2,
        VAlign::Justify => 3,
        VAlign::Distributed => 4,
    } << 3;
    if a.wrap {
        flags |= 1 << 6;
    }
    if a.justify_last_line == Some(true) {
        flags |= 1 << 7;
    }
    if a.shrink {
        flags |= 1 << 8;
    }
    if st.protection.locked {
        flags |= 1 << 12;
    }
    if st.protection.hidden {
        flags |= 1 << 13;
    }
    if st.quote_prefix {
        flags |= 1 << 15;
    }
    b.u16(flags);
    // xfGrbitAtr: the parts this cell XF sets rather than taking from its cell style.
    let mut applied = 0u16;
    if xf.fmt != 0 {
        applied |= 1;
    }
    if xf.font != 0 {
        applied |= 1 << 1;
    }
    if *a != gridcraft_model::Alignment::default() {
        applied |= 1 << 2;
    }
    if xf.border != 0 {
        applied |= 1 << 3;
    }
    if xf.fill != 0 {
        applied |= 1 << 4;
    }
    if st.protection != gridcraft_model::style::Protection::default() {
        applied |= 1 << 5;
    }
    b.u16(applied);
    b
}

/// BrtStyle ([MS-XLSB] 2.4.788): the style XF, the built-in flags, the built-in id and level, and
/// the name.
fn style_record(ixf: usize, name: &str, id: &CellStyleId) -> Buf {
    let mut b = Buf::default();
    b.u32(ixf as u32);
    let mut flags = 0u16;
    if id.builtin_id.is_some() {
        flags |= 1;
    }
    if id.hidden {
        flags |= 2;
    }
    if id.custom_builtin {
        flags |= 4;
    }
    b.u16(flags);
    b.u8(id.builtin_id.and_then(|i| u8::try_from(i).ok()).unwrap_or(0));
    b.u8(id.i_level.and_then(|i| u8::try_from(i).ok()).unwrap_or(0xFF));
    b.wide(name, 255);
    b
}
