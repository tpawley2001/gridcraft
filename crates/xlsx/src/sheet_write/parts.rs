use std::collections::HashMap;

use super::*;
use gridcraft_model::DateGrouping;

use quick_xml::events::{BytesStart, Event};
use quick_xml::name::ResolveResult;
use quick_xml::{NsReader, Writer};

/// Valid table name: letters, digits, `_` and `.`, starting with a letter, `_` or `\`
/// (Microsoft "Names in formulas" rules).
pub(crate) fn table_name(name: &str, used: &mut HashSet<String>, n: u32) -> String {
    let mut s: String =
        name.chars().enumerate().map(|(i, c)| if c.is_alphanumeric() || c == '_' || c == '.' || (i == 0 && c == '\\') { c } else { '_' }).collect();
    if s.is_empty() || !s.starts_with(|c: char| c.is_alphabetic() || c == '_' || c == '\\') || gridcraft_core::CellRef::parse(&s).is_some() {
        s = format!("Table{n}");
    }
    let mut out = s.clone();
    let mut k = 2;
    while !used.insert(out.to_ascii_lowercase()) {
        out = format!("{s}{k}");
        k += 1;
    }
    out
}

/// Column names for a table: one per column of its range, unique and non-empty.
pub(crate) fn table_columns(t: &Table) -> Vec<String> {
    let w = t.range.width() as usize;
    let mut used = HashSet::new();
    // The next suffix to try per lowercased base, so repeated headers don't retry every suffix
    // already handed out.
    let mut next: HashMap<String, u32> = HashMap::new();
    (0..w)
        .map(|i| {
            let base = t.columns.get(i).map(|c| c.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| format!("Column{}", i + 1));
            let lower = base.to_lowercase();
            if used.insert(lower.clone()) {
                return base;
            }
            let k = next.entry(lower).or_insert(2);
            loop {
                let name = format!("{base}{k}");
                *k += 1;
                if used.insert(name.to_lowercase()) {
                    return name;
                }
            }
        })
        .collect()
}

fn filter_operator(op: &str) -> &'static str {
    match op.trim() {
        "<" => " operator=\"lessThan\"",
        "<=" => " operator=\"lessThanOrEqual\"",
        "<>" => " operator=\"notEqual\"",
        ">=" => " operator=\"greaterThanOrEqual\"",
        ">" => " operator=\"greaterThan\"",
        _ => "",
    }
}

const GC_FILTER_EXT_URI: &str = "{D7C4E9A1-2943-4B8E-9A11-6F8B2C4D5E01}";
const GC_FILTER_NS: &str = "https://gridcraft.app/ns/spreadsheetml/2026/filter";

/// An `<autoFilter>`: one `<filterColumn>` per column with a criterion or a hidden arrow
/// (`hidden` offsets within `range`), in column order.
pub(super) fn autofilter_xml(range: RangeRef, criteria: &[(u32, FilterCriterion)], hidden: &[u32], out: &mut Out) -> String {
    let mut s = format!("<autoFilter ref=\"{}\"", range.a1());
    let width = range.width();
    let mut cols: Vec<u32> = criteria.iter().map(|(c, _)| *c).chain(hidden.iter().copied().filter(|&c| c < width)).collect();
    cols.sort_unstable();
    cols.dedup();
    if cols.is_empty() {
        s.push_str("/>");
        return s;
    }
    s.push('>');
    for col in cols {
        let _ = write!(s, "<filterColumn colId=\"{col}\"");
        if hidden.contains(&col) {
            s.push_str(" hiddenButton=\"1\"");
        }
        match criteria.iter().find(|(c, _)| *c == col) {
            Some((_, c)) => {
                s.push('>');
                criterion_xml(&mut s, c, out);
                s.push_str("</filterColumn>");
            }
            None => s.push_str("/>"),
        }
    }
    let ext_cols: Vec<(u32, &[String])> = criteria
        .iter()
        .filter_map(|(col, c)| match c {
            FilterCriterion::Values { identities, .. } if !identities.is_empty() => Some((*col, identities.as_slice())),
            _ => None,
        })
        .collect();
    if !ext_cols.is_empty() {
        let _ = write!(s, "<extLst><ext uri=\"{GC_FILTER_EXT_URI}\" xmlns:gc=\"{GC_FILTER_NS}\"><gc:identities>");
        for (col, ids) in ext_cols {
            let _ = write!(s, "<gc:col colId=\"{col}\">");
            for id in ids {
                let _ = write!(s, "<gc:i v=\"{}\"/>", esc_attr(id));
            }
            s.push_str("</gc:col>");
        }
        s.push_str("</gc:identities></ext></extLst>");
    }
    s.push_str("</autoFilter>");
    s
}

/// The criterion element inside a `<filterColumn>`.
fn criterion_xml(s: &mut String, c: &FilterCriterion, out: &mut Out) {
    match c {
        FilterCriterion::Values { values, blanks, .. } => {
            let _ = write!(s, "<filters{}>", if *blanks { " blank=\"1\"" } else { "" });
            for v in values {
                let _ = write!(s, "<filter val=\"{}\"/>", esc_attr(v));
            }
            s.push_str("</filters>");
        }
        FilterCriterion::Custom { a, b, and } => {
            let _ = write!(s, "<customFilters{}>", if *and { " and=\"1\"" } else { "" });
            for (op, v) in std::iter::once(a).chain(b.iter()) {
                let _ = write!(s, "<customFilter{} val=\"{}\"/>", filter_operator(op), esc_attr(v));
            }
            s.push_str("</customFilters>");
        }
        FilterCriterion::Top10 { bottom, percent, count } => {
            let _ = write!(s, "<top10{}{} val=\"{count}\"/>", if *bottom { " top=\"0\"" } else { "" }, if *percent { " percent=\"1\"" } else { "" });
        }
        FilterCriterion::AboveAverage(above) => {
            let _ = write!(s, "<dynamicFilter type=\"{}\"/>", if *above { "aboveAverage" } else { "belowAverage" });
        }
        FilterCriterion::FillColor(c) => {
            let st = Style { fill: gridcraft_model::Fill::solid(*c), ..Default::default() };
            let _ = write!(s, "<colorFilter dxfId=\"{}\"/>", dxf_id(&mut out.dxfs, &st));
        }
        FilterCriterion::FontColor(c) => {
            // Excel keeps the chosen font color in the dxf fill, as for a cell-color criterion.
            let st = Style { fill: gridcraft_model::Fill::solid(*c), ..Default::default() };
            let _ = write!(s, "<colorFilter dxfId=\"{}\" cellColor=\"0\"/>", dxf_id(&mut out.dxfs, &st));
        }
        FilterCriterion::DateGroups { values, blanks, groups } => {
            let _ = write!(s, "<filters{}>", if *blanks { " blank=\"1\"" } else { "" });
            for v in values {
                let _ = write!(s, "<filter val=\"{}\"/>", esc_attr(v));
            }
            for g in groups {
                let _ = write!(s, "<dateGroupItem year=\"{}\"", g.year);
                for (k, v) in [("month", g.month), ("day", g.day), ("hour", g.hour), ("minute", g.minute), ("second", g.second)] {
                    if let Some(v) = v {
                        let _ = write!(s, " {k}=\"{v}\"");
                    }
                }
                let grouping = match g.grouping {
                    DateGrouping::Year => "year",
                    DateGrouping::Month => "month",
                    DateGrouping::Day => "day",
                    DateGrouping::Hour => "hour",
                    DateGrouping::Minute => "minute",
                    DateGrouping::Second => "second",
                };
                let _ = write!(s, " dateTimeGrouping=\"{grouping}\"/>");
            }
            s.push_str("</filters>");
        }
        FilterCriterion::DynamicDate { kind, val, max_val, val_iso, max_val_iso } => {
            let _ = write!(s, "<dynamicFilter type=\"{}\"", esc_attr(kind));
            if let Some(v) = val {
                let _ = write!(s, " val=\"{v}\"");
            }
            if let Some(v) = val_iso {
                let _ = write!(s, " valIso=\"{}\"", esc_attr(v));
            }
            if let Some(v) = max_val {
                let _ = write!(s, " maxVal=\"{v}\"");
            }
            if let Some(v) = max_val_iso {
                let _ = write!(s, " maxValIso=\"{}\"", esc_attr(v));
            }
            s.push_str("/>");
        }
        FilterCriterion::Icon { set, id } => {
            let _ = write!(s, "<iconFilter iconSet=\"{}\"", esc_attr(set));
            if let Some(id) = id {
                let _ = write!(s, " iconId=\"{id}\"");
            }
            s.push_str("/>");
        }
    }
}

/// Rewrites a retained query table part for the columns as saved. Each `queryTableField` takes its
/// column's new `tableColumn` id, linked through the field id a column keeps
/// (`TableColumn::query_field_id`). A field whose column is gone is dropped, and the count follows.
pub(super) fn remap_query_fields(query: &str, t: &Table) -> String {
    let new_id: HashMap<u32, u32> = t.columns.iter().enumerate().filter_map(|(i, c)| Some((c.query_field_id?, u32::try_from(i + 1).ok()?))).collect();
    let Some((_, counts)) = walk_query_fields(query, &new_id, None) else { return query.to_string() };
    walk_query_fields(query, &new_id, Some(&counts)).map(|(xml, _)| xml).unwrap_or_else(|| query.to_string())
}

/// The only elements we edit are direct SpreadsheetML children of the query-table hierarchy.
/// Extensions can contain unrelated elements with exactly the same local names.
fn query_level(parent: Option<u8>, local: &str, spreadsheet: bool) -> u8 {
    if !spreadsheet {
        return 0;
    }
    match (parent, local) {
        (None, "queryTable") => 1,
        (Some(1), "queryTableRefresh") => 2,
        (Some(2), "queryTableFields") => 3,
        (Some(3), "queryTableField") => 4,
        _ => 0,
    }
}

/// First pass counts retained fields in each container; the second writes those counts and fields.
fn walk_query_fields(query: &str, new_id: &HashMap<u32, u32>, counts: Option<&[usize]>) -> Option<(String, Vec<usize>)> {
    let mut reader = NsReader::from_reader(query.as_bytes());
    let mut writer = Writer::new(Vec::new());
    let mut buf = Vec::new();
    let mut ancestors = Vec::new();
    let mut found = Vec::new();
    let mut container = 0usize;
    let mut dropped = 0usize;
    loop {
        buf.clear();
        let (namespace, event) = reader.read_resolved_event_into(&mut buf).ok()?;
        let spreadsheet = matches!(namespace, ResolveResult::Bound(ns) if ns.as_ref() == NS_MAIN);
        if matches!(event, Event::Eof) {
            break;
        }
        if dropped > 0 {
            match event {
                Event::Start(_) => dropped += 1,
                Event::End(_) => dropped -= 1,
                _ => {}
            }
            continue;
        }
        let empty = matches!(&event, Event::Empty(_));
        let out = match event {
            Event::Start(e) | Event::Empty(e) => {
                let level = query_level(ancestors.last().copied(), e.local_name().as_ref(), spreadsheet);
                let mut element = e.to_owned();
                if level == 3 {
                    found.push(0usize);
                    if let Some(counts) = counts {
                        element = set_attr(&e, "count", &counts.get(container)?.to_string());
                    }
                    container += 1;
                } else if level == 4 {
                    match query_field_el(&e, new_id) {
                        Some(field) => {
                            *found.last_mut()? += 1;
                            element = field;
                        }
                        None => {
                            if !empty {
                                dropped = 1;
                            }
                            continue;
                        }
                    }
                }
                if empty {
                    Event::Empty(element)
                } else {
                    ancestors.push(level);
                    Event::Start(element)
                }
            }
            Event::End(e) => {
                ancestors.pop()?;
                Event::End(e)
            }
            other => other,
        };
        writer.write_event(out).ok()?;
    }
    if !ancestors.is_empty() {
        return None;
    }
    Some((String::from_utf8(writer.into_inner()).ok()?, found))
}

/// A `queryTableField` with its `tableColumnId` set to its column's new id; None when the column is gone.
fn query_field_el(e: &BytesStart, new_id: &HashMap<u32, u32>) -> Option<BytesStart<'static>> {
    let id = e.attributes().flatten().find(|a| a.key.as_ref() == "id")?;
    let new = new_id.get(&id.value.trim().parse::<u32>().ok()?)?;
    Some(set_attr(e, "tableColumnId", &new.to_string()))
}

/// The element with attribute `key` set to `value`, every other attribute kept in order.
fn set_attr(e: &BytesStart, key: &str, value: &str) -> BytesStart<'static> {
    let mut out = e.to_owned();
    out.clear_attributes();
    let mut set = false;
    for a in e.attributes().flatten() {
        if a.key.as_ref() == key {
            out.push_attribute(quick_xml::events::attributes::Attribute {
                key: quick_xml::name::QName(key),
                value: std::borrow::Cow::Borrowed(value),
            });
            set = true;
        } else {
            out.push_attribute(a);
        }
    }
    if !set {
        out.push_attribute(quick_xml::events::attributes::Attribute { key: quick_xml::name::QName(key), value: std::borrow::Cow::Borrowed(value) });
    }
    out
}

/// Writes the named cell style attributes of a table or table column whose style the workbook still
/// has, so a saved file never names a cell style it does not contain.
fn write_cell_style_names(s: &mut String, names: [(&str, &Option<String>); 3], cell_styles: &[(String, Style)]) {
    for (attr, name) in names {
        let Some(name) = name.as_deref() else { continue };
        if name == "Normal" || cell_styles.iter().any(|(n, _)| !n.is_empty() && n == name) {
            let _ = write!(s, " {attr}=\"{}\"", esc_attr(&encode_xstring(name)));
        }
    }
}

pub(super) fn table_xml(t: &Table, cols: &[String], name: &str, id: u32, cell_styles: &[(String, Style)], out: &mut Out) -> String {
    let mut s =
        format!("{XML_DECL}<table xmlns=\"{NS_MAIN}\" id=\"{id}\" name=\"{0}\" displayName=\"{0}\" ref=\"{1}\"", esc_attr(name), t.range.a1());
    if !t.header_row {
        s.push_str(" headerRowCount=\"0\"");
    }
    if t.totals_row {
        s.push_str(" totalsRowCount=\"1\"");
    } else {
        s.push_str(" totalsRowShown=\"0\"");
    }
    // `queryTable` needs its part: without it the table is plain.
    if let Some(ty) = t.table_type.as_ref().filter(|ty| *ty != "queryTable" || t.query_table.is_some()) {
        let _ = write!(s, " tableType=\"{}\"", esc_attr(ty));
    }
    for (attr, dxf) in [
        ("headerRowDxfId", &t.header_row_dxf),
        ("dataDxfId", &t.data_dxf),
        ("totalsRowDxfId", &t.totals_row_dxf),
        ("headerRowBorderDxfId", &t.header_row_border_dxf),
        ("tableBorderDxfId", &t.table_border_dxf),
        ("totalsRowBorderDxfId", &t.totals_row_border_dxf),
    ] {
        if let Some(st) = dxf {
            let _ = write!(s, " {attr}=\"{}\"", dxf_id(&mut out.dxfs, st));
        }
    }
    write_cell_style_names(
        &mut s,
        [("headerRowCellStyle", &t.header_row_cell_style), ("dataCellStyle", &t.data_cell_style), ("totalsRowCellStyle", &t.totals_row_cell_style)],
        cell_styles,
    );
    if let Some(c) = t.connection_id.filter(|_| t.table_type.as_deref() != Some("queryTable") || t.query_table.is_some()) {
        let _ = write!(s, " connectionId=\"{c}\"");
    }
    if let Some(c) = t.comment.as_deref().filter(|c| c.chars().count() <= crate::sheet_read::TABLE_COMMENT_MAX) {
        let _ = write!(s, " comment=\"{}\"", esc_attr(&encode_xstring(c)));
    }
    for (attr, on) in [("insertRow", t.insert_row), ("insertRowShift", t.insert_row_shift), ("published", t.published)] {
        if let Some(on) = on {
            let _ = write!(s, " {attr}=\"{}\"", u8::from(on));
        }
    }
    s.push('>');
    let mut sort = crate::table_sort::current_sort(t).map(|st| (st.in_autofilter, crate::table_sort::sort_state_xml(st, out)));
    if t.header_row
        && let Some(r) = t.filter_range()
        && (t.filter_button || !t.filter.is_empty())
    {
        // Filter Button off keeps the criteria (and Excel's rows stay hidden), so the filter is
        // still written; `hiddenButton="1"` on every column is the standard way to say the arrows
        // are hidden (there is no table-level attribute for it).
        let hidden: Vec<u32> = if t.filter_button { Vec::new() } else { (0..r.width()).collect() };
        let af = autofilter_xml(r, &t.filter, &hidden, out);
        match sort.take_if(|(nested, _)| *nested) {
            Some((_, x)) => s.push_str(&crate::table_sort::nest_in_autofilter(&af, &x)),
            None => s.push_str(&af),
        }
    }
    // Directly under `<table>`, or there when the AutoFilter it sat in is gone.
    if let Some((_, x)) = sort {
        s.push_str(&x);
    }
    let _ = write!(s, "<tableColumns count=\"{}\">", cols.len());
    for (i, name) in cols.iter().enumerate() {
        let col = t.columns.get(i);
        let _ = write!(s, "<tableColumn id=\"{}\"", i + 1);
        if let Some(u) = col.and_then(|c| c.unique_name.as_ref()) {
            let _ = write!(s, " uniqueName=\"{}\"", esc_attr(u));
        }
        let _ = write!(s, " name=\"{}\"", esc_attr(&encode_xstring(name)));
        if t.query_table.is_some()
            && let Some(f) = col.and_then(|c| c.query_field_id)
        {
            let _ = write!(s, " queryTableFieldId=\"{f}\"");
        }
        let totals = col.map(|c| c.totals).unwrap_or_default();
        // A hidden Total Row keeps each column's calculation, as Excel's files do: turning the row
        // back on restores it (#4296). The reader takes them whether the row is shown or not.
        let f = match totals {
            TotalsFn::None => None,
            TotalsFn::Average => Some("average"),
            TotalsFn::Count => Some("count"),
            TotalsFn::CountNums => Some("countNums"),
            TotalsFn::Max => Some("max"),
            TotalsFn::Min => Some("min"),
            TotalsFn::Sum => Some("sum"),
            TotalsFn::StdDev => Some("stdDev"),
            TotalsFn::Var => Some("var"),
            TotalsFn::Custom => Some("custom"),
        };
        if let Some(f) = f {
            let _ = write!(s, " totalsRowFunction=\"{f}\"");
        } else if let Some(l) = col.and_then(|c| c.totals_label.as_ref()) {
            let _ = write!(s, " totalsRowLabel=\"{}\"", esc_attr(l));
        }
        if let Some(c) = col {
            for (attr, dxf) in [("headerRowDxfId", &c.header_row_dxf), ("dataDxfId", &c.data_dxf), ("totalsRowDxfId", &c.totals_row_dxf)] {
                if let Some(st) = dxf {
                    let _ = write!(s, " {attr}=\"{}\"", dxf_id(&mut out.dxfs, st));
                }
            }
            write_cell_style_names(
                &mut s,
                [
                    ("headerRowCellStyle", &c.header_row_cell_style),
                    ("dataCellStyle", &c.data_cell_style),
                    ("totalsRowCellStyle", &c.totals_row_cell_style),
                ],
                cell_styles,
            );
        }
        let calc = col.and_then(|c| c.formula.as_ref()).filter(|f| !f.is_empty());
        let custom = if totals == TotalsFn::Custom { col.and_then(|c| c.totals_label.as_ref()) } else { None };
        let xml = col.and_then(|c| c.xml.as_ref());
        if calc.is_none() && custom.is_none() && xml.is_none() {
            s.push_str("/>");
            continue;
        }
        s.push('>');
        if let Some(f) = calc {
            let _ = write!(s, "<calculatedColumnFormula>{}</calculatedColumnFormula>", esc(&text_to_file(f)));
        }
        if let Some(f) = custom {
            let _ = write!(s, "<totalsRowFormula>{}</totalsRowFormula>", esc(&text_to_file(f)));
        }
        if let Some(x) = xml {
            let _ = write!(s, "<xmlColumnPr mapId=\"{}\" xpath=\"{}\"", x.map_id, esc_attr(&x.xpath));
            if x.denormalized {
                s.push_str(" denormalized=\"1\"");
            }
            let _ = write!(s, " xmlDataType=\"{}\"/>", esc_attr(&x.data_type));
        }
        s.push_str("</tableColumn>");
    }
    s.push_str("</tableColumns>");
    let style = if t.style.is_empty() { "TableStyleMedium2" } else { &t.style };
    let _ = write!(
        s,
        "<tableStyleInfo name=\"{}\" showFirstColumn=\"{}\" showLastColumn=\"{}\" showRowStripes=\"{}\" showColumnStripes=\"{}\"/>",
        esc_attr(style),
        t.first_col as u8,
        t.last_col as u8,
        t.banded_rows as u8,
        t.banded_cols as u8
    );
    write_table_alt_text(&mut s, t);
    s.push_str("</table>");
    s
}

/// Appends the accessibility extension as the table's last child.
fn write_table_alt_text(s: &mut String, t: &Table) {
    if t.alt_text.is_some() || t.alt_text_summary.is_some() {
        s.push_str(concat!(
            "<extLst><ext uri=\"{504A1905-F514-4f6f-8877-14C23A59335A}\" ",
            "xmlns:x14=\"http://schemas.microsoft.com/office/spreadsheetml/2009/9/main\"><x14:table"
        ));
        // CT_Table limits are in characters; cutting bytes could split a UTF-8 character.
        for (attr, value, limit) in [("altText", &t.alt_text, 25_000), ("altTextSummary", &t.alt_text_summary, 50_000)] {
            if let Some(value) = value {
                let text: String = value.chars().take(limit).collect();
                let _ = write!(s, " {attr}=\"{}\"", esc_attr(&text));
            }
        }
        s.push_str("/></ext></extLst>");
    }
}

/// Ids of the threaded comments of sheet `si`: the thread's id, then one per reply. GUID-shaped
/// and deterministic; they only need to be unique within the file.
pub(super) fn thread_ids(sheet: &Sheet, si: usize) -> BTreeMap<CellRef, Vec<String>> {
    let mut seq: u64 = 0;
    let mut ids = BTreeMap::new();
    for (cell, c) in sheet.comments.iter().filter(|(_, c)| c.threaded) {
        let v: Vec<String> = (0..=c.replies.len())
            .map(|_| {
                seq += 1;
                format!("{{{:08X}-0000-4000-8001-{:012X}}}", si as u64 & 0xFFFF_FFFF, seq & 0xFFFF_FFFF_FFFF)
            })
            .collect();
        ids.insert(*cell, v);
    }
    ids
}

pub(super) fn comments_xml(sheet: &Sheet, ids: &BTreeMap<CellRef, Vec<String>>) -> String {
    // A threaded comment's legacy note is authored by `tc={thread id}`.
    let author_of = |cell: &CellRef, c: &gridcraft_model::Comment| match ids.get(cell).and_then(|v| v.first()) {
        Some(id) => format!("tc={id}"),
        None => c.author.clone(),
    };
    let mut authors: Vec<String> = vec![];
    for (cell, c) in &sheet.comments {
        let a = author_of(cell, c);
        if !authors.contains(&a) {
            authors.push(a);
        }
    }
    let mut s = if ids.is_empty() {
        format!("{XML_DECL}<comments xmlns=\"{NS_MAIN}\"><authors>")
    } else {
        format!(
            "{XML_DECL}<comments xmlns=\"{NS_MAIN}\" xmlns:mc=\"http://schemas.openxmlformats.org/markup-compatibility/2006\" mc:Ignorable=\"xr\" xmlns:xr=\"http://schemas.microsoft.com/office/spreadsheetml/2014/revision\"><authors>"
        )
    };
    for a in &authors {
        let _ = write!(s, "<author>{}</author>", esc(a));
    }
    s.push_str("</authors><commentList>");
    for (cell, c) in &sheet.comments {
        let a = author_of(cell, c);
        let aid = authors.iter().position(|x| *x == a).unwrap_or(0);
        let mut text = c.text.clone();
        // Threaded replies are kept as text lines.
        for (who, reply) in &c.replies {
            let _ = write!(text, "\n{who}: {reply}");
        }
        let link = match ids.get(cell).and_then(|v| v.first()) {
            Some(id) => format!(" shapeId=\"0\" xr:uid=\"{id}\""),
            None => String::new(),
        };
        let _ = write!(s, "<comment ref=\"{}\" authorId=\"{aid}\"{link}><text>", cell.a1());
        match c.note_runs.as_ref().filter(|nr| c.replies.is_empty() && nr.text == c.text && !nr.runs.is_empty()) {
            Some(nr) => {
                for run in &nr.runs {
                    s.push_str("<r>");
                    write_run_props(&mut s, &run.props);
                    s.push_str(&crate::xml::t_el(&run.text));
                    s.push_str("</r>");
                }
            }
            None => {
                let _ = write!(s, "<r>{}</r>", crate::xml::t_el(&text));
            }
        }
        s.push_str("</text></comment>");
    }
    s.push_str("</commentList></comments>");
    s
}

/// A note run's `<rPr>` with the kept properties in the schema order of `CT_RPrElt`
/// (ECMA-376 Part 1 §18.4.7); nothing when the run has none.
fn write_run_props(s: &mut String, props: &[(String, Vec<(String, String)>)]) {
    if props.is_empty() {
        return;
    }
    s.push_str("<rPr>");
    for (name, keys) in crate::sheet_read::NOTE_RUN_PROPS {
        let Some((_, attrs)) = props.iter().find(|(n, _)| n == name) else { continue };
        let _ = write!(s, "<{name}");
        for k in *keys {
            if let Some((_, v)) = attrs.iter().find(|(a, _)| a == k) {
                let _ = write!(s, " {k}=\"{}\"", esc(v));
            }
        }
        s.push_str("/>");
    }
    s.push_str("</rPr>");
}

/// `2024-05-01T09:30:00` with optional fraction and zone: what `dT` (xsd:dateTime) accepts.
/// Anything else is left out rather than written into the file.
fn iso_datetime(d: &str) -> bool {
    let b = d.as_bytes();
    let digits = |r: std::ops::Range<usize>| b.get(r).is_some_and(|s| s.iter().all(u8::is_ascii_digit));
    d.len() <= 40
        && digits(0..4)
        && b.get(4) == Some(&b'-')
        && digits(5..7)
        && b.get(7) == Some(&b'-')
        && digits(8..10)
        && b.get(10) == Some(&b'T')
        && digits(11..13)
        && b.get(13) == Some(&b':')
        && digits(14..16)
        && b.get(16) == Some(&b':')
        && digits(17..19)
        && b.get(19..).is_some_and(|rest| rest.iter().all(|c| c.is_ascii_digit() || b".:+-Z".contains(c)))
}

/// `xl/threadedComments/threadedCommentN.xml`: each thread, then its replies (`parentId`).
pub(super) fn threaded_xml(sheet: &Sheet, ids: &BTreeMap<CellRef, Vec<String>>, persons: &mut Vec<String>) -> String {
    let mut person = |name: &str| {
        let i = persons.iter().position(|p| p == name).unwrap_or_else(|| {
            persons.push(name.to_string());
            persons.len() - 1
        });
        crate::write::person_guid(i)
    };
    let mut s = format!("{XML_DECL}<ThreadedComments xmlns=\"{NS_THREADED}\" xmlns:x=\"{NS_MAIN}\">");
    for (cell, id) in ids {
        let Some(c) = sheet.comments.get(cell) else { continue };
        let entries = std::iter::once((&c.author, &c.text)).chain(c.replies.iter().map(|(a, t)| (a, t)));
        for (k, ((author, text), own)) in entries.zip(id).enumerate() {
            let date = match c.dates.get(k).filter(|d| iso_datetime(d)) {
                Some(d) => format!(" dT=\"{}\"", esc_attr(d)),
                None => String::new(),
            };
            let tail = match (k, id.first()) {
                (0, _) if c.resolved => " done=\"1\"".to_string(),
                (0, _) | (_, None) => String::new(),
                (_, Some(parent)) => format!(" parentId=\"{parent}\""),
            };
            let _ = write!(
                s,
                "<threadedComment ref=\"{}\"{date} personId=\"{}\" id=\"{own}\"{tail}><text>{}</text></threadedComment>",
                cell.a1(),
                person(author),
                esc(text)
            );
        }
    }
    s.push_str("</ThreadedComments>");
    s
}

/// A protection password hash as attributes, each name preceded by `prefix` (see
/// [`crate::sheet_read::read_password`]).
pub(crate) fn password_attrs(h: &gridcraft_model::PasswordHash, prefix: &str) -> String {
    let name = |base: &str| crate::sheet_read::password_attr(prefix, base);
    // A SHA-256 digest alone (OpenDocument's form) has no Excel form: the protection is kept
    // without its password. A password set in GridCraft writes its Excel form.
    let Some(h) = h.excel() else { return String::new() };
    match h {
        gridcraft_model::PasswordHash::Sha256Digest(_) | gridcraft_model::PasswordHash::Both { .. } => String::new(),
        gridcraft_model::PasswordHash::Legacy(h) => format!(" {}=\"{h:04X}\"", name("password")),
        gridcraft_model::PasswordHash::Iterated { algorithm, hash, salt, spin_count } => format!(
            " {}=\"{}\" {}=\"{}\" {}=\"{}\" {}=\"{spin_count}\"",
            name("algorithmName"),
            esc_attr(algorithm),
            name("hashValue"),
            esc_attr(hash),
            name("saltValue"),
            esc_attr(salt),
            name("spinCount")
        ),
    }
}

/// Allow Edit Ranges: `<protectedRanges>` (after `sheetProtection`).
pub(super) fn protected_ranges_xml(sheet: &Sheet) -> String {
    let mut s = String::new();
    for r in sheet.edit_ranges.iter().filter(|r| !r.ranges.is_empty()) {
        let sqref: Vec<String> = r.ranges.iter().map(|x| x.a1()).collect();
        let _ = write!(s, "<protectedRange name=\"{}\" sqref=\"{}\"", esc_attr(cut_utf16(&r.title, 255)), sqref.join(" "));
        if let Some(h) = &r.password {
            s.push_str(&password_attrs(h, ""));
        }
        if let Some(sd) = &r.security_descriptor {
            let _ = write!(s, " securityDescriptor=\"{}\"", esc_attr(sd));
        }
        s.push_str("/>");
    }
    if s.is_empty() { s } else { format!("<protectedRanges>{s}</protectedRanges>") }
}

/// The longest scenario name, comment or input value Excel accepts, in characters.
const SCENARIO_TEXT_MAX: usize = 255;
/// The longest scenario author Excel accepts, in characters.
const SCENARIO_USER_MAX: usize = 54;
/// The most changing cells one scenario may have (Scenario Manager's limit).
const SCENARIO_CELLS_MAX: usize = 32;

/// `s` cut to at most `max` characters (whole characters, so no surrogate pair is split).
fn cut_chars(s: &str, max: usize) -> &str {
    match s.char_indices().nth(max) {
        Some((i, _)) => &s[..i],
        None => s,
    }
}

/// `s` cut to at most `max` UTF-16 code units, without splitting a surrogate pair (a character
/// that would straddle the limit is dropped whole).
fn cut_utf16(s: &str, max: usize) -> &str {
    let mut units = 0usize;
    for (i, ch) in s.char_indices() {
        units += ch.len_utf16();
        if units > max {
            return &s[..i];
        }
    }
    s
}

/// What-If scenarios: `<scenarios>` (after `protectedRanges`), within Excel's limits. A scenario
/// without input cells is skipped, and `current` / `show` are written only while they still name a
/// written scenario.
pub(super) fn scenarios_xml(sheet: &Sheet) -> String {
    let Some(sc) = &sheet.scenarios else { return String::new() };
    let mut body = String::new();
    // Old index -> new index of each written scenario.
    let mut kept: Vec<Option<u32>> = Vec::with_capacity(sc.list.len());
    let mut written = 0u32;
    for d in &sc.list {
        let cells = &d.cells[..d.cells.len().min(SCENARIO_CELLS_MAX)];
        if cells.is_empty() {
            kept.push(None);
            continue;
        }
        kept.push(Some(written));
        written += 1;
        let _ = write!(body, "<scenario name=\"{}\"", esc_attr(cut_chars(&d.name, SCENARIO_TEXT_MAX)));
        if d.locked {
            body.push_str(" locked=\"1\"");
        }
        if d.hidden {
            body.push_str(" hidden=\"1\"");
        }
        let _ = write!(body, " count=\"{}\"", cells.len());
        if let Some(u) = d.user.as_deref().filter(|u| !u.is_empty()) {
            let _ = write!(body, " user=\"{}\"", esc_attr(cut_chars(u, SCENARIO_USER_MAX)));
        }
        if let Some(c) = &d.comment {
            let _ = write!(body, " comment=\"{}\"", esc_attr(cut_chars(c, SCENARIO_TEXT_MAX)));
        }
        body.push('>');
        for c in cells {
            let _ = write!(body, "<inputCells r=\"{}\"", esc_attr(&c.r));
            if c.deleted {
                body.push_str(" deleted=\"1\"");
            }
            if c.undone {
                body.push_str(" undone=\"1\"");
            }
            let _ = write!(body, " val=\"{}\"", esc_attr(cut_chars(&c.val, SCENARIO_TEXT_MAX)));
            if let Some(n) = c.num_fmt_id {
                let _ = write!(body, " numFmtId=\"{n}\"");
            }
            body.push_str("/>");
        }
        body.push_str("</scenario>");
    }
    if written == 0 {
        return String::new();
    }
    // An index past the list, or at a skipped scenario, is dropped.
    let index = |i: Option<u32>| i.and_then(|i| usize::try_from(i).ok()).and_then(|i| kept.get(i).copied().flatten());
    let mut s = String::from("<scenarios");
    if let Some(i) = index(sc.current) {
        let _ = write!(s, " current=\"{i}\"");
    }
    if let Some(i) = index(sc.show) {
        let _ = write!(s, " show=\"{i}\"");
    }
    if let Some(r) = sc.sqref.as_deref().filter(|r| !r.trim().is_empty()) {
        let _ = write!(s, " sqref=\"{}\"", esc_attr(r));
    }
    let _ = write!(s, ">{body}</scenarios>");
    s
}

/// A note box's `<x:Anchor>` text and its width and height in points: the box read from the file
/// or [`DEFAULT_NOTE_BOX`], its corners moved with the note's `cell` and kept on the sheet.
fn note_anchor(cell: CellRef, b: Option<&NoteBox>) -> (String, (f64, f64)) {
    let b = b.unwrap_or(&DEFAULT_NOTE_BOX);
    let at = |base: u32, d: i64, max: u32| (i64::from(base) + d).clamp(0, i64::from(max) - 1);
    let corner = |k: &NoteCorner| format!("{}, {}, {}, {}", at(cell.col, k.col, MAX_COLS), k.col_px, at(cell.row, k.row, MAX_ROWS), k.row_px);
    (format!("{}, {}", corner(&b.from), corner(&b.to)), b.size_pt.unwrap_or(DEFAULT_NOTE_SIZE_PT))
}

/// A note's `<v:fill>`: its picture fill's kept settings and the image relationship `rid`, or the
/// default plain fill.
fn note_fill(c: &gridcraft_model::Comment, rid: Option<&String>) -> String {
    let (Some(f), Some(rid)) = (&c.picture_fill, rid) else { return "<v:fill color2=\"#ffffe1\"/>".to_string() };
    let mut s = format!("<v:fill o:relid=\"{}\"", esc_attr(rid));
    for (k, name) in crate::sheet_read::NOTE_FILL_ATTRS {
        if let Some((_, v)) = f.attrs.iter().find(|(a, _)| a == k) {
            let _ = write!(s, " {name}=\"{}\"", esc_attr(v));
        }
    }
    s.push_str("/>");
    s
}

/// A note shape's colour and outline attributes (the fill colour defaults to the usual note
/// yellow).
fn note_shape_attrs(n: &gridcraft_model::NoteShape) -> String {
    let mut s = format!("fillcolor=\"{}\"", esc_attr(n.fill_color.as_deref().unwrap_or("#ffffe1")));
    if let Some(c) = &n.stroke_color {
        let _ = write!(s, " strokecolor=\"{}\"", esc_attr(c));
    }
    if let Some(w) = n.stroke_weight_pt {
        let _ = write!(s, " strokeweight=\"{}pt\"", num(w));
    }
    for (k, v) in [("filled", n.filled), ("stroked", n.stroked)] {
        if let Some(on) = v {
            let _ = write!(s, " {k}=\"{}\"", if on { "t" } else { "f" });
        }
    }
    s
}

/// A note's `<x:MoveWithCells/>` and `<x:SizeWithCells/>` flags, each written only when on. Each
/// present element means the box does *not* move (or size) with its cells, Excel's default note.
fn note_placement(n: &gridcraft_model::NoteShape) -> &'static str {
    match (n.fixed_position, n.fixed_size) {
        (true, true) => "<x:MoveWithCells/><x:SizeWithCells/>",
        (true, false) => "<x:MoveWithCells/>",
        (false, true) => "<x:SizeWithCells/>",
        (false, false) => "",
    }
}

/// Legacy VML shapes Excel uses to display notes (numbered from `base + 1`), followed by the
/// form control shapes `controls`. `idmap` lists the shape blocks the drawing uses; `fills` gives
/// the image relationship id of each note filled with a picture.
pub(super) fn vml_xml(sheet: &Sheet, idmap: &str, base: u64, controls: &str, fills: &HashMap<CellRef, String>) -> String {
    let mut s = format!(
        "<xml xmlns:v=\"urn:schemas-microsoft-com:vml\" xmlns:o=\"urn:schemas-microsoft-com:office:office\" xmlns:x=\"urn:schemas-microsoft-com:office:excel\"><o:shapelayout v:ext=\"edit\"><o:idmap v:ext=\"edit\" data=\"{idmap}\"/></o:shapelayout><v:shapetype id=\"_x0000_t202\" coordsize=\"21600,21600\" o:spt=\"202\" path=\"m,l,21600r21600,l21600,xe\"><v:stroke joinstyle=\"miter\"/><v:path gradientshapeok=\"t\" o:connecttype=\"rect\"/></v:shapetype>"
    );
    for (i, (cell, c)) in sheet.comments.iter().enumerate() {
        let id = base + 1 + i as u64;
        let vis = if c.visible { "visible" } else { "hidden" };
        let (anchor, (w, h)) = note_anchor(*cell, c.note_box.as_ref());
        let shape = c.note_shape.as_ref().unwrap_or(&gridcraft_model::NoteShape::DEFAULT);
        let _ = write!(
            s,
            "<v:shape id=\"_x0000_s{id}\" type=\"#_x0000_t202\" style=\"position:absolute;margin-left:59.25pt;margin-top:1.5pt;width:{}pt;height:{}pt;z-index:{};visibility:{vis}\" {} o:insetmode=\"auto\">{}<v:shadow on=\"t\" color=\"black\" obscured=\"t\"/><v:path o:connecttype=\"none\"/><v:textbox style=\"mso-direction-alt:auto\"><div style=\"text-align:left\"></div></v:textbox><x:ClientData ObjectType=\"Note\">{}<x:Anchor>{anchor}</x:Anchor><x:AutoFill>False</x:AutoFill><x:Row>{}</x:Row><x:Column>{}</x:Column>{}</x:ClientData></v:shape>",
            num(w),
            num(h),
            i + 1,
            note_shape_attrs(shape),
            note_fill(c, fills.get(cell)),
            note_placement(shape),
            cell.row,
            cell.col,
            if c.visible { "<x:Visible/>" } else { "" }
        );
    }
    s.push_str(controls);
    s.push_str("</xml>");
    s
}

#[cfg(test)]
mod tests {
    use gridcraft_model::TableColumn;

    use super::*;

    #[test]
    fn repeated_headers_are_renamed_without_retrying_suffixes() {
        let col = |n: &str| TableColumn {
            query_field_id: None,
            name: n.into(),
            totals: TotalsFn::None,
            totals_label: None,
            formula: None,
            unique_name: None,
            xml: None,
            header_row_dxf: None,
            data_dxf: None,
            totals_row_dxf: None,
            header_row_cell_style: None,
            data_cell_style: None,
            totals_row_cell_style: None,
        };
        let mut columns: Vec<TableColumn> = (0..10_000).map(|_| col("Total")).collect();
        columns[1] = col("total3");
        let t = Table {
            alt_text: None,
            alt_text_summary: None,
            query_table: None,
            id: 1,
            name: "T".into(),
            range: RangeRef::parse("A1:NTP2").unwrap(),
            header_row: true,
            totals_row: false,
            columns,
            style: String::new(),
            banded_rows: false,
            banded_cols: false,
            first_col: false,
            last_col: false,
            filter_button: false,
            filter: vec![],
            table_type: None,
            connection_id: None,
            header_row_dxf: None,
            data_dxf: None,
            totals_row_dxf: None,
            header_row_cell_style: None,
            data_cell_style: None,
            totals_row_cell_style: None,
            header_row_border_dxf: None,
            table_border_dxf: None,
            totals_row_border_dxf: None,
            sort: None,
            comment: None,
            insert_row: None,
            insert_row_shift: None,
            published: None,
        };
        let names = table_columns(&t);
        assert_eq!(names.len(), 10_000);
        assert_eq!(&names[..4], ["Total", "total3", "Total2", "Total4"]);
        assert_eq!(names.iter().map(|n| n.to_lowercase()).collect::<HashSet<_>>().len(), 10_000);
    }
}
