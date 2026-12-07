//! XML Spreadsheet 2003 export, the mirror image of the reader in the parent module: every sheet's
//! values, R1C1 formulas, cell styles, merges, column widths and row heights, notes, hyperlinks,
//! defined names, sheet visibility and frozen panes. Format reference: Microsoft's published
//! "XML Spreadsheet Reference" (Office XP).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use gridcraft_core::{CellRef, DateSystem, MAX_COLS, MAX_ROWS, Value};
use gridcraft_model::{
    BorderLine, BorderStyle, DEFAULT_COL_WIDTH, DEFAULT_ROW_HEIGHT, HAlign, LineInfo, PatternType, Sheet, Style, StyleId, Theme, Underline, VAlign,
    VertAlign, Visibility, Workbook,
};

use crate::IoError;

const PROLOG: &str = r#"<?xml version="1.0"?>
<?mso-application progid="Excel.Sheet"?>
<Workbook xmlns="urn:schemas-microsoft-com:office:spreadsheet"
 xmlns:o="urn:schemas-microsoft-com:office:office"
 xmlns:x="urn:schemas-microsoft-com:office:excel"
 xmlns:ss="urn:schemas-microsoft-com:office:spreadsheet"
 xmlns:html="http://www.w3.org/TR/REC-html40">
"#;
/// Largest document written; the reader refuses bigger ones.
const MAX_BYTES: usize = crate::csv::MAX_CSV_BYTES;
/// Number of the first non-default style (`s21`), as Excel numbers its own.
const FIRST_STYLE: usize = 21;

pub(super) fn workbook(wb: &Workbook) -> Result<Vec<u8>, IoError> {
    if wb.sheets.is_empty() {
        return Err(IoError::Format("a workbook with no sheets can't be saved as XML Spreadsheet 2003".into()));
    }
    let plans: Vec<Plan> = wb.sheets.iter().map(|s| Plan::of(s)).collect();
    let styles = StyleIds::collect(wb, &plans);
    let mut out = String::from(PROLOG);
    if wb.date_system == DateSystem::D1904 {
        out.push_str(" <ExcelWorkbook xmlns=\"urn:schemas-microsoft-com:office:excel\">\n  <Date1904/>\n </ExcelWorkbook>\n");
    }
    styles.write(wb, &mut out);
    names(wb, None, " ", &mut out);
    let active = wb.active_sheet.get();
    for (i, (sheet, plan)) in wb.sheets.iter().zip(&plans).enumerate() {
        worksheet(wb, i, sheet, plan, i == active, &styles, &mut out)?;
    }
    out.push_str("</Workbook>\n");
    if out.len() > MAX_BYTES {
        return Err(IoError::TooLarge("XML Spreadsheet exceeds 512 MiB".into()));
    }
    Ok(out.into_bytes())
}

/// What one sheet writes: column runs, and per row the columns of the cells written.
struct Plan {
    /// `(first, last, info)`: runs of equal adjacent columns.
    cols: Vec<(u32, u32, LineInfo)>,
    rows: BTreeMap<u32, BTreeSet<u32>>,
    /// Top-left cell of each merge written, with its extra columns and rows.
    merges: HashMap<CellRef, (u32, u32)>,
}

impl Plan {
    fn of(sheet: &Sheet) -> Plan {
        let mut cols: Vec<(u32, u32, LineInfo)> = Vec::new();
        for (&c, info) in sheet.cols.range(..MAX_COLS) {
            if !line_written(info) {
                continue;
            }
            match cols.last_mut() {
                Some((_, last, prev)) if last.checked_add(1) == Some(c) && same_line(prev, info) => *last = c,
                _ => cols.push((c, c, *info)),
            }
        }
        let covered = |at: CellRef| sheet.merges.iter().any(|m| m.contains(at) && m.start != at);
        let mut merges = HashMap::new();
        for m in &sheet.merges {
            let (s, e) = (m.start, m.end);
            if !s.is_valid() || e.row < s.row || e.col < s.col || covered(s) || merges.contains_key(&s) {
                continue;
            }
            let (across, down) = (e.col.min(MAX_COLS - 1) - s.col, e.row.min(MAX_ROWS - 1) - s.row);
            if across > 0 || down > 0 {
                merges.insert(s, (across, down));
            }
        }
        let mut at: BTreeSet<CellRef> = BTreeSet::new();
        for (c, cell) in sheet.cells.iter() {
            if !c.is_valid() {
                continue;
            }
            let content = cell.formula.is_some() || !matches!(cell.value, Value::Empty);
            if content || cell.style != sheet.inherited_style_id(c) {
                at.insert(c);
            }
        }
        at.extend(sheet.spill.keys().copied().filter(CellRef::is_valid));
        at.extend(merges.keys().copied());
        at.extend(sheet.hyperlinks.iter().filter(|(c, l)| c.is_valid() && !l.target.is_empty()).map(|(c, _)| *c));
        at.extend(sheet.comments.keys().copied().filter(CellRef::is_valid));
        let mut rows: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
        for (&r, info) in sheet.rows.range(..MAX_ROWS) {
            if line_written(info) {
                rows.entry(r).or_default();
            }
        }
        for c in at {
            if merges.contains_key(&c) || !covered(c) {
                rows.entry(c.row).or_default().insert(c.col);
            }
        }
        Plan { cols, rows, merges }
    }
}

/// A column or row entry is written when it has a size, is hidden or has a format.
fn line_written(info: &LineInfo) -> bool {
    info.size.is_some_and(f32::is_finite) || info.hidden || info.style.is_some()
}

fn same_line(a: &LineInfo, b: &LineInfo) -> bool {
    a.size == b.size && a.hidden == b.hidden && a.style == b.style
}

/// The style a written cell names: its own when it differs from what the row or column gives it.
fn cell_style(sheet: &Sheet, at: CellRef) -> Option<StyleId> {
    sheet.cells.get(at).map(|c| c.style).filter(|s| *s != sheet.inherited_style_id(at))
}

/// The `ss:ID` of each style in use, numbered in the order the sheets first use them.
struct StyleIds {
    order: Vec<StyleId>,
    ids: HashMap<StyleId, String>,
}

impl StyleIds {
    fn collect(wb: &Workbook, plans: &[Plan]) -> StyleIds {
        let mut s = StyleIds { order: Vec::new(), ids: HashMap::new() };
        for (sheet, plan) in wb.sheets.iter().zip(plans) {
            for (_, _, info) in &plan.cols {
                s.add(info.style);
            }
            for (&r, cols) in &plan.rows {
                s.add(sheet.rows.get(&r).and_then(|i| i.style));
                for &c in cols {
                    s.add(cell_style(sheet, CellRef::new(r, c)));
                }
            }
        }
        s
    }

    fn add(&mut self, id: Option<StyleId>) {
        let Some(id) = id.filter(|id| *id != StyleId::DEFAULT) else { return };
        if !self.ids.contains_key(&id) {
            self.ids.insert(id, format!("s{}", FIRST_STYLE + self.order.len()));
            self.order.push(id);
        }
    }

    fn name(&self, id: StyleId) -> &str {
        self.ids.get(&id).map_or("Default", String::as_str)
    }

    fn write(&self, wb: &Workbook, out: &mut String) {
        let normal = wb.styles.get(StyleId::DEFAULT);
        out.push_str(" <Styles>\n  <Style ss:ID=\"Default\" ss:Name=\"Normal\">\n");
        style_body(normal, &Style::default(), true, &wb.theme, out);
        out.push_str("  </Style>\n");
        for id in &self.order {
            out.push_str(&format!("  <Style ss:ID=\"{}\">\n", self.name(*id)));
            style_body(wb.styles.get(*id), normal, false, &wb.theme, out);
            out.push_str("  </Style>\n");
        }
        out.push_str(" </Styles>\n");
    }
}

/// The parts of `s` that differ from `base` (font name and size always when `full`).
fn style_body(s: &Style, base: &Style, full: bool, theme: &Theme, out: &mut String) {
    let mut attrs = String::new();
    let (a, b) = (&s.align, &base.align);
    if a.h != b.h {
        attrs.push_str(&attr("Horizontal", h_align(a.h)));
    }
    if a.v != b.v {
        attrs.push_str(&attr("Vertical", v_align(a.v)));
    }
    if a.indent != b.indent {
        attrs.push_str(&attr("Indent", &a.indent.to_string()));
    }
    if a.rotation != b.rotation {
        if a.rotation == 255 {
            attrs.push_str(&attr("VerticalText", "1"));
        } else if (-90..=90).contains(&a.rotation) {
            attrs.push_str(&attr("Rotate", &a.rotation.to_string()));
        }
    }
    if a.shrink != b.shrink {
        attrs.push_str(&attr("ShrinkToFit", flag(a.shrink)));
    }
    if a.wrap != b.wrap {
        attrs.push_str(&attr("WrapText", flag(a.wrap)));
    }
    element("Alignment", &attrs, out);

    let (sb, bb) = (&s.borders, &base.borders);
    let sides = [
        ("Bottom", sb.bottom, bb.bottom),
        ("Left", sb.left, bb.left),
        ("Right", sb.right, bb.right),
        ("Top", sb.top, bb.top),
        ("DiagonalLeft", sb.diag_down, bb.diag_down),
        ("DiagonalRight", sb.diag_up, bb.diag_up),
    ];
    let borders: Vec<String> = sides.iter().filter(|(_, l, b)| l != b).map(|(pos, l, _)| border(pos, l, theme)).collect();
    if !borders.is_empty() {
        out.push_str("   <Borders>\n");
        for b in borders {
            out.push_str(&format!("    <Border{b}/>\n"));
        }
        out.push_str("   </Borders>\n");
    }

    let (f, g) = (&s.font, &base.font);
    let mut attrs = String::new();
    if full || f.name != g.name {
        attrs.push_str(&attr("FontName", &f.name));
    }
    if full || f.size != g.size {
        attrs.push_str(&attr("Size", &f.size.to_string()));
    }
    if f.color != g.color
        && let Some(hex) = f.color.hex(theme)
    {
        attrs.push_str(&attr("Color", &hex));
    }
    if f.bold != g.bold {
        attrs.push_str(&attr("Bold", flag(f.bold)));
    }
    if f.italic != g.italic {
        attrs.push_str(&attr("Italic", flag(f.italic)));
    }
    if f.strike != g.strike {
        attrs.push_str(&attr("StrikeThrough", flag(f.strike)));
    }
    if f.underline != g.underline {
        let u = match f.underline {
            Underline::None => "None",
            Underline::Single => "Single",
            Underline::Double => "Double",
            Underline::SingleAccounting => "SingleAccounting",
            Underline::DoubleAccounting => "DoubleAccounting",
        };
        attrs.push_str(&attr("Underline", u));
    }
    if f.vert != g.vert {
        let v = match f.vert {
            VertAlign::Baseline => "None",
            VertAlign::Superscript => "Superscript",
            VertAlign::Subscript => "Subscript",
        };
        attrs.push_str(&attr("VerticalAlign", v));
    }
    element("Font", &attrs, out);

    if s.fill != base.fill {
        element("Interior", &interior(s, theme), out);
    }
    if s.num_fmt != base.num_fmt {
        element("NumberFormat", &attr("Format", s.num_fmt.as_str()), out);
    }
    let (p, q) = (&s.protection, &base.protection);
    let mut attrs = String::new();
    if p.locked != q.locked {
        attrs.push_str(&attr("Protected", flag(p.locked)));
    }
    if p.hidden != q.hidden {
        attrs.push_str(&attr("HideFormula", flag(p.hidden)));
    }
    element("Protection", &attrs, out);
}

/// `<Name attrs/>` on its own line, nothing when there are no attributes.
fn element(name: &str, attrs: &str, out: &mut String) {
    if !attrs.is_empty() {
        out.push_str(&format!("   <{name}{attrs}/>\n"));
    }
}

/// The `Interior` attributes of a fill. Solid fills and the gray shades have a name in the format;
/// the striped and crossed patterns are left out.
fn interior(s: &Style, theme: &Theme) -> String {
    let fill = &s.fill;
    let pattern = match fill.pattern {
        PatternType::None => return attr("Pattern", "None"),
        PatternType::Solid => {
            let color = fill.fg.hex(theme).map(|c| attr("Color", &c)).unwrap_or_default();
            return format!("{color}{}", attr("Pattern", "Solid"));
        }
        PatternType::Gray75 => "Gray75",
        PatternType::Gray50 => "Gray50",
        PatternType::Gray25 => "Gray25",
        PatternType::Gray125 => "Gray125",
        PatternType::Gray0625 => "Gray0625",
        _ => return String::new(),
    };
    let mut a = fill.bg.hex(theme).map(|c| attr("Color", &c)).unwrap_or_default();
    a.push_str(&attr("Pattern", pattern));
    if let Some(c) = fill.fg.hex(theme) {
        a.push_str(&attr("PatternColor", &c));
    }
    a
}

/// One `Border`'s attributes: the reader's line style and weight mapping, inverted.
fn border(position: &str, line: &BorderLine, theme: &Theme) -> String {
    let (style, weight) = match line.style {
        BorderStyle::None => ("None", 0),
        BorderStyle::Hair => ("Continuous", 0),
        BorderStyle::Thin => ("Continuous", 1),
        BorderStyle::Medium => ("Continuous", 2),
        BorderStyle::Thick => ("Continuous", 3),
        BorderStyle::Dashed => ("Dash", 1),
        BorderStyle::MediumDashed => ("Dash", 2),
        BorderStyle::Dotted => ("Dot", 1),
        BorderStyle::Double => ("Double", 3),
        BorderStyle::DashDot => ("DashDot", 1),
        BorderStyle::MediumDashDot => ("DashDot", 2),
        BorderStyle::DashDotDot => ("DashDotDot", 1),
        BorderStyle::MediumDashDotDot => ("DashDotDot", 2),
        BorderStyle::SlantDashDot => ("SlantDashDot", 2),
    };
    let mut a = attr("Position", position);
    a.push_str(&attr("LineStyle", style));
    if line.style != BorderStyle::None {
        a.push_str(&attr("Weight", &weight.to_string()));
        if let Some(c) = line.color.hex(theme) {
            a.push_str(&attr("Color", &c));
        }
    }
    a
}

fn h_align(h: HAlign) -> &'static str {
    match h {
        HAlign::General => "Automatic",
        HAlign::Left => "Left",
        HAlign::Center => "Center",
        HAlign::Right => "Right",
        HAlign::Fill => "Fill",
        HAlign::Justify => "Justify",
        HAlign::CenterAcross => "CenterAcrossSelection",
        HAlign::Distributed => "Distributed",
    }
}

fn v_align(v: VAlign) -> &'static str {
    match v {
        VAlign::Top => "Top",
        VAlign::Center => "Center",
        VAlign::Bottom => "Bottom",
        VAlign::Justify => "Justify",
        VAlign::Distributed => "Distributed",
    }
}

fn flag(b: bool) -> &'static str {
    if b { "1" } else { "0" }
}

/// ` ss:name="value"`, the value escaped.
fn attr(name: &str, value: &str) -> String {
    format!(" ss:{name}=\"{}\"", escape(value))
}

/// Text escaped for element content or a double-quoted attribute: the markup characters as
/// entities, line breaks and tabs as character references (an attribute would otherwise turn them
/// into spaces), and characters XML 1.0 doesn't allow dropped.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\n' => out.push_str("&#10;"),
            '\r' => out.push_str("&#13;"),
            '\t' => out.push_str("&#9;"),
            c if (c as u32) < 0x20 || c == '\u{FFFE}' || c == '\u{FFFF}' => {}
            c => out.push(c),
        }
    }
    out
}

/// A size in pixels as points, the shortest text that reads back as the same value.
fn points(px: f32) -> String {
    (f64::from(px) * 0.75).to_string()
}

/// `Names` with the defined names of one scope; names that don't convert to R1C1 are left out.
fn names(wb: &Workbook, scope: Option<usize>, indent: &str, out: &mut String) {
    let mut body = String::new();
    for n in wb.names.iter().filter(|n| n.scope == scope && !n.name.is_empty()) {
        let Some(refers) = crate::sylk::a1_to_r1c1(&n.formula, CellRef::new(0, 0)) else { continue };
        body.push_str(&format!("{indent} <NamedRange{}{}", attr("Name", &n.name), attr("RefersTo", &format!("={refers}"))));
        if n.hidden {
            body.push_str(&attr("Hidden", "1"));
        }
        body.push_str("/>\n");
    }
    if !body.is_empty() {
        out.push_str(&format!("{indent}<Names>\n{body}{indent}</Names>\n"));
    }
}

fn worksheet(wb: &Workbook, index: usize, sheet: &Sheet, plan: &Plan, active: bool, styles: &StyleIds, out: &mut String) -> Result<(), IoError> {
    out.push_str(&format!(" <Worksheet{}>\n", attr("Name", &sheet.name)));
    names(wb, Some(index), "  ", out);
    out.push_str("  <Table");
    if sheet.default_col_width != DEFAULT_COL_WIDTH && sheet.default_col_width.is_finite() && sheet.default_col_width > 0.0 {
        out.push_str(&attr("DefaultColumnWidth", &points(sheet.default_col_width)));
    }
    if sheet.default_row_height != DEFAULT_ROW_HEIGHT && sheet.default_row_height.is_finite() && sheet.default_row_height > 0.0 {
        out.push_str(&attr("DefaultRowHeight", &points(sheet.default_row_height)));
    }
    out.push_str(">\n");
    let mut next = 0u32;
    for &(first, last, info) in &plan.cols {
        out.push_str("   <Column");
        if first != next {
            out.push_str(&attr("Index", &(u64::from(first) + 1).to_string()));
        }
        if let Some(style) = info.style {
            out.push_str(&attr("StyleID", styles.name(style)));
        }
        if let Some(size) = info.size.filter(|s| s.is_finite()) {
            out.push_str(&attr("AutoFitWidth", "0"));
            out.push_str(&attr("Width", &points(size.max(0.0))));
        }
        if info.hidden {
            out.push_str(&attr("Hidden", "1"));
        }
        if last > first {
            out.push_str(&attr("Span", &(last - first).to_string()));
        }
        out.push_str("/>\n");
        next = last.saturating_add(1);
    }
    let mut next = 0u32;
    for (&r, cols) in &plan.rows {
        out.push_str("   <Row");
        if r != next {
            out.push_str(&attr("Index", &(u64::from(r) + 1).to_string()));
        }
        if let Some(info) = sheet.rows.get(&r) {
            if let Some(style) = info.style {
                out.push_str(&attr("StyleID", styles.name(style)));
            }
            if let Some(size) = info.size.filter(|s| s.is_finite()) {
                out.push_str(&attr("AutoFitHeight", "0"));
                out.push_str(&attr("Height", &points(size.max(0.0))));
            }
            if info.hidden {
                out.push_str(&attr("Hidden", "1"));
            }
        }
        next = r.saturating_add(1);
        if cols.is_empty() {
            out.push_str("/>\n");
            continue;
        }
        out.push_str(">\n");
        let mut next_col = 0u32;
        for &c in cols {
            next_col = cell(sheet, CellRef::new(r, c), next_col, plan, styles, out);
        }
        out.push_str("   </Row>\n");
        if out.len() > MAX_BYTES {
            return Err(IoError::TooLarge("XML Spreadsheet exceeds 512 MiB".into()));
        }
    }
    out.push_str("  </Table>\n");
    options(sheet, active, out);
    out.push_str(" </Worksheet>\n");
    Ok(())
}

/// Writes one `Cell`; returns the column the next cell would take without an `ss:Index`.
fn cell(sheet: &Sheet, at: CellRef, next: u32, plan: &Plan, styles: &StyleIds, out: &mut String) -> u32 {
    out.push_str("    <Cell");
    if at.col != next {
        out.push_str(&attr("Index", &(u64::from(at.col) + 1).to_string()));
    }
    if let Some(style) = cell_style(sheet, at) {
        out.push_str(&attr("StyleID", styles.name(style)));
    }
    let stored = sheet.cells.get(at);
    let picture = sheet.cell_pictures.contains_key(&at);
    let multi = |r: &gridcraft_core::RangeRef| r.start != r.end;
    let whole = sheet.spill_ranges.get(&at).is_some_and(multi);
    if let Some(f) = stored.and_then(|c| c.formula.as_ref()).filter(|f| !whole && !f.array.as_ref().is_some_and(multi))
        && let Some(r1c1) = crate::sylk::a1_to_r1c1(&f.text, at)
    {
        out.push_str(&attr("Formula", &format!("={r1c1}")));
    }
    let (across, down) = plan.merges.get(&at).copied().unwrap_or((0, 0));
    if across > 0 {
        out.push_str(&attr("MergeAcross", &across.to_string()));
    }
    if down > 0 {
        out.push_str(&attr("MergeDown", &down.to_string()));
    }
    if let Some(link) = sheet.hyperlinks.get(&at).filter(|l| !l.target.is_empty()) {
        let target = if link.external { link.target.clone() } else { format!("#{}", link.target) };
        out.push_str(&attr("HRef", &target));
        if let Some(tip) = &link.tooltip {
            out.push_str(&attr("HRefScreenTip", tip));
        }
    }
    let value = match stored.map(|c| &c.value) {
        _ if picture => None,
        Some(v) if !matches!(v, Value::Empty) => Some(v),
        _ => sheet.spill.get(&at),
    };
    let data = value.and_then(data);
    let note = sheet.comments.get(&at);
    if data.is_none() && note.is_none() {
        out.push_str("/>\n");
    } else {
        out.push('>');
        if let Some(d) = data {
            out.push_str(&d);
        }
        if let Some(n) = note {
            out.push_str("<Comment");
            if !n.author.is_empty() {
                out.push_str(&attr("Author", &n.author));
            }
            if n.visible {
                out.push_str(&attr("ShowAlways", "1"));
            }
            out.push_str(&format!("><ss:Data xmlns=\"http://www.w3.org/TR/REC-html40\">{}</ss:Data></Comment>", escape(&n.text)));
        }
        out.push_str("</Cell>\n");
    }
    at.col.saturating_add(across).saturating_add(1)
}

/// The `Data` element of a value; `None` for an empty value or one the format can't hold.
fn data(v: &Value) -> Option<String> {
    let (kind, text) = match v {
        Value::Empty => return None,
        Value::Number(n) if n.is_finite() => ("Number", n.to_string()),
        Value::Number(_) => return None,
        Value::Text(t) => ("String", escape(t)),
        Value::Bool(b) => ("Boolean", flag(*b).to_string()),
        Value::Error(e) => ("Error", escape(e.as_str())),
        Value::Array(a) => return a.data.first().filter(|v| !matches!(v, Value::Array(_))).and_then(data),
    };
    Some(format!("<Data ss:Type=\"{kind}\">{text}</Data>"))
}

/// `WorksheetOptions`: sheet visibility, the active sheet and frozen panes.
fn options(sheet: &Sheet, active: bool, out: &mut String) {
    let mut body = String::new();
    match sheet.visibility {
        Visibility::Visible => {}
        Visibility::Hidden => body.push_str("   <Visible>SheetHidden</Visible>\n"),
        Visibility::VeryHidden => body.push_str("   <Visible>SheetVeryHidden</Visible>\n"),
    }
    if active {
        body.push_str("   <Selected/>\n");
    }
    if let Some((rows, cols)) = sheet.freeze.filter(|(r, c)| *r > 0 || *c > 0) {
        body.push_str("   <FreezePanes/>\n   <FrozenNoSplit/>\n");
        if rows > 0 {
            body.push_str(&format!("   <SplitHorizontal>{rows}</SplitHorizontal>\n   <TopRowBottomPane>{rows}</TopRowBottomPane>\n"));
        }
        if cols > 0 {
            body.push_str(&format!("   <SplitVertical>{cols}</SplitVertical>\n   <LeftColumnRightPane>{cols}</LeftColumnRightPane>\n"));
        }
    }
    if !body.is_empty() {
        out.push_str(&format!("  <WorksheetOptions xmlns=\"urn:schemas-microsoft-com:office:excel\">\n{body}  </WorksheetOptions>\n"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_covers_markup_breaks_and_forbidden_characters() {
        assert_eq!(escape("a<b & \"c\" > d"), "a&lt;b &amp; &quot;c&quot; &gt; d");
        assert_eq!(escape("x\ny\tz\r"), "x&#10;y&#9;z&#13;");
        assert_eq!(escape("a\u{0}\u{1F}b\u{FFFF}"), "ab");
        assert_eq!(escape("é😀"), "é😀");
    }

    #[test]
    fn a_style_equal_to_its_base_writes_nothing_and_a_full_default_names_its_font() {
        let theme = Theme::default();
        let mut out = String::new();
        style_body(&Style::default(), &Style::default(), false, &theme, &mut out);
        assert!(out.is_empty(), "{out}");
        style_body(&Style::default(), &Style::default(), true, &theme, &mut out);
        assert!(out.contains("ss:FontName=") && out.contains("ss:Size="), "{out}");
        assert!(!out.contains("Interior") && !out.contains("Borders"), "{out}");
    }
}
