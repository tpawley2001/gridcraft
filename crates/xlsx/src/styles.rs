//! `styles.xml`: reading cell formats and differential formats into model styles, and writing
//! the workbook's style table.

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

use gridcraft_model::style::{DxfStated, Protection};
use gridcraft_model::{
    Alignment, BorderLine, BorderStyle, Borders, CellStyleId, Color, CustomTableStyle, Fill, Font, HAlign, NumFmt, PatternType, ReadingOrder, Style,
    TableStyleElement, TableStyles, Underline, VAlign, VertAlign, Workbook,
};

use crate::tables::{INDEXED, builtin_format, builtin_id, locale_builtin};
use crate::xml::{El, esc_attr, num};

// ---------------------------------------------------------------- reading

/// Longest font name kept, in characters (Excel's own limit is 31).
pub const MAX_FONT_NAME_CHARS: usize = 255;

/// Styles read from a file.
#[derive(Debug, Default)]
pub struct StylesIn {
    /// Cell formats (`cellXfs`) in file order.
    pub xfs: Vec<Style>,
    /// Differential formats (`dxfs`) in file order.
    pub dxfs: Vec<Style>,
    pub palette: Vec<u32>,
    /// Named cell styles (`cellStyles` with their `cellStyleXfs`).
    pub named: Vec<(String, Style)>,
    /// Built-in identity of the named styles that state one (`builtinId`, `iLevel`, `hidden`,
    /// `customBuiltin`), by name.
    pub named_ids: Vec<(String, CellStyleId)>,
    /// Custom number formats (`numFmts`) by id.
    pub num_fmts: HashMap<u32, String>,
    /// The custom palette (`colors/indexedColors`) to keep: ARGB, 64 entries, `None` when absent
    /// or equal to the built-in one (see [`retained_palette`]).
    pub indexed_colors: Option<Vec<u32>>,
    /// Recent Colors (`colors/mruColors`), ARGB, in file order; only `rgb=` colours.
    pub mru_colors: Vec<u32>,
    /// Custom table styles (`tableStyles`), with each element's `dxfId` resolved against `dxfs`.
    pub table_styles: TableStyles,
}

/// An `rgb` attribute as ARGB: 8 hex digits as written, 6 hex digits with alpha `FF`.
fn parse_argb(s: &str) -> Option<u32> {
    let h = s.trim();
    if !h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let v = u32::from_str_radix(h, 16).ok()?;
    match h.len() {
        8 => Some(v),
        6 => Some(0xFF00_0000 | v),
        _ => None,
    }
}

/// The palette an `indexedColors` element holds, as Excel keeps it on save: 64 ARGB entries (a
/// short palette padded with the built-in colours, alpha `00`; an unparsable entry takes the
/// built-in colour of its index), or `None` when it is empty or its colours equal the built-in
/// palette (Excel drops it then).
fn retained_palette(ix: &El) -> Option<Vec<u32>> {
    let given: Vec<Option<u32>> = ix.kids("rgbColor").take(INDEXED.len()).map(|c| c.attr("rgb").and_then(parse_argb)).collect();
    if given.is_empty() {
        return None;
    }
    let palette: Vec<u32> = INDEXED.iter().enumerate().map(|(i, &def)| given.get(i).copied().flatten().unwrap_or(def)).collect();
    let is_default = palette.iter().zip(INDEXED.iter()).all(|(&c, &def)| c & 0x00FF_FFFF == def);
    (!is_default).then_some(palette)
}

/// Recent Colors (`mruColors`): the `rgb=` colours in order, unparsable ones skipped.
fn recent_colors(root: &El) -> Vec<u32> {
    root.path(&["colors", "mruColors"]).map(|m| m.kids("color").filter_map(|c| c.attr("rgb").and_then(parse_argb)).collect()).unwrap_or_default()
}

pub fn read_color(e: &El, palette: &[u32]) -> Color {
    if e.flag("auto", false) {
        return Color::Auto;
    }
    if let Some(rgb) = e.attr("rgb") {
        return Color::from_hex(rgb).unwrap_or(Color::Auto);
    }
    if let Some(t) = e.attr_u32("theme") {
        if t > 11 {
            return Color::Auto;
        }
        let tint = e.attr_f64("tint").map(|v| (v * 1000.0).round().clamp(-1000.0, 1000.0) as i16).unwrap_or(0);
        return Color::Theme(t as u8, tint);
    }
    if let Some(i) = e.attr_u32("indexed") {
        return usize::try_from(i).map_or(Color::Auto, |i| crate::tables::indexed_color(palette, i));
    }
    Color::Auto
}

fn opt_color(e: Option<&El>, palette: &[u32]) -> Color {
    e.map(|e| read_color(e, palette)).unwrap_or(Color::Auto)
}

/// `<b/>`-style boolean property elements: present means true unless `val` says otherwise.
fn bool_prop(e: &El, name: &str) -> bool {
    e.child(name).is_some_and(|c| c.flag("val", true))
}

/// A stated font effect (`<outline>`, `<shadow>`, `<condense>`, `<extend>`): no `val` is on,
/// `1`/`true` on, `0`/`false` off; an absent element or an unknown value states nothing.
fn stated_prop(e: &El, name: &str) -> Option<bool> {
    let c = e.child(name)?;
    match c.attr("val") {
        None => Some(true),
        Some("1" | "true") => Some(true),
        Some("0" | "false") => Some(false),
        Some(_) => None,
    }
}

/// A font's `outline` as the shared SpreadsheetML font (`craft-xlsx`) reads it: `None` when the
/// element is absent, `Some(false)` when it says `val="0"` (stated off, which a differential
/// format keeps), `Some(true)` when on.
fn shared_outline(e: &El) -> Option<bool> {
    craft_xlsx::Font::read(&crate::chart::to_craft_el(e)).outline
}

/// The shared SpreadsheetML font's `outline` element for `outline`, written as it writes it:
/// `<outline/>`, `<outline val="0"/>`, or nothing.
fn push_shared_outline(s: &mut String, outline: Option<bool>) {
    let font = craft_xlsx::Font { outline, ..Default::default() }.to_el("font", false);
    for child in font.elements() {
        child.write_xml(s);
    }
}

const DEFAULT_FONT_FAMILY: u8 = 2;
const MAX_FONT_FAMILY: u8 = 14;

pub fn read_font(e: &El, palette: &[u32]) -> Font {
    let mut f = Font::default();
    if let Some(n) = e.child("name").or_else(|| e.child("rFont")).and_then(|n| n.attr("val")) {
        // Every cell format that uses the font copies its name: keep it short.
        f.name = match n.char_indices().nth(MAX_FONT_NAME_CHARS) {
            Some((at, _)) => n.get(..at).unwrap_or_default().to_string(),
            None => n.to_string(),
        };
    }
    if let Some(sz) = e.child("sz").and_then(|s| s.attr_f64("val")) {
        f.size = sz.clamp(1.0, 409.0) as f32;
    }
    f.bold = bool_prop(e, "b");
    f.italic = bool_prop(e, "i");
    f.strike = bool_prop(e, "strike");
    f.condense = stated_prop(e, "condense");
    f.extend = stated_prop(e, "extend");
    // An unknown `val` (e.g. "yes") states nothing, as for the other three effects.
    f.outline = stated_prop(e, "outline") == Some(true);
    f.shadow = stated_prop(e, "shadow");
    if let Some(u) = e.child("u") {
        f.underline = match u.attr("val").unwrap_or("single") {
            "double" => Underline::Double,
            "singleAccounting" => Underline::SingleAccounting,
            "doubleAccounting" => Underline::DoubleAccounting,
            "none" => Underline::None,
            _ => Underline::Single,
        };
    }
    if let Some(v) = e.child_val("vertAlign") {
        f.vert = match v {
            "superscript" => VertAlign::Superscript,
            "subscript" => VertAlign::Subscript,
            _ => VertAlign::Baseline,
        };
    }
    f.charset = e.child("charset").and_then(|c| c.attr_u32("val")).and_then(|v| u8::try_from(v).ok());
    f.family = e
        .child("family")
        .and_then(|c| c.attr_u32("val"))
        .and_then(|v| u8::try_from(v).ok())
        .filter(|v| *v <= MAX_FONT_FAMILY && *v != DEFAULT_FONT_FAMILY);
    // `major` and `minor` link the face to the theme; `none`, a missing or an unknown value keep the stated face.
    let scheme = e.child_val("scheme");
    f.major = scheme == Some("major");
    f.minor = scheme == Some("minor");
    f.color = opt_color(e.child("color"), palette);
    // Text 1 (dk1) is what "automatic" font colour means in practice.
    if f.color == Color::Theme(1, 0) {
        f.color = Color::Auto;
    }
    f
}

fn pattern_from(s: &str) -> PatternType {
    match s {
        "solid" => PatternType::Solid,
        "mediumGray" => PatternType::Gray50,
        "darkGray" => PatternType::Gray75,
        "lightGray" => PatternType::Gray25,
        "gray125" => PatternType::Gray125,
        "gray0625" => PatternType::Gray0625,
        "darkHorizontal" => PatternType::DarkHorizontal,
        "darkVertical" => PatternType::DarkVertical,
        "darkDown" => PatternType::DarkDown,
        "darkUp" => PatternType::DarkUp,
        "darkGrid" => PatternType::DarkGrid,
        "darkTrellis" => PatternType::DarkTrellis,
        "lightHorizontal" => PatternType::LightHorizontal,
        "lightVertical" => PatternType::LightVertical,
        "lightDown" => PatternType::LightDown,
        "lightUp" => PatternType::LightUp,
        "lightGrid" => PatternType::LightGrid,
        "lightTrellis" => PatternType::LightTrellis,
        _ => PatternType::None,
    }
}

fn pattern_name(p: PatternType) -> &'static str {
    match p {
        PatternType::None => "none",
        PatternType::Solid => "solid",
        PatternType::Gray50 => "mediumGray",
        PatternType::Gray75 => "darkGray",
        PatternType::Gray25 => "lightGray",
        PatternType::Gray125 => "gray125",
        PatternType::Gray0625 => "gray0625",
        PatternType::DarkHorizontal => "darkHorizontal",
        PatternType::DarkVertical => "darkVertical",
        PatternType::DarkDown => "darkDown",
        PatternType::DarkUp => "darkUp",
        PatternType::DarkGrid => "darkGrid",
        PatternType::DarkTrellis => "darkTrellis",
        PatternType::LightHorizontal => "lightHorizontal",
        PatternType::LightVertical => "lightVertical",
        PatternType::LightDown => "lightDown",
        PatternType::LightUp => "lightUp",
        PatternType::LightGrid => "lightGrid",
        PatternType::LightTrellis => "lightTrellis",
    }
}

/// A `<fill>`. In differential formats a solid fill's colour is the *background* colour and the
/// pattern type may be omitted.
pub fn read_fill(e: &El, palette: &[u32], dxf: bool) -> Fill {
    if let Some(p) = e.child("patternFill") {
        let fg = opt_color(p.child("fgColor"), palette);
        let bg = opt_color(p.child("bgColor"), palette);
        let pt = p.attr("patternType");
        if dxf && (pt.is_none() || pt == Some("solid")) {
            let c = if bg != Color::Auto { bg } else { fg };
            if c == Color::Auto && pt.is_none() {
                return Fill::default();
            }
            return Fill::solid(c);
        }
        let pattern = pattern_from(pt.unwrap_or("none"));
        if pattern == PatternType::None {
            return Fill::default();
        }
        return Fill { pattern, fg, bg };
    }
    if let Some(g) = e.child("gradientFill") {
        // Approximated by the first stop's colour.
        if let Some(c) = g.kids("stop").next().and_then(|s| s.child("color")) {
            return Fill::solid(read_color(c, palette));
        }
    }
    Fill::default()
}

fn border_style(s: &str) -> BorderStyle {
    // Lenient on read: a name the format doesn't define reads as no border.
    BorderStyle::from_name(s).unwrap_or_default()
}

fn border_style_name(s: BorderStyle) -> &'static str {
    s.name()
}

fn read_line(e: Option<&El>, palette: &[u32]) -> BorderLine {
    let Some(e) = e else { return BorderLine::default() };
    let style = border_style(e.attr("style").unwrap_or("none"));
    if style == BorderStyle::None {
        return BorderLine::default();
    }
    BorderLine { style, color: opt_color(e.child("color"), palette) }
}

pub fn read_border(e: &El, palette: &[u32]) -> Borders {
    let diag = read_line(e.child("diagonal"), palette);
    Borders {
        left: read_line(e.child("left").or_else(|| e.child("start")), palette),
        right: read_line(e.child("right").or_else(|| e.child("end")), palette),
        top: read_line(e.child("top"), palette),
        bottom: read_line(e.child("bottom"), palette),
        diag_down: if e.flag("diagonalDown", false) { diag } else { BorderLine::default() },
        diag_up: if e.flag("diagonalUp", false) { diag } else { BorderLine::default() },
        // Inside lines are read whatever the outer edges say: a differential format can state
        // them alone (ECMA-376 §18.8.4).
        horizontal: read_line(e.child("horizontal"), palette),
        vertical: read_line(e.child("vertical"), palette),
        // The schema default is true, so only an explicit value is kept; an absent attribute
        // stays absent on save.
        outline: e.attr_bool("outline"),
    }
}

fn read_alignment(a: &El) -> Alignment {
    let mut al = Alignment {
        h: match a.attr("horizontal").unwrap_or("general") {
            "left" => HAlign::Left,
            "center" => HAlign::Center,
            "right" => HAlign::Right,
            "fill" => HAlign::Fill,
            "justify" => HAlign::Justify,
            "centerContinuous" => HAlign::CenterAcross,
            "distributed" => HAlign::Distributed,
            _ => HAlign::General,
        },
        v: match a.attr("vertical").unwrap_or("bottom") {
            "top" => VAlign::Top,
            "center" => VAlign::Center,
            "justify" => VAlign::Justify,
            "distributed" => VAlign::Distributed,
            _ => VAlign::Bottom,
        },
        wrap: a.flag("wrapText", false),
        shrink: a.flag("shrinkToFit", false),
        indent: a.attr_u32("indent").unwrap_or(0).min(250) as u8,
        rotation: 0,
        justify_last_line: a.attr_bool("justifyLastLine"),
        relative_indent: a.attr("relativeIndent").and_then(|v| v.trim().parse::<i32>().ok()),
        reading_order: match a.attr_u32("readingOrder") {
            Some(0) => Some(ReadingOrder::Context),
            Some(1) => Some(ReadingOrder::LeftToRight),
            Some(2) => Some(ReadingOrder::RightToLeft),
            _ => None,
        },
        padding: [None; 4],
    };
    if let Some(r) = a.attr_i64("textRotation") {
        al.rotation = match r {
            0..=90 => r as i16,
            91..=180 => -((r - 90) as i16),
            255 => 255,
            _ => 0,
        };
    }
    al
}

fn read_protection(p: &El) -> Protection {
    Protection { locked: p.flag("locked", true), hidden: p.flag("hidden", false) }
}

/// A number format by id. Custom formats are built once and shared (`NumFmt` is an `Arc`), so
/// many cell formats naming one long code don't each copy it.
fn num_fmt_code(id: u32, custom: &HashMap<u32, NumFmt>) -> NumFmt {
    if let Some(c) = custom.get(&id) {
        return c.clone();
    }
    let code = builtin_format(id).or_else(|| locale_builtin(id).and_then(builtin_format));
    NumFmt::new(code.unwrap_or("General"))
}

fn read_xf(xf: &El, fonts: &[Font], fills: &[Fill], borders: &[Borders], fmts: &HashMap<u32, NumFmt>, checkboxes: &[bool]) -> Style {
    let mut s = Style::default();
    if let Some(f) = xf.attr_u32("fontId").and_then(|i| fonts.get(i as usize)) {
        s.font = f.clone();
    } else if let Some(f) = fonts.first() {
        s.font = f.clone();
    }
    if let Some(f) = xf.attr_u32("fillId").and_then(|i| fills.get(i as usize)) {
        s.fill = *f;
    }
    if let Some(b) = xf.attr_u32("borderId").and_then(|i| borders.get(i as usize)) {
        s.borders = *b;
    }
    s.num_fmt = num_fmt_code(xf.attr_u32("numFmtId").unwrap_or(0), fmts);
    // A checkbox cell control (Insert › Checkbox) is a feature-property-bag complement on the xf.
    if crate::feature_bags::xf_is_checkbox(xf, checkboxes) {
        s.num_fmt = NumFmt::new("checkbox");
    }
    if let Some(a) = xf.child("alignment") {
        s.align = read_alignment(a);
    }
    if let Some(p) = xf.child("protection") {
        s.protection = read_protection(p);
    }
    s
}

/// `checkboxes`: for each `xfComplement` index, whether it is a checkbox (see
/// [`crate::feature_bags::checkbox_complements`]); empty when the file has no feature property bags.
/// `minor_font`: the theme's body font, which fonts with `<scheme val="minor"/>` follow.
/// `theme_fonts`: the (heading, body) faces of the file's own theme part, when it has one: a
/// scheme-linked font shows the theme's face even when its cached `<name>` is stale.
pub fn read_styles(root: &El, checkboxes: &[bool], minor_font: &str, theme_fonts: Option<(&str, &str)>) -> StylesIn {
    let mut palette: Vec<u32> = INDEXED.to_vec();
    let indexed_colors = root.path(&["colors", "indexedColors"]).and_then(retained_palette);
    let mru_colors = recent_colors(root);
    if let Some(ix) = root.path(&["colors", "indexedColors"]) {
        let custom: Vec<u32> = ix
            .kids("rgbColor")
            .map(|c| match read_color(c, &INDEXED) {
                Color::Rgb(v) => v,
                _ => 0,
            })
            .collect();
        if !custom.is_empty() {
            palette = custom;
        }
    }
    let mut fmts = HashMap::new();
    if let Some(n) = root.child("numFmts") {
        for f in n.kids("numFmt") {
            if let (Some(id), Some(code)) = (f.attr_u32("numFmtId"), f.attr("formatCode")) {
                fmts.insert(id, code.to_string());
            }
        }
    }
    // One shared `NumFmt` per custom id a cell format or differential format refers to (`NumFmt`
    // is an `Arc`); declared but unused codes get no second copy.
    let mut used: HashSet<u32> = HashSet::new();
    for list in ["cellXfs", "cellStyleXfs"] {
        if let Some(x) = root.child(list) {
            used.extend(x.kids("xf").map(|xf| xf.attr_u32("numFmtId").unwrap_or(0)));
        }
    }
    if let Some(d) = root.child("dxfs") {
        used.extend(
            d.kids("dxf").filter_map(|x| x.child("numFmt")).filter(|n| n.attr("formatCode").is_none()).filter_map(|n| n.attr_u32("numFmtId")),
        );
    }
    let shared_fmts: HashMap<u32, NumFmt> = fmts.iter().filter(|(id, _)| used.contains(id)).map(|(&id, code)| (id, NumFmt::new(code))).collect();
    // The scheme link only means something on a font in the body face; elsewhere it stays as a new font has it.
    let body_font = |e: &El| {
        let mut f = read_font(e, &palette);
        resolve_scheme_face(&mut f, theme_fonts);
        if !f.major {
            f.minor |= f.name != minor_font;
        }
        f
    };
    let fonts: Vec<Font> = root.child("fonts").map(|f| f.kids("font").map(body_font).collect()).unwrap_or_default();
    let fills: Vec<Fill> = root.child("fills").map(|f| f.kids("fill").map(|e| read_fill(e, &palette, false)).collect()).unwrap_or_default();
    let borders: Vec<Borders> = root.child("borders").map(|f| f.kids("border").map(|e| read_border(e, &palette)).collect()).unwrap_or_default();
    // The named cell style each cell format is based on (`xf/@xfId`, ECMA-376 Part 1 §18.8.45):
    // the first `cellStyle` naming that style XF. Normal, an unnamed style XF and an index past
    // `cellStyleXfs` read as no link.
    let n_style_xfs = root.child("cellStyleXfs").map_or(0, |x| x.kids("xf").count());
    let style_names: HashMap<u32, &str> = {
        let mut m = HashMap::new();
        if let Some(cs) = root.child("cellStyles") {
            for c in cs.kids("cellStyle") {
                if let (Some(name), Some(i)) = (c.attr("name"), c.attr_u32("xfId")) {
                    m.entry(i).or_insert(name);
                }
            }
        }
        m
    };
    let link = |xf: &El| -> Option<String> {
        let i = xf.attr_u32("xfId")?;
        if i as usize >= n_style_xfs {
            return None;
        }
        style_names.get(&i).filter(|n| !n.is_empty() && **n != "Normal").map(|n| (*n).to_string())
    };
    let xfs = root
        .child("cellXfs")
        .map(|x| {
            x.kids("xf")
                .map(|xf| {
                    // The quote prefix is a cell-format flag; named cell styles never carry it.
                    let mut s = read_xf(xf, &fonts, &fills, &borders, &shared_fmts, checkboxes);
                    s.quote_prefix = xf.flag("quotePrefix", false);
                    s.cell_style = link(xf);
                    s
                })
                .collect()
        })
        .unwrap_or_default();
    let style_xfs: Vec<Style> = root
        .child("cellStyleXfs")
        .map(|x| x.kids("xf").map(|xf| read_xf(xf, &fonts, &fills, &borders, &shared_fmts, &[])).collect())
        .unwrap_or_default();
    let mut named = Vec::new();
    let mut named_ids = Vec::new();
    if let Some(cs) = root.child("cellStyles") {
        for c in cs.kids("cellStyle") {
            if let (Some(name), Some(s)) = (c.attr("name"), c.attr_u32("xfId").and_then(|i| style_xfs.get(i as usize)))
                && name != "Normal"
            {
                named.push((name.to_string(), s.clone()));
                let id = CellStyleId {
                    builtin_id: c.attr_u32("builtinId"),
                    i_level: c.attr_u32("iLevel"),
                    hidden: c.attr_bool("hidden").unwrap_or(false),
                    custom_builtin: c.attr_bool("customBuiltin").unwrap_or(false),
                };
                named_ids.push((name.to_string(), id));
            }
        }
    }
    // Inline dxf format codes are interned: a code repeated by many dxfs is one allocation.
    let mut inline_fmts = HashMap::new();
    let dxfs: Vec<Style> =
        root.child("dxfs").map(|d| d.kids("dxf").map(|x| read_dxf(x, &palette, &shared_fmts, &mut inline_fmts)).collect()).unwrap_or_default();
    let table_styles = root.child("tableStyles").map(|t| read_table_styles(t, &dxfs)).unwrap_or_default();
    StylesIn { xfs, dxfs, palette, named, named_ids, num_fmts: fmts, indexed_colors, mru_colors, table_styles }
}

/// `<tableStyles>` (ECMA-376 Part 1 §18.8.42). A `dxfId` past the end of `dxfs` keeps the element
/// without a format. The `count` attributes are not trusted.
fn read_table_styles(t: &El, dxfs: &[Style]) -> TableStyles {
    let styles = t
        .kids("tableStyle")
        .map(|s| CustomTableStyle {
            name: s.attr("name").unwrap_or("").to_string(),
            pivot: s.attr_bool("pivot").unwrap_or(true),
            table: s.attr_bool("table").unwrap_or(true),
            elements: s
                .kids("tableStyleElement")
                .map(|e| TableStyleElement {
                    kind: e.attr("type").unwrap_or("").to_string(),
                    size: e.attr_u32("size").unwrap_or(1),
                    dxf: e.attr_u32("dxfId").and_then(|i| dxfs.get(i as usize)).cloned(),
                })
                .collect(),
        })
        .collect();
    TableStyles {
        default_table_style: t.attr("defaultTableStyle").map(str::to_string),
        default_pivot_style: t.attr("defaultPivotStyle").map(str::to_string),
        styles,
    }
}

/// `<tableStyles>` for the workbook, registering each element's format in `dxfs`.
fn table_styles_xml(ts: &TableStyles, dxfs: &mut Vec<Style>) -> String {
    let table = ts.default_table_style.as_deref().unwrap_or("TableStyleMedium2");
    let pivot = ts.default_pivot_style.as_deref().unwrap_or("PivotStyleLight16");
    let mut s =
        format!("<tableStyles count=\"{}\" defaultTableStyle=\"{}\" defaultPivotStyle=\"{}\"", ts.styles.len(), esc_attr(table), esc_attr(pivot));
    if ts.styles.is_empty() {
        s.push_str("/>");
        return s;
    }
    s.push('>');
    for st in &ts.styles {
        let _ = write!(s, "<tableStyle name=\"{}\"", esc_attr(&st.name));
        if !st.pivot {
            s.push_str(" pivot=\"0\"");
        }
        if !st.table {
            s.push_str(" table=\"0\"");
        }
        let _ = write!(s, " count=\"{}\">", st.elements.len());
        for e in &st.elements {
            let _ = write!(s, "<tableStyleElement type=\"{}\"", esc_attr(&e.kind));
            if e.size != 1 {
                let _ = write!(s, " size=\"{}\"", e.size);
            }
            if let Some(d) = &e.dxf {
                let _ = write!(s, " dxfId=\"{}\"", dxf_id(dxfs, d));
            }
            s.push_str("/>");
        }
        s.push_str("</tableStyle>");
    }
    s.push_str("</tableStyles>");
    s
}

/// The `builtinId`, `iLevel`, `hidden` and `customBuiltin` attributes of a `cellStyle`, each only
/// when set.
fn cell_style_id_attrs(id: &CellStyleId) -> String {
    let mut a = String::new();
    if let Some(b) = id.builtin_id {
        let _ = write!(a, " builtinId=\"{b}\"");
    }
    if let Some(l) = id.i_level {
        let _ = write!(a, " iLevel=\"{l}\"");
    }
    if id.hidden {
        a.push_str(" hidden=\"1\"");
    }
    if id.custom_builtin {
        a.push_str(" customBuiltin=\"1\"");
    }
    a
}

/// Excel's built-in cell styles with a fixed name, by `builtinId` (ECMA-376 Part 1 §18.8.7; the
/// same numbers as [MS-XLS] BuiltInStyle.istyBuiltIn). RowLevel_n (1) and ColLevel_n (2) carry
/// their outline level and are handled separately.
const BUILTIN_STYLE_NAMES: [(u8, &str); 24] = [
    (3, "Comma"),
    (4, "Currency"),
    (5, "Percent"),
    (6, "Comma [0]"),
    (7, "Currency [0]"),
    (8, "Hyperlink"),
    (9, "Followed Hyperlink"),
    (10, "Note"),
    (11, "Warning Text"),
    (15, "Title"),
    (16, "Heading 1"),
    (17, "Heading 2"),
    (18, "Heading 3"),
    (19, "Heading 4"),
    (20, "Input"),
    (21, "Output"),
    (22, "Calculation"),
    (23, "Check Cell"),
    (24, "Linked Cell"),
    (25, "Total"),
    (26, "Good"),
    (27, "Bad"),
    (28, "Neutral"),
    (53, "Explanatory Text"),
];

/// The identity a named style made in the app takes from its name: Excel's `builtinId` for a
/// built-in style name (exact match), none for any other name.
pub fn builtin_style_id(name: &str) -> CellStyleId {
    let level = |rest: &str| rest.parse::<u32>().ok().filter(|n| (1..=7).contains(n)).map(|n| n - 1);
    let (builtin_id, i_level) = if let Some(n) = name.strip_prefix("RowLevel_").and_then(level) {
        (Some(1), Some(n))
    } else if let Some(n) = name.strip_prefix("ColLevel_").and_then(level) {
        (Some(2), Some(n))
    } else {
        match BUILTIN_STYLE_NAMES.iter().find(|(_, n)| *n == name) {
            Some((id, _)) => (Some(u32::from(*id)), None),
            None => return CellStyleId::default(),
        }
    };
    CellStyleId { builtin_id, i_level, ..CellStyleId::default() }
}

/// The name of built-in style `id` at outline `level` (the inverse of [`builtin_style_id`]):
/// RowLevel_n / ColLevel_n need a level of 0..=6. Normal (0) and unknown ids have none.
pub(crate) fn builtin_style_name(id: u8, level: u8) -> Option<String> {
    match id {
        1 | 2 if level <= 6 => Some(format!("{}_{}", if id == 1 { "RowLevel" } else { "ColLevel" }, u16::from(level) + 1)),
        _ => BUILTIN_STYLE_NAMES.iter().find(|(i, _)| *i == id).map(|(_, n)| (*n).to_string()),
    }
}

/// A font linked to the theme's heading or body font takes the theme's face (ECMA-376 §18.8.35).
fn resolve_scheme_face(f: &mut Font, theme_fonts: Option<(&str, &str)>) {
    let Some((major, minor)) = theme_fonts else { return };
    let face = if f.major {
        major
    } else if f.minor {
        minor
    } else {
        return;
    };
    if !face.is_empty() && f.name != face {
        f.name = face.to_string();
    }
}

/// One differential format (`dxf`): the style it sets over a cell's own.
fn read_dxf<'a>(x: &'a El, palette: &[u32], fmts: &HashMap<u32, NumFmt>, inline_fmts: &mut HashMap<&'a str, NumFmt>) -> Style {
    let mut s = Style::default();
    if let Some(e) = x.child("font") {
        let mut f = read_font(e, palette);
        // A differential font keeps the family it states, even the default one: the cell font
        // reader drops it as redundant, but here it is part of what the dxf says.
        if let Some(v) = e.child("family").and_then(|c| c.attr_u32("val")).and_then(|v| u8::try_from(v).ok()) {
            f.family = Some(v).filter(|v| *v <= MAX_FONT_FAMILY);
        }
        // Differential fonts rarely name a face; unless stated, keep the default face and size.
        let has_size = e.child("sz").and_then(|n| n.attr_f64("val")).is_some();
        let has_name = e.child("name").and_then(|n| n.attr("val")).is_some();
        let name = if has_name { f.name.clone() } else { s.font.name.clone() };
        let size = if has_size { f.size } else { s.font.size };
        let def = Font::default();
        let st = &mut s.dxf_stated;
        st.bold = e.child("b").is_some() && !f.bold;
        st.italic = e.child("i").is_some() && !f.italic;
        st.strike = e.child("strike").is_some() && !f.strike;
        st.outline = shared_outline(e) == Some(false);
        st.underline = e.child("u").is_some() && f.underline == Underline::None;
        st.size = has_size && size == def.size;
        st.name = has_name && name == def.name;
        st.scheme = e.child_val("scheme").map(str::to_string);
        // A differential font's scheme is in `dxf_stated`.
        s.font = Font { name, size, minor: s.font.minor, major: s.font.major, ..f };
    }
    if let Some(n) = x.child("numFmt") {
        if let Some(code) = n.attr("formatCode") {
            s.num_fmt = inline_fmts.entry(code).or_insert_with(|| NumFmt::new(code)).clone();
        } else if let Some(id) = n.attr_u32("numFmtId") {
            s.num_fmt = num_fmt_code(id, fmts);
        }
    }
    if let Some(f) = x.child("fill") {
        s.fill = read_fill(f, palette, true);
    }
    if let Some(b) = x.child("border") {
        s.borders = read_border(b, palette);
    }
    if let Some(a) = x.child("alignment") {
        s.align = read_alignment(a);
    }
    if let Some(p) = x.child("protection") {
        s.protection = read_protection(p);
        s.dxf_stated.protection = s.protection == Protection::default();
    }
    s
}

/// An inline Excel 2010 `x14:dxf` differential format, resolving `numFmtId` against `cx.num_fmts`.
pub fn read_x14_dxf(x: &El, palette: &[u32], fmts: &HashMap<u32, String>) -> Style {
    let shared: HashMap<u32, NumFmt> =
        x.child("numFmt").and_then(|n| n.attr_u32("numFmtId")).and_then(|id| fmts.get(&id).map(|c| (id, NumFmt::new(c)))).into_iter().collect();
    let mut inline_fmts = HashMap::new();
    read_dxf(x, palette, &shared, &mut inline_fmts)
}

// ---------------------------------------------------------------- writing

pub fn color_attrs(c: &Color) -> String {
    match *c {
        Color::Auto => "auto=\"1\"".into(),
        Color::Rgb(v) => format!("rgb=\"FF{:06X}\"", v & 0xFFFFFF),
        Color::Theme(i, t) => {
            if t == 0 {
                format!("theme=\"{i}\"")
            } else {
                format!("theme=\"{i}\" tint=\"{}\"", num(t as f64 / 1000.0))
            }
        }
    }
}

/// `scheme`: the theme font the face follows (`<scheme val="major"/>` or `"minor"`), if any. `dxf`: a
/// differential format's font, which writes only what it states.
fn font_xml(f: &Font, dxf: Option<&DxfStated>, scheme: Option<&str>, default_font: &str) -> String {
    let stated = dxf.cloned().unwrap_or_default();
    let mut s = String::from("<font>");
    for (on, said, tag) in [(f.bold, stated.bold, "b"), (f.italic, stated.italic, "i"), (f.strike, stated.strike, "strike")] {
        if on {
            let _ = write!(s, "<{tag}/>");
        } else if said {
            let _ = write!(s, "<{tag} val=\"0\"/>");
        }
    }
    // Schema order: condense, extend, outline, shadow come between strike and u.
    let stated_xml = |s: &mut String, v: Option<bool>, tag: &str| match v {
        Some(true) => {
            let _ = write!(s, "<{tag}/>");
        }
        Some(false) => {
            let _ = write!(s, "<{tag} val=\"0\"/>");
        }
        None => {}
    };
    stated_xml(&mut s, f.condense, "condense");
    stated_xml(&mut s, f.extend, "extend");
    let outline = if f.outline { Some(true) } else { stated.outline.then_some(false) };
    push_shared_outline(&mut s, outline);
    stated_xml(&mut s, f.shadow, "shadow");
    match f.underline {
        Underline::None if stated.underline => s.push_str("<u val=\"none\"/>"),
        Underline::None => {}
        Underline::Single => s.push_str("<u/>"),
        Underline::Double => s.push_str("<u val=\"double\"/>"),
        Underline::SingleAccounting => s.push_str("<u val=\"singleAccounting\"/>"),
        Underline::DoubleAccounting => s.push_str("<u val=\"doubleAccounting\"/>"),
    }
    match f.vert {
        VertAlign::Baseline => {}
        VertAlign::Superscript => s.push_str("<vertAlign val=\"superscript\"/>"),
        VertAlign::Subscript => s.push_str("<vertAlign val=\"subscript\"/>"),
    }
    let def = Font::default();
    if dxf.is_none() || stated.size || f.size != def.size {
        let _ = write!(s, "<sz val=\"{}\"/>", num(f.size as f64));
    }
    if f.color != Color::Auto {
        let _ = write!(s, "<color {}/>", color_attrs(&f.color));
    } else if dxf.is_none() {
        s.push_str("<color theme=\"1\"/>");
    }
    if dxf.is_none() {
        let family = f.family.filter(|v| *v <= MAX_FONT_FAMILY).unwrap_or(DEFAULT_FONT_FAMILY);
        let _ = write!(s, "<name val=\"{}\"/><family val=\"{family}\"/>", esc_attr(font_name_val(&f.name, default_font)));
        if let Some(charset) = f.charset {
            let _ = write!(s, "<charset val=\"{charset}\"/>");
        }
        if let Some(sc) = scheme {
            let _ = write!(s, "<scheme val=\"{sc}\"/>");
        }
    } else {
        if stated.name || f.name != def.name {
            let _ = write!(s, "<name val=\"{}\"/>", esc_attr(font_name_val(&f.name, default_font)));
        }
        if let Some(family) = f.family.filter(|v| *v <= MAX_FONT_FAMILY) {
            let _ = write!(s, "<family val=\"{family}\"/>");
        }
        if let Some(charset) = f.charset {
            let _ = write!(s, "<charset val=\"{charset}\"/>");
        }
        if let Some(sc) = &stated.scheme {
            let _ = write!(s, "<scheme val=\"{}\"/>", esc_attr(sc));
        }
    }
    s.push_str("</font>");
    s
}

/// The longest font name Excel accepts, in UTF-16 units (ECMA-376 Part 1 §18.8.29 `name`,
/// §18.4.5 `rFont`; Excel repairs a file with a longer one).
const MAX_FONT_NAME_UNITS: usize = 31;

/// The font name to write for `name`: cut to its first 31 UTF-16 units (never inside a character),
/// or `default_font` when empty. Only the written attribute changes, not the model.
pub(crate) fn font_name_val<'a>(name: &'a str, default_font: &'a str) -> &'a str {
    let name = if name.is_empty() { default_font } else { name };
    let mut units = 0;
    for (i, c) in name.char_indices() {
        units += c.len_utf16();
        if units > MAX_FONT_NAME_UNITS {
            return name.get(..i).unwrap_or(name);
        }
    }
    name
}

/// The name an empty font name is written as: the Normal style's font name, or Calibri when that
/// is empty too.
pub(crate) fn default_font_name(wb: &Workbook) -> &str {
    let name = wb.styles.get(gridcraft_model::StyleId::DEFAULT).font.name.as_str();
    if name.is_empty() { "Calibri" } else { name }
}

/// The `<scheme>` a cell font writes: the heading link while its face is still the theme's heading
/// font, else the body link (always tried for the Normal font) while it is the body font.
fn font_scheme(f: &Font, normal: bool, theme: &gridcraft_model::Theme) -> Option<&'static str> {
    if f.major && f.name == theme.major_font {
        Some("major")
    } else if (normal || f.minor) && f.name == theme.minor_font {
        Some("minor")
    } else {
        None
    }
}

fn fill_xml(f: &Fill, dxf: bool) -> String {
    if f.pattern == PatternType::None {
        return "<fill><patternFill patternType=\"none\"/></fill>".into();
    }
    if dxf && f.pattern == PatternType::Solid {
        let c = color_attrs(&f.fg);
        return format!("<fill><patternFill patternType=\"solid\"><fgColor {c}/><bgColor {c}/></patternFill></fill>");
    }
    let mut s = format!("<fill><patternFill patternType=\"{}\">", pattern_name(f.pattern));
    if f.fg != Color::Auto {
        let _ = write!(s, "<fgColor {}/>", color_attrs(&f.fg));
    } else if f.pattern != PatternType::Gray125 && f.pattern != PatternType::Solid {
        // A solid fill with an automatic foreground gets no `fgColor`: Excel writes solid fills
        // that way, and reads `indexed="64"` (the system foreground) on one as black. The reader
        // maps an absent fgColor and an explicit `indexed="64"` both to Auto; an optional
        // `Fill::fg` would tell them apart. Other patterns keep the automatic pattern colour.
        s.push_str("<fgColor indexed=\"64\"/>");
    }
    if f.bg != Color::Auto {
        let _ = write!(s, "<bgColor {}/>", color_attrs(&f.bg));
    } else {
        s.push_str("<bgColor indexed=\"64\"/>");
    }
    s.push_str("</patternFill></fill>");
    s
}

fn line_xml(tag: &str, l: &BorderLine) -> String {
    if l.is_none() {
        return format!("<{tag}/>");
    }
    let color = if l.color == Color::Auto { "<color indexed=\"64\"/>".to_string() } else { format!("<color {}/>", color_attrs(&l.color)) };
    format!("<{tag} style=\"{}\">{color}</{tag}>", border_style_name(l.style))
}

fn border_xml(b: &Borders) -> String {
    let mut s = String::from("<border");
    if !b.diag_up.is_none() {
        s.push_str(" diagonalUp=\"1\"");
    }
    if !b.diag_down.is_none() {
        s.push_str(" diagonalDown=\"1\"");
    }
    if let Some(o) = b.outline {
        let _ = write!(s, " outline=\"{}\"", o as u8);
    }
    s.push('>');
    s.push_str(&line_xml("left", &b.left));
    s.push_str(&line_xml("right", &b.right));
    s.push_str(&line_xml("top", &b.top));
    s.push_str(&line_xml("bottom", &b.bottom));
    s.push_str(&line_xml("diagonal", &diag_of(b)));
    // Schema order (ECMA-376 §18.8.4): vertical before horizontal.
    s.push_str(&line_xml("vertical", &b.vertical));
    s.push_str(&line_xml("horizontal", &b.horizontal));
    s.push_str("</border>");
    s
}

/// The `<diagonal>` line: both diagonal directions share one line element.
fn diag_of(b: &Borders) -> BorderLine {
    if !b.diag_down.is_none() { b.diag_down } else { b.diag_up }
}

fn alignment_xml(a: &Alignment) -> Option<String> {
    // SpreadsheetML has no cell padding: it is not written, and a style that differs from the
    // default only by padding writes no `<alignment>`.
    if (Alignment { padding: [None; 4], ..*a }) == Alignment::default() {
        return None;
    }
    let mut s = String::from("<alignment");
    let h = match a.h {
        HAlign::General => None,
        HAlign::Left => Some("left"),
        HAlign::Center => Some("center"),
        HAlign::Right => Some("right"),
        HAlign::Fill => Some("fill"),
        HAlign::Justify => Some("justify"),
        HAlign::CenterAcross => Some("centerContinuous"),
        HAlign::Distributed => Some("distributed"),
    };
    if let Some(h) = h {
        let _ = write!(s, " horizontal=\"{h}\"");
    }
    let v = match a.v {
        VAlign::Bottom => None,
        VAlign::Top => Some("top"),
        VAlign::Center => Some("center"),
        VAlign::Justify => Some("justify"),
        VAlign::Distributed => Some("distributed"),
    };
    if let Some(v) = v {
        let _ = write!(s, " vertical=\"{v}\"");
    }
    let rot = match a.rotation {
        255 => 255,
        r if (0..=90).contains(&r) => r,
        r if (-90..0).contains(&r) => 90 - r,
        _ => 0,
    };
    if rot != 0 {
        let _ = write!(s, " textRotation=\"{rot}\"");
    }
    if a.wrap {
        s.push_str(" wrapText=\"1\"");
    }
    if a.indent > 0 {
        let _ = write!(s, " indent=\"{}\"", a.indent);
    }
    if a.shrink {
        s.push_str(" shrinkToFit=\"1\"");
    }
    if let Some(j) = a.justify_last_line {
        let _ = write!(s, " justifyLastLine=\"{}\"", j as u8);
    }
    if let Some(r) = a.relative_indent {
        let _ = write!(s, " relativeIndent=\"{r}\"");
    }
    match a.reading_order {
        None => {}
        Some(ReadingOrder::Context) => s.push_str(" readingOrder=\"0\""),
        Some(ReadingOrder::LeftToRight) => s.push_str(" readingOrder=\"1\""),
        Some(ReadingOrder::RightToLeft) => s.push_str(" readingOrder=\"2\""),
    }
    s.push_str("/>");
    Some(s)
}

fn protection_xml(p: &Protection) -> Option<String> {
    if *p == Protection::default() {
        return None;
    }
    Some(format!("<protection locked=\"{}\" hidden=\"{}\"/>", p.locked as u8, p.hidden as u8))
}

/// Interns `items` into a deduplicated list, returning the index.
fn intern<T: Clone + Eq + std::hash::Hash>(list: &mut Vec<T>, map: &mut HashMap<T, u32>, item: &T) -> u32 {
    if let Some(&i) = map.get(item) {
        return i;
    }
    let i = list.len() as u32;
    list.push(item.clone());
    map.insert(item.clone(), i);
    i
}

/// Number format ids assigned while writing. Worksheets that carry inline differential formats
/// (`x14:dxf`) assign ids first, through [`crate::write::Out`]; `styles.xml` lists them all.
#[derive(Default)]
pub struct NumFmts {
    custom: Vec<(u32, String)>,
    map: HashMap<String, u32>,
}

impl NumFmts {
    pub fn id(&mut self, code: &str) -> u32 {
        if let Some(id) = builtin_id(code) {
            return id;
        }
        if let Some(&id) = self.map.get(code) {
            return id;
        }
        let id = 164 + self.custom.len() as u32;
        self.custom.push((id, code.to_string()));
        self.map.insert(code.to_string(), id);
        id
    }
}

/// `styles.xml` for the workbook: one cell format per model style, in `StyleId` order (so a
/// cell's `s` attribute is its style id), plus the given differential formats.
/// The named cell styles `write_styles` writes after Normal, in order: every non-empty,
/// non-Normal entry of `Workbook::cell_styles`.
fn named_styles_to_write(wb: &Workbook) -> Vec<&(String, Style)> {
    wb.cell_styles.iter().filter(|(name, _)| !name.is_empty() && name != "Normal").collect()
}

/// `extra_fmts` are number formats used outside cell styles (PivotTable value fields); `nf`
/// holds the ids worksheets already assigned. The returned map gives the id of every custom
/// format written.
pub fn write_styles(wb: &Workbook, dxfs: &[Style], extra_fmts: &[String], mut nf: NumFmts) -> (String, HashMap<String, u32>) {
    let mut fonts: Vec<Font> = vec![];
    let mut font_map = HashMap::new();
    let mut fills: Vec<Fill> = vec![Fill::default(), Fill { pattern: PatternType::Gray125, fg: Color::Auto, bg: Color::Auto }];
    let mut fill_map: HashMap<Fill, u32> = fills.iter().enumerate().map(|(i, f)| (*f, i as u32)).collect();
    let mut borders: Vec<Borders> = vec![Borders::default()];
    let mut border_map: HashMap<Borders, u32> = HashMap::from([(Borders::default(), 0)]);
    // The default style's font is font 0.
    intern(&mut fonts, &mut font_map, &wb.styles.get(gridcraft_model::StyleId::DEFAULT).font);

    // The `cellStyleXfs` index of each named style, in the order the named-style loop below
    // writes them (1.., Normal is 0). A cell XF's `xfId` points at the style it is based on.
    let named_styles = named_styles_to_write(wb);
    let style_index = |name: &str| -> u32 {
        let pos = named_styles.iter().position(|(n, _)| n == name).or_else(|| named_styles.iter().position(|(n, _)| n.eq_ignore_ascii_case(name)));
        pos.and_then(|p| u32::try_from(p).ok()).and_then(|p| p.checked_add(1)).unwrap_or(0)
    };
    let mut xfs = String::new();
    let mut count = 0;
    for (_, st) in wb.styles.iter() {
        let font = intern(&mut fonts, &mut font_map, &st.font);
        let fill = intern(&mut fills, &mut fill_map, &st.fill);
        let border = intern(&mut borders, &mut border_map, &st.borders);
        // A checkbox is General plus the feature-property-bag complement (see `feature_bags`).
        let checkbox = st.num_fmt.as_str() == "checkbox";
        let fmt = if checkbox { 0 } else { nf.id(st.num_fmt.as_str()) };
        let xf_id = st.cell_style.as_deref().map_or(0, style_index);
        let _ = write!(xfs, "<xf numFmtId=\"{fmt}\" fontId=\"{font}\" fillId=\"{fill}\" borderId=\"{border}\" xfId=\"{xf_id}\"");
        if st.quote_prefix {
            xfs.push_str(" quotePrefix=\"1\"");
        }
        if fmt != 0 {
            xfs.push_str(" applyNumberFormat=\"1\"");
        }
        if font != 0 {
            xfs.push_str(" applyFont=\"1\"");
        }
        if fill != 0 {
            xfs.push_str(" applyFill=\"1\"");
        }
        if border != 0 {
            xfs.push_str(" applyBorder=\"1\"");
        }
        let al = alignment_xml(&st.align);
        let pr = protection_xml(&st.protection);
        if al.is_some() {
            xfs.push_str(" applyAlignment=\"1\"");
        }
        if pr.is_some() {
            xfs.push_str(" applyProtection=\"1\"");
        }
        if al.is_none() && pr.is_none() && !checkbox {
            xfs.push_str("/>");
        } else {
            xfs.push('>');
            xfs.push_str(&al.unwrap_or_default());
            xfs.push_str(&pr.unwrap_or_default());
            if checkbox {
                xfs.push_str(&crate::feature_bags::checkbox_xf_ext());
            }
            xfs.push_str("</xf>");
        }
        count += 1;
    }

    // Named cell styles.
    let mut style_xfs = String::from("<xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/>");
    let mut cell_styles = String::from("<cellStyle name=\"Normal\" xfId=\"0\" builtinId=\"0\"/>");
    let mut named = 1;
    for (name, st) in named_styles {
        let font = intern(&mut fonts, &mut font_map, &st.font);
        let fill = intern(&mut fills, &mut fill_map, &st.fill);
        let border = intern(&mut borders, &mut border_map, &st.borders);
        let fmt = nf.id(st.num_fmt.as_str());
        let _ = write!(style_xfs, "<xf numFmtId=\"{fmt}\" fontId=\"{font}\" fillId=\"{fill}\" borderId=\"{border}\"");
        let al = alignment_xml(&st.align);
        let pr = protection_xml(&st.protection);
        if al.is_none() && pr.is_none() {
            style_xfs.push_str("/>");
        } else {
            let _ = write!(style_xfs, ">{}{}</xf>", al.unwrap_or_default(), pr.unwrap_or_default());
        }
        let _ = write!(cell_styles, "<cellStyle name=\"{}\" xfId=\"{named}\"", esc_attr(&crate::sheet_read::truncate_chars(name, 255)));
        let id = wb.cell_style_ids.iter().find(|(n, _)| n == name).map(|(_, id)| id.clone()).unwrap_or_else(|| builtin_style_id(name));
        cell_styles.push_str(&cell_style_id_attrs(&id));
        cell_styles.push_str("/>");
        named += 1;
    }

    // Custom table styles add their formats to the differential formats first.
    let mut dxfs = dxfs.to_vec();
    let table_styles = table_styles_xml(&wb.table_styles, &mut dxfs);
    let mut dx = String::new();
    for d in &dxfs {
        dx.push_str(&dxf_xml("dxf", d, &mut nf, default_font_name(wb)));
    }
    for f in extra_fmts {
        nf.id(f);
    }

    let mut s = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<styleSheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">",
    );
    if !nf.custom.is_empty() {
        let _ = write!(s, "<numFmts count=\"{}\">", nf.custom.len());
        for (id, code) in &nf.custom {
            let _ = write!(s, "<numFmt numFmtId=\"{id}\" formatCode=\"{}\"/>", esc_attr(code));
        }
        s.push_str("</numFmts>");
    }
    let _ = write!(s, "<fonts count=\"{}\">", fonts.len());
    for (i, f) in fonts.iter().enumerate() {
        // A Normal font in the theme's body face follows the theme, as Excel writes it (#805); so
        // does every other body-face font that kept the scheme link (#2517).
        s.push_str(&font_xml(f, None, font_scheme(f, i == 0, &wb.theme), default_font_name(wb)));
    }
    let _ = write!(s, "</fonts><fills count=\"{}\">", fills.len());
    for f in &fills {
        s.push_str(&fill_xml(f, false));
    }
    let _ = write!(s, "</fills><borders count=\"{}\">", borders.len());
    for b in &borders {
        s.push_str(&border_xml(b));
    }
    let _ = write!(s, "</borders><cellStyleXfs count=\"{named}\">{style_xfs}</cellStyleXfs>");
    let _ = write!(s, "<cellXfs count=\"{count}\">{xfs}</cellXfs>");
    let _ = write!(s, "<cellStyles count=\"{named}\">{cell_styles}</cellStyles>");
    let _ = write!(s, "<dxfs count=\"{}\">{dx}</dxfs>", dxfs.len());
    s.push_str(&table_styles);
    s.push_str(&colors_xml(wb));
    s.push_str("</styleSheet>");
    (s, nf.map)
}

/// `<colors>` (after `tableStyles`, ECMA-376 Part 1 §18.8.39): the workbook's custom palette and
/// Recent Colors, or nothing when it has neither.
fn colors_xml(wb: &Workbook) -> String {
    let palette = wb.indexed_colors.as_deref().filter(|p| !p.is_empty());
    if palette.is_none() && wb.mru_colors.is_empty() {
        return String::new();
    }
    let mut s = String::from("<colors>");
    if let Some(p) = palette {
        s.push_str("<indexedColors>");
        for c in p {
            let _ = write!(s, "<rgbColor rgb=\"{c:08X}\"/>");
        }
        s.push_str("</indexedColors>");
    }
    if !wb.mru_colors.is_empty() {
        s.push_str("<mruColors>");
        for c in &wb.mru_colors {
            let _ = write!(s, "<color rgb=\"{c:08X}\"/>");
        }
        s.push_str("</mruColors>");
    }
    s.push_str("</colors>");
    s
}

/// A differential format element named `tag` (`dxf`, or `x14:dxf` inline in a worksheet rule);
/// an empty font name is written as `default_font`.
pub fn dxf_xml(tag: &str, d: &Style, nf: &mut NumFmts, default_font: &str) -> String {
    let mut dx = format!("<{tag}>");
    let def = Style::default();
    if d.font.bold
        || d.font.italic
        || d.font.strike
        || d.font.outline
        || d.font.underline != Underline::None
        || d.font.color != Color::Auto
        || d.font.vert != VertAlign::Baseline
        || d.font.size != def.font.size
        || d.font.name != def.font.name
        || d.font.family.is_some()
        || d.font.charset.is_some()
        || d.font.condense.is_some()
        || d.font.extend.is_some()
        || d.font.shadow.is_some()
        || d.dxf_stated.bold
        || d.dxf_stated.italic
        || d.dxf_stated.strike
        || d.dxf_stated.outline
        || d.dxf_stated.underline
        || d.dxf_stated.size
        || d.dxf_stated.name
        || d.dxf_stated.scheme.is_some()
    {
        dx.push_str(&font_xml(&d.font, Some(&d.dxf_stated), None, default_font));
    }
    if d.num_fmt != def.num_fmt {
        let id = nf.id(d.num_fmt.as_str());
        let _ = write!(dx, "<numFmt numFmtId=\"{id}\" formatCode=\"{}\"/>", esc_attr(d.num_fmt.as_str()));
    }
    if d.fill != def.fill {
        dx.push_str(&fill_xml(&d.fill, true));
    }
    if let Some(a) = alignment_xml(&d.align) {
        dx.push_str(&a);
    }
    if d.borders != def.borders {
        dx.push_str(&border_xml(&d.borders));
    }
    if d.dxf_stated.protection || d.protection != def.protection {
        let _ = write!(dx, "<protection locked=\"{}\" hidden=\"{}\"/>", d.protection.locked as u8, d.protection.hidden as u8);
    }
    let _ = write!(dx, "</{tag}>");
    dx
}

/// Index of a differential format, adding it when new.
pub fn dxf_id(dxfs: &mut Vec<Style>, s: &Style) -> u32 {
    if let Some(i) = dxfs.iter().position(|d| d == s) {
        return i as u32;
    }
    dxfs.push(s.clone());
    (dxfs.len() - 1) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cell_font_names_are_written_as_excel_accepts_them() {
        let written = |name: &str, dxf: bool| {
            let f = Font { name: name.to_string(), ..Font::default() };
            let stated = DxfStated { name: true, ..DxfStated::default() };
            let out = font_xml(&f, dxf.then_some(&stated), None, "Cambria");
            let start = out.find("<name val=\"").unwrap() + 11;
            let end = start + out[start..].find('"').unwrap();
            out[start..end].to_string()
        };
        for dxf in [false, true] {
            let long = "F".repeat(40);
            assert_eq!(written(&long, dxf), long[..31]);
            // The 31st unit is the first half of a surrogate pair: the whole character goes.
            let split = format!("{}\u{1F600}x", "F".repeat(30));
            assert_eq!(written(&split, dxf), "F".repeat(30));
            assert_eq!(written("", dxf), "Cambria");
        }
    }

    #[test]
    fn absent_or_invalid_reading_order_is_unspecified() {
        for attribute in ["", " readingOrder=\"3\"", " readingOrder=\"-1\"", " readingOrder=\"rtl\"", " readingOrder=\"4294967296\""] {
            let xml = format!("<alignment{attribute}/>");
            let align = read_alignment(&crate::xml::parse(xml.as_bytes()).unwrap());
            assert_eq!(align, Alignment::default(), "{attribute}");
            assert_eq!(alignment_xml(&align), None);
        }
    }

    #[test]
    fn reading_order_survives_cell_named_and_differential_style_roundtrips() {
        for order in [0, 1, 2] {
            let xml = format!(
                r#"<styleSheet><cellXfs><xf/><xf><alignment readingOrder="{order}"/></xf></cellXfs>
                <cellStyleXfs><xf><alignment readingOrder="{order}"/></xf></cellStyleXfs>
                <cellStyles><cellStyle name="Directional" xfId="0"/></cellStyles>
                <dxfs><dxf><alignment readingOrder="{order}"/></dxf></dxfs></styleSheet>"#
            );
            let styles = read_styles(&crate::xml::parse(xml.as_bytes()).unwrap(), &[], "Calibri", None);
            let mut wb = Workbook::new();
            wb.styles.intern(styles.xfs[1].clone());
            wb.cell_styles = styles.named.clone();
            let (xml, _) = write_styles(&wb, &styles.dxfs, &[], NumFmts::default());
            let root = crate::xml::parse(xml.as_bytes()).unwrap();
            for section in ["dxfs", "cellXfs", "cellStyleXfs"] {
                let orders: Vec<_> = root
                    .child(section)
                    .unwrap()
                    .children
                    .iter()
                    .filter_map(|style| style.child("alignment").and_then(|a| a.attr_u32("readingOrder")))
                    .collect();
                assert_eq!(orders, [order], "{section}");
            }
            let reopened = read_styles(&root, &[], "Calibri", None);
            assert_eq!(reopened.xfs[1].align, styles.xfs[1].align);
            assert_eq!(reopened.named, styles.named);
            assert_eq!(reopened.dxfs, styles.dxfs);
        }
    }
}

#[cfg(test)]
mod builtin_style_name_tests {
    use super::{builtin_style_id, builtin_style_name};

    #[test]
    fn builtin_style_names_are_the_inverse_of_builtin_style_id() {
        for id in 0..=u8::MAX {
            for level in [0u8, 6, 7, 0xFF] {
                if let Some(name) = builtin_style_name(id, level) {
                    let back = builtin_style_id(&name);
                    assert_eq!(back.builtin_id, Some(u32::from(id)), "{name}");
                    assert_eq!(back.i_level.is_some(), id == 1 || id == 2, "{name}");
                }
            }
        }
        assert_eq!(builtin_style_name(16, 0xFF).as_deref(), Some("Heading 1"));
        assert_eq!(builtin_style_name(1, 2).as_deref(), Some("RowLevel_3"));
        assert_eq!(builtin_style_name(2, 6).as_deref(), Some("ColLevel_7"));
        assert_eq!(builtin_style_name(1, 7), None);
        assert_eq!(builtin_style_name(0, 0), None);
        assert_eq!(builtin_style_name(29, 0), None);
    }
}
