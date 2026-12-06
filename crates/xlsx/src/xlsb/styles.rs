//! [MS-XLSB] styles part (2.1.7.50): number formats, fonts, fills, borders and the cell XFs that
//! combine them with alignment and protection, plus the named cell styles (BrtStyle) and the cell
//! style XFs (BrtBeginCellStyleXFs) they point at. Cell style XFs are a separate list and never
//! contribute to cell style indices. A cell XF's ixfeParent is imported as the named style it is
//! based on (`Style::cell_style`); its attributes need no inheritance because BrtXF holds the full
//! look. Dxfs are not imported. Gradient
//! fills open as a solid fill in their first stop's colour, as in the XLSX reader.

use std::collections::HashMap;

use gridcraft_core::color::INDEXED;
use gridcraft_model::style::Protection;
use gridcraft_model::{
    Alignment, BorderLine, BorderStyle, Borders, CellStyleId, Color, Fill, Font, HAlign, NumFmt, PatternType, RunColor, RunFont, Style, StyleId,
    Underline, VAlign, VertAlign, Workbook,
};

use super::{Budget, Bytes, MAX_STYLE_RECORDS, MAX_TEXT, Records, invalid};
use crate::tables::indexed_color;
use crate::{IoError, ReadReport};

const DEFAULT_FONT_FAMILY: u8 = 2;
const MAX_FONT_FAMILY: u8 = 14;

/// A BrtXF from the cell XF list, with its alignment and protection decoded.
struct Xf {
    /// ixfeParent: the cell style XF this cell XF is based on.
    parent: u16,
    fmt: u16,
    font: u16,
    fill: u16,
    border: u16,
    align: Alignment,
    protection: Protection,
}

#[derive(Default)]
pub(super) struct Parsed {
    pub(super) formats: HashMap<u16, String>,
    fonts: Vec<Font>,
    /// The same BrtFont list as rich-text run fonts: what each font record states, colour as
    /// written. StrRun `ifnt` indexes it.
    pub(super) run_fonts: Vec<RunFont>,
    fills: Vec<Fill>,
    borders: Vec<Borders>,
    xfs: Vec<Xf>,
    style_xfs: Vec<Xf>,
    /// BrtStyle records in file order: index into `style_xfs`, name and identity.
    styles: Vec<(u32, String, CellStyleId)>,
}

fn count(n: &mut usize, what: &str) -> Result<(), IoError> {
    *n += 1;
    if *n > MAX_STYLE_RECORDS {
        return Err(invalid(format!("too many {what} records")));
    }
    Ok(())
}

/// Parses the whole styles part; any damage fails it so the caller can fall back to defaults.
pub(super) fn parse(bytes: &[u8], budget: &mut Budget) -> Result<Parsed, IoError> {
    let mut records = Records::new(bytes);
    let mut ignored_report = ReadReport::default();
    records.first(278, &mut ignored_report)?; // BrtBeginStyleSheet
    let mut out = Parsed::default();
    let mut block = None;
    let (mut fmts, mut fonts, mut fills, mut borders, mut xfs, mut styles) = (0, 0, 0, 0, 0, 0);
    while let Some((id, payload)) = records.next(&mut ignored_report)? {
        let mut b = Bytes::new(payload);
        match id {
            279 => {
                if block.is_some() {
                    return Err(invalid("incomplete styles block"));
                }
                records.end(payload, &mut ignored_report)?;
                return Ok(out);
            }
            // Begin records of the fills, fonts, borders, formats, cell XF, cell style XF and style lists.
            603 | 611 | 613 | 615 | 617 | 619 | 626 => {
                if block.is_some() {
                    return Err(invalid("nested styles block"));
                }
                block = Some(id);
            }
            604 | 612 | 614 | 616 | 618 | 620 | 627 => {
                if block.take() != Some(id - 1) {
                    return Err(invalid("mismatched styles block end"));
                }
            }
            44 => {
                count(&mut fmts, "number format")?;
                if block == Some(615) {
                    let id = b.u16()?;
                    let code = b.text(MAX_TEXT.saturating_sub(budget.text) as u32)?;
                    b.finish()?;
                    budget.text(code.len())?;
                    out.formats.insert(id, code);
                }
            }
            43 => {
                count(&mut fonts, "font")?;
                if block == Some(611) {
                    let (font, run) = font(&mut b, budget)?;
                    out.fonts.push(font);
                    out.run_fonts.push(run);
                }
            }
            45 => {
                count(&mut fills, "fill")?;
                if block == Some(603) {
                    out.fills.push(fill(&mut b)?);
                }
            }
            46 => {
                count(&mut borders, "border")?;
                if block == Some(613) {
                    out.borders.push(border(&mut b)?);
                }
            }
            47 => {
                count(&mut xfs, "XF")?;
                match block {
                    Some(617) => out.xfs.push(xf(&mut b)?),
                    Some(626) => out.style_xfs.push(xf(&mut b)?),
                    _ => {}
                }
            }
            // BrtStyle: ixf, grbitObj1 (fBuiltIn, fHidden, fCustom), iStyBuiltIn, iLevel, stName.
            48 => {
                count(&mut styles, "style")?;
                if block == Some(619) {
                    let ixf = b.u32()?;
                    let flags = b.u16()?; // grbitObj1
                    let builtin = b.u8()?; // iStyBuiltIn
                    let level = b.u8()?; // iLevel
                    let builtin_id = (flags & 1 != 0).then_some(u32::from(builtin));
                    let identity = CellStyleId {
                        builtin_id,
                        i_level: (matches!(builtin_id, Some(1 | 2)) && level < 7).then_some(u32::from(level)),
                        hidden: flags & 2 != 0,
                        custom_builtin: flags & 4 != 0,
                    };
                    let name = b.text(MAX_TEXT.saturating_sub(budget.text) as u32)?;
                    b.finish()?;
                    budget.text(name.len())?;
                    out.styles.push((ixf, name, identity));
                }
            }
            _ => {}
        }
    }
    Err(invalid("missing styles end record"))
}

/// One interned style per cell XF, in XF order, and the named cell styles (every BrtStyle except
/// Normal, in file order) into `wb.cell_styles`. Font, fill and border indices past their lists
/// keep the default part; a BrtStyle whose ixf is past the cell style XFs is skipped.
pub(super) fn build(parsed: Parsed, wb: &mut Workbook, report: &mut ReadReport) -> Vec<StyleId> {
    let cell_xfs = parsed
        .xfs
        .iter()
        .map(|xf| {
            let mut style = style(&parsed, xf);
            style.cell_style = style_link(&parsed, xf.parent);
            if style == Style::default() { StyleId::DEFAULT } else { wb.styles.intern(style) }
        })
        .collect();
    let mut skipped = false;
    for (ixf, name, identity) in &parsed.styles {
        match usize::try_from(*ixf).ok().and_then(|i| parsed.style_xfs.get(i)) {
            Some(_) if name == "Normal" => {}
            Some(xf) => {
                wb.cell_styles.push((name.clone(), style(&parsed, xf)));
                // Explicit user identities prevent XLSX save from guessing a built-in by name.
                wb.cell_style_ids.push((name.clone(), identity.clone()));
            }
            None => skipped = true,
        }
    }
    if skipped {
        report.warn("XLSB cell styles that point past the cell style formats were skipped.");
    }
    cell_xfs
}

/// The named cell style a cell XF's ixfeParent points at: the first BrtStyle naming that cell
/// style XF. Normal, an unnamed style XF and an index past the cell style XFs give `None`.
fn style_link(parsed: &Parsed, parent: u16) -> Option<String> {
    if usize::from(parent) >= parsed.style_xfs.len() {
        return None;
    }
    let (_, name, _) = parsed.styles.iter().find(|(ixf, _, _)| *ixf == u32::from(parent))?;
    (!name.is_empty() && name != "Normal").then(|| name.clone())
}

/// The style an XF describes, built from the parsed fonts, fills, borders and number formats.
fn style(parsed: &Parsed, xf: &Xf) -> Style {
    let code = if xf.fmt < 164 { crate::tables::builtin_format(u32::from(xf.fmt)) } else { parsed.formats.get(&xf.fmt).map(String::as_str) }
        .unwrap_or("General");
    Style {
        font: parsed.fonts.get(usize::from(xf.font)).cloned().unwrap_or_default(),
        fill: parsed.fills.get(usize::from(xf.fill)).copied().unwrap_or_default(),
        borders: parsed.borders.get(usize::from(xf.border)).copied().unwrap_or_default(),
        align: xf.align,
        num_fmt: if code.eq_ignore_ascii_case("General") { NumFmt::default() } else { NumFmt::new(code) },
        protection: xf.protection,
        ..Style::default()
    }
}

/// BrtXF (2.4.862).
fn xf(b: &mut Bytes<'_>) -> Result<Xf, IoError> {
    let parent = b.u16()?; // ixfeParent
    let fmt = b.u16()?;
    let font = b.u16()?;
    let fill = b.u16()?;
    let border = b.u16()?;
    let trot = b.u8()?;
    let indent = b.u8()?;
    let flags = b.u16()?;
    b.u16()?; // xfGrbitAtr
    let h = match flags & 7 {
        1 => HAlign::Left,
        2 => HAlign::Center,
        3 => HAlign::Right,
        4 => HAlign::Fill,
        5 => HAlign::Justify,
        6 => HAlign::CenterAcross,
        7 => HAlign::Distributed,
        _ => HAlign::General,
    };
    let v = match (flags >> 3) & 7 {
        0 => VAlign::Top,
        1 => VAlign::Center,
        3 => VAlign::Justify,
        4 => VAlign::Distributed,
        _ => VAlign::Bottom,
    };
    let rotation = match trot {
        0..=90 => i16::from(trot),
        91..=180 => -(i16::from(trot) - 90),
        255 => 255,
        _ => 0,
    };
    let align = Alignment { h, v, wrap: flags & 1 << 6 != 0, shrink: flags & 1 << 8 != 0, indent: indent.min(250), rotation, ..Alignment::default() };
    let protection = Protection { locked: flags & 1 << 12 != 0, hidden: flags & 1 << 13 != 0 };
    Ok(Xf { parent, fmt, font, fill, border, align, protection })
}

/// BrtColor (2.4.337).
pub(super) fn color(b: &mut Bytes<'_>) -> Result<Color, IoError> {
    let kind = b.u8()? >> 1;
    let index = b.u8()?;
    let tint = i16::from_le_bytes(b.u16()?.to_le_bytes());
    let (r, g, bl) = (b.u8()?, b.u8()?, b.u8()?);
    b.u8()?; // alpha
    Ok(match kind {
        1 => indexed_color(&INDEXED, usize::from(index)),
        2 => Color::Rgb(u32::from(r) << 16 | u32::from(g) << 8 | u32::from(bl)),
        3 if index <= 11 => {
            let tint = (f64::from(tint) * 1000.0 / 32767.0).round().clamp(-1000.0, 1000.0) as i16;
            Color::Theme(index, tint)
        }
        _ => Color::Auto,
    })
}

/// BrtFont (2.4.690), mapped like the XLSX reader's fonts, and as a rich-text run's font.
fn font(b: &mut Bytes<'_>, budget: &mut Budget) -> Result<(Font, RunFont), IoError> {
    let height = b.u16()?;
    let flags = b.u16()?;
    let weight = b.u16()?;
    let script = b.u16()?;
    let underline = b.u8()?;
    let family = b.u8()?;
    let charset = b.u8()?;
    b.u8()?; // unused
    let raw_color = b.take(8)?;
    let mut color = color(&mut Bytes::new(raw_color))?;
    let scheme = b.u8()?;
    let name = b.text(MAX_TEXT.saturating_sub(budget.text) as u32)?;
    budget.text(name.len())?;
    let run = run_font(&name, height, flags, weight, script, underline, family, charset, raw_color, scheme);
    // Text 1 (dk1) is what "automatic" font colour means in practice.
    if color == Color::Theme(1, 0) {
        color = Color::Auto;
    }
    let font = Font {
        name,
        size: (f32::from(height) / 20.0).clamp(1.0, 409.0),
        bold: weight >= 700,
        italic: flags & 1 << 1 != 0,
        underline: match underline {
            1 => Underline::Single,
            2 => Underline::Double,
            0x21 => Underline::SingleAccounting,
            0x22 => Underline::DoubleAccounting,
            _ => Underline::None,
        },
        strike: flags & 1 << 3 != 0,
        color,
        vert: match script {
            1 => VertAlign::Superscript,
            2 => VertAlign::Subscript,
            _ => VertAlign::Baseline,
        },
        charset: Some(charset).filter(|c| *c > 1),
        family: Some(family).filter(|f| *f != 0 && *f != DEFAULT_FONT_FAMILY && *f <= MAX_FONT_FAMILY),
        minor: scheme == 2,
        major: scheme == 1,
        outline: false,
        shadow: None,
        condense: None,
        extend: None,
    };
    Ok((font, run))
}

/// A BrtFont as a rich-text run's font: the properties the record sets (flags that are off and
/// the baseline, no-underline and zero family/charset values state nothing), colour as written.
#[allow(clippy::too_many_arguments)] // the BrtFont fields, already read
fn run_font(
    name: &str,
    height: u16,
    flags: u16,
    weight: u16,
    script: u16,
    underline: u8,
    family: u8,
    charset: u8,
    color: &[u8],
    scheme: u8,
) -> RunFont {
    let on = |bit: u16| (flags & 1 << bit != 0).then_some(true);
    RunFont {
        name: Some(name.to_string()).filter(|n| !n.trim().is_empty()),
        charset: (charset != 0).then_some(i32::from(charset)),
        family: (family != 0).then_some(i32::from(family)),
        bold: (weight >= 700).then_some(true),
        italic: on(1),
        strike: on(3),
        outline: on(4),
        shadow: on(5),
        condense: on(6),
        extend: on(7),
        color: run_color(color),
        size: (height > 0).then_some(f64::from(height) / 20.0),
        underline: match underline {
            1 => Some(Underline::Single),
            2 => Some(Underline::Double),
            0x21 => Some(Underline::SingleAccounting),
            0x22 => Some(Underline::DoubleAccounting),
            _ => None,
        },
        vert_align: match script {
            1 => Some(VertAlign::Superscript),
            2 => Some(VertAlign::Subscript),
            _ => None,
        },
        scheme: match scheme {
            1 => Some("major".to_string()),
            2 => Some("minor".to_string()),
            _ => None,
        },
    }
}

/// A BrtColor (2.4.337) as written: automatic, an indexed colour, ARGB or a theme colour + tint.
fn run_color(raw: &[u8]) -> Option<RunColor> {
    let &[kind, index, t0, t1, r, g, bl, a] = raw else { return None };
    let tint = f64::from(i16::from_le_bytes([t0, t1])) / 32767.0;
    let tint = (tint != 0.0).then_some(tint);
    Some(match kind >> 1 {
        0 => RunColor { auto: Some(true), ..RunColor::default() },
        1 => RunColor { indexed: Some(u32::from(index)), tint, ..RunColor::default() },
        2 => RunColor { rgb: Some(format!("{a:02X}{r:02X}{g:02X}{bl:02X}")), tint, ..RunColor::default() },
        3 => RunColor { theme: Some(u32::from(index)), tint, ..RunColor::default() },
        _ => return None,
    })
}

/// BrtFill (2.4.681). A gradient fill opens as a solid fill in its first stop's colour (the stop
/// with the lowest position), as the XLSX reader does; a gradient with no stops or a truncated
/// stop list opens as no fill rather than failing the workbook.
fn fill(b: &mut Bytes<'_>) -> Result<Fill, IoError> {
    let fls = b.u32()?;
    let fg = color(b)?;
    let bg = color(b)?;
    let pattern = match fls {
        1 => return Ok(Fill::solid(fg)),
        0x28 => return Ok(gradient_first_stop(b).map_or_else(Fill::default, Fill::solid)),
        2 => PatternType::Gray50,
        3 => PatternType::Gray75,
        4 => PatternType::Gray25,
        5 => PatternType::DarkHorizontal,
        6 => PatternType::DarkVertical,
        7 => PatternType::DarkDown,
        8 => PatternType::DarkUp,
        9 => PatternType::DarkGrid,
        10 => PatternType::DarkTrellis,
        11 => PatternType::LightHorizontal,
        12 => PatternType::LightVertical,
        13 => PatternType::LightDown,
        14 => PatternType::LightUp,
        15 => PatternType::LightGrid,
        16 => PatternType::LightTrellis,
        17 => PatternType::Gray125,
        18 => PatternType::Gray0625,
        _ => return Ok(Fill::default()),
    };
    Ok(Fill { pattern, fg, bg })
}

/// The colour of the lowest-positioned GradientStop (2.5.68) of a gradient BrtFill, read after its
/// two colours; the first stop wins ties and NaN positions sort last. `None` when there are no
/// stops or the record ends before all `cNumStop` of them.
fn gradient_first_stop(b: &mut Bytes<'_>) -> Option<Color> {
    // iGradientType, then xnumDegree and the four xnumFillTo* doubles.
    b.take(4 + 5 * 8).ok()?;
    let count = b.u32().ok()?;
    let mut best: Option<(f64, Color)> = None;
    for _ in 0..count {
        let stop = color(b).ok()?;
        let position = f64::from_le_bytes(b.take(8).ok()?.try_into().ok()?);
        let lower = match best {
            None => true,
            Some((p, _)) => p.is_nan() && !position.is_nan() || position < p,
        };
        if lower {
            best = Some((position, stop));
        }
    }
    best.map(|(_, c)| c)
}

/// Blxf (2.5.5).
fn line(b: &mut Bytes<'_>) -> Result<BorderLine, IoError> {
    let style = match b.u8()? {
        1 => BorderStyle::Thin,
        2 => BorderStyle::Medium,
        3 => BorderStyle::Dashed,
        4 => BorderStyle::Dotted,
        5 => BorderStyle::Thick,
        6 => BorderStyle::Double,
        7 => BorderStyle::Hair,
        8 => BorderStyle::MediumDashed,
        9 => BorderStyle::DashDot,
        10 => BorderStyle::MediumDashDot,
        11 => BorderStyle::DashDotDot,
        12 => BorderStyle::MediumDashDotDot,
        13 => BorderStyle::SlantDashDot,
        _ => BorderStyle::None,
    };
    b.u8()?; // reserved
    Ok(BorderLine { style, color: color(b)? })
}

/// BrtBorder (2.4.314): diagonal flags, then top, bottom, left, right and diagonal lines.
fn border(b: &mut Bytes<'_>) -> Result<Borders, IoError> {
    let flags = b.u8()?;
    let (top, bottom, left, right, diag) = (line(b)?, line(b)?, line(b)?, line(b)?, line(b)?);
    let pick = |bit: u8| if flags & bit != 0 { diag } else { BorderLine::default() };
    Ok(Borders { left, right, top, bottom, diag_down: pick(1), diag_up: pick(2), ..Borders::default() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_out_of_range_are_automatic_and_tints_clamp() {
        let read = |bytes: [u8; 8]| color(&mut Bytes::new(&bytes)).unwrap();
        assert_eq!(read([1 << 1, 64, 0, 0, 0, 0, 0, 0]), Color::Auto);
        // The system background (index 65) is white; past it is automatic again.
        assert_eq!(read([1 << 1, 65, 0, 0, 0, 0, 0, 0]), Color::Rgb(0xFFFFFF));
        assert_eq!(read([1 << 1, 66, 0, 0, 0, 0, 0, 0]), Color::Auto);
        assert_eq!(read([3 << 1, 12, 0, 0, 0, 0, 0, 0]), Color::Auto);
        assert_eq!(read([3 << 1, 4, 0x00, 0x80, 0, 0, 0, 0]), Color::Theme(4, -1000));
        assert_eq!(read([9 << 1, 0, 0, 0, 1, 2, 3, 0]), Color::Auto);
        assert!(color(&mut Bytes::new(&[2 << 1, 0, 0])).is_err());
    }

    #[test]
    fn gradient_and_unknown_fills_are_default_and_short_borders_fail() {
        let mut gradient = 0x28u32.to_le_bytes().to_vec();
        gradient.extend([0; 16]);
        assert_eq!(fill(&mut Bytes::new(&gradient)).unwrap(), Fill::default());
        assert!(border(&mut Bytes::new(&[3; 50])).is_err());
    }

    #[test]
    fn gradient_stops_with_nan_positions_sort_last() {
        let stop = |rgb: [u8; 3], position: f64| {
            let mut out = vec![2 << 1, 0, 0, 0, rgb[0], rgb[1], rgb[2], 0xFF];
            out.extend(position.to_le_bytes());
            out
        };
        let mut record = 0x28u32.to_le_bytes().to_vec();
        record.extend([0; 16 + 4 + 40]);
        record.extend(3u32.to_le_bytes());
        record.extend(stop([0x11, 0x11, 0x11], f64::NAN));
        record.extend(stop([0x22, 0x22, 0x22], 0.5));
        record.extend(stop([0x33, 0x33, 0x33], 0.5));
        assert_eq!(fill(&mut Bytes::new(&record)).unwrap(), Fill::solid(Color::Rgb(0x222222)));
    }
}
