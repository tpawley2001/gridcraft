use quick_xml::Reader;
use quick_xml::events::Event;

use super::{
    AutoFilter, CellRef, Comment, Ctx, El, FilterCriterion, HashMap, Hyperlink, LinkBudget, MAX_COLS, MAX_HYPERLINK_BYTES, MAX_HYPERLINK_CELLS,
    MAX_HYPERLINK_TARGET, MAX_ROWS, MAX_TOOLTIP_CHARS, NoteBox, NoteCorner, RangeRef, Rel, Sheet, Table, TableColumn, TotalsFn, XmlColumnPr,
    from_file, truncate_chars, xml,
};
use crate::write::NS_MAIN;
use gridcraft_model::{Color, DateGroup, DateGrouping, NotePictureFill, NoteRun, NoteRuns, NoteShape};

/// `rels` maps relationship ids to relationships (the first of duplicate ids). `budget` counts the
/// cells and bytes this sheet's hyperlinks have copied so far, across `<hyperlinks>` blocks.
pub(super) fn read_hyperlinks(cx: &mut Ctx<'_>, name: &str, e: &El, rels: &HashMap<&str, &Rel>, sheet: &mut Sheet, budget: &mut LinkBudget) {
    for h in e.kids("hyperlink") {
        let Some(range) = h.attr("ref").and_then(RangeRef::parse) else { continue };
        let rel_target = h.attr("id").and_then(|id| rels.get(id)).map(|r| r.target.as_str()).unwrap_or("");
        let location = h.attr("location").filter(|l| !l.is_empty());
        // Each covered cell gets its own copy of the link: refuse oversized targets before copying.
        if rel_target.len().saturating_add(location.map_or(0, str::len)) > MAX_HYPERLINK_TARGET {
            cx.warn(format!("sheet \"{name}\": hyperlinks longer than {MAX_HYPERLINK_TARGET} characters were dropped"));
            continue;
        }
        let mut target = rel_target.to_string();
        // A relationship is a file or web page; a bare `location` is a place in this workbook.
        let external = !target.is_empty();
        if let Some(loc) = location {
            if target.is_empty() {
                target = loc.trim_start_matches('#').to_string();
            } else {
                target = format!("{target}#{loc}");
            }
        }
        if target.is_empty() {
            continue;
        }
        let tooltip = h.attr("tooltip").map(|t| truncate_chars(t, MAX_TOOLTIP_CHARS));
        // The stored display string (Excel's "Text to display"), kept as written for the next save.
        // A link inside the workbook whose display is its location is written that way anyway.
        let display = h.attr("display").filter(|d| !d.is_empty() && (external || *d != target)).map(|d| truncate_chars(d, MAX_HYPERLINK_TARGET));
        let link_bytes = (target.len() + tooltip.as_ref().map_or(0, String::len) + display.as_ref().map_or(0, String::len)) as u64;
        let link = Hyperlink { target, tooltip, external, display };
        for c in range.iter() {
            if budget.cells >= MAX_HYPERLINK_CELLS {
                cx.warn(format!("sheet \"{name}\": hyperlinks past the first {MAX_HYPERLINK_CELLS} cells were dropped"));
                return;
            }
            if budget.bytes.saturating_add(link_bytes) > MAX_HYPERLINK_BYTES {
                cx.warn(format!("sheet \"{name}\": hyperlink targets past {MAX_HYPERLINK_BYTES} bytes were dropped"));
                return;
            }
            budget.cells += 1;
            budget.bytes += link_bytes;
            sheet.hyperlinks.insert(c, link.clone());
        }
    }
}

fn filter_op(s: Option<&str>) -> &'static str {
    match s.unwrap_or("equal") {
        "lessThan" => "<",
        "lessThanOrEqual" => "<=",
        "notEqual" => "<>",
        "greaterThanOrEqual" => ">=",
        "greaterThan" => ">",
        _ => "=",
    }
}

/// Whether every column of a table's AutoFilter has `hiddenButton="1"` (or `showButton="0"`):
/// that is how a table whose Filter Button is off is written. One visible column brings the
/// dropdowns back.
fn autofilter_buttons_hidden(e: &El, width: u32) -> bool {
    let mut seen = std::collections::HashSet::new();
    for fc in e.kids("filterColumn") {
        let Some(col) = fc.attr_u32("colId") else { return false };
        let hidden = fc.flag("hiddenButton", false) || !fc.flag("showButton", true);
        if col >= width || !hidden {
            return false;
        }
        seen.insert(col);
    }
    !seen.is_empty() && seen.len() as u32 == width
}

/// `ST_DynamicFilterType` values (ECMA-376 Part 1 §18.18.26) other than `null` and above/below average.
const DYNAMIC_DATE_TYPES: &[&str] = &[
    "tomorrow",
    "today",
    "yesterday",
    "nextWeek",
    "thisWeek",
    "lastWeek",
    "nextMonth",
    "thisMonth",
    "lastMonth",
    "nextQuarter",
    "thisQuarter",
    "lastQuarter",
    "nextYear",
    "thisYear",
    "lastYear",
    "yearToDate",
    "Q1",
    "Q2",
    "Q3",
    "Q4",
    "M1",
    "M2",
    "M3",
    "M4",
    "M5",
    "M6",
    "M7",
    "M8",
    "M9",
    "M10",
    "M11",
    "M12",
];

/// A `dateGroupItem` (§18.3.2.4); `None` when the year or grouping is missing or a field is not a number.
fn date_group_item(x: &El) -> Option<DateGroup> {
    let grouping = match x.attr("dateTimeGrouping")? {
        "year" => DateGrouping::Year,
        "month" => DateGrouping::Month,
        "day" => DateGrouping::Day,
        "hour" => DateGrouping::Hour,
        "minute" => DateGrouping::Minute,
        "second" => DateGrouping::Second,
        _ => return None,
    };
    let part = |k: &str| -> Option<Option<u8>> {
        match x.attr(k) {
            None => Some(None),
            Some(v) => v.trim().parse::<u8>().ok().map(Some),
        }
    };
    Some(DateGroup {
        year: x.attr("year")?.trim().parse().ok()?,
        month: part("month")?,
        day: part("day")?,
        hour: part("hour")?,
        minute: part("minute")?,
        second: part("second")?,
        grouping,
    })
}

const GC_FILTER_EXT_URI: &str = "{D7C4E9A1-2943-4B8E-9A11-6F8B2C4D5E01}";

/// Parses an `<autoFilter>` element into model criteria, restoring any GridCraft checklist identity extension.
pub fn read_autofilter(cx: &mut Ctx<'_>, e: &El) -> Option<AutoFilter> {
    let range = e.attr("ref").and_then(RangeRef::parse)?;
    let mut ext_identities: std::collections::HashMap<u32, Vec<String>> = std::collections::HashMap::new();
    for col_el in e
        .kids("extLst")
        .flat_map(|ext_lst| ext_lst.kids("ext"))
        .filter(|ext| ext.attr("uri") == Some(GC_FILTER_EXT_URI))
        .filter_map(|ext| ext.child("identities"))
        .flat_map(|ids| ids.kids("col"))
    {
        if let Some(col_id) = col_el.attr_u32("colId") {
            let ids: Vec<String> = col_el.kids("i").filter_map(|item| item.attr("v")).map(str::to_string).collect();
            if !ids.is_empty() {
                ext_identities.insert(col_id, ids);
            }
        }
    }
    let mut criteria = vec![];
    let mut hidden_buttons = vec![];
    for fc in e.kids("filterColumn") {
        let Some(col) = fc.attr_u32("colId") else { continue };
        // A column past the range has no arrow to hide.
        if fc.flag("hiddenButton", false) && col < range.width() {
            hidden_buttons.push(col);
        }
        if let Some(mut crit) = filter_criterion(cx, fc) {
            if let FilterCriterion::Values { identities, .. } = &mut crit {
                *identities = ext_identities.remove(&col).unwrap_or_default();
            }
            criteria.push((col, crit));
        }
    }
    hidden_buttons.sort_unstable();
    hidden_buttons.dedup();
    Some(AutoFilter { range, criteria, hidden_buttons })
}

/// The criterion of one `<filterColumn>`, if it has a supported one.
fn filter_criterion(cx: &mut Ctx<'_>, fc: &El) -> Option<FilterCriterion> {
    let crit = if let Some(f) = fc.child("filters") {
        let values = f.kids("filter").filter_map(|x| x.attr("val")).map(str::to_string).collect();
        let blanks = f.flag("blank", false);
        let items: Vec<&El> = f.kids("dateGroupItem").collect();
        if items.is_empty() {
            FilterCriterion::Values { values, blanks, identities: vec![] }
        } else {
            let groups: Vec<DateGroup> = items.into_iter().filter_map(date_group_item).collect();
            if groups.len() < f.kids("dateGroupItem").count() {
                cx.warn("AutoFilter date-group items with a missing or invalid year, date part or grouping were skipped");
            }
            FilterCriterion::DateGroups { values, blanks, groups }
        }
    } else if let Some(cf) = fc.child("customFilters") {
        let mut it = cf.kids("customFilter").map(|c| (filter_op(c.attr("operator")).to_string(), c.attr("val").unwrap_or("").to_string()));
        let a = it.next()?;
        FilterCriterion::Custom { a, b: it.next(), and: cf.flag("and", false) }
    } else if let Some(t) = fc.child("top10") {
        FilterCriterion::Top10 {
            bottom: !t.flag("top", true),
            percent: t.flag("percent", false),
            count: t.attr_f64("val").unwrap_or(10.0).clamp(0.0, 1e9) as u32,
        }
    } else if let Some(d) = fc.child("dynamicFilter") {
        match d.attr("type") {
            Some("aboveAverage") => FilterCriterion::AboveAverage(true),
            Some("belowAverage") => FilterCriterion::AboveAverage(false),
            Some(kind) if DYNAMIC_DATE_TYPES.contains(&kind) => FilterCriterion::DynamicDate {
                kind: kind.to_string(),
                val: d.attr_f64("val").filter(|v| v.is_finite()),
                max_val: d.attr_f64("maxVal").filter(|v| v.is_finite()),
                val_iso: d.attr("valIso").map(str::to_string),
                max_val_iso: d.attr("maxValIso").map(str::to_string),
            },
            _ => {
                cx.warn("date filters in AutoFilters are not supported");
                return None;
            }
        }
    } else if let Some(c) = fc.child("colorFilter") {
        let dxf = c.attr_u32("dxfId").and_then(|i| cx.dxfs.get(i as usize))?;
        if c.flag("cellColor", true) {
            FilterCriterion::FillColor(dxf.fill.fg)
        } else {
            // Excel keeps a font-color criterion's color in the dxf fill, like a cell-color one;
            // other writers (and older files of ours) put it in the dxf font.
            FilterCriterion::FontColor(if dxf.fill.fg != Color::Auto { dxf.fill.fg } else { dxf.font.color })
        }
    } else {
        let i = fc.child("iconFilter")?;
        FilterCriterion::Icon { set: i.attr("iconSet")?.to_string(), id: i.attr_u32("iconId") }
    };
    Some(crit)
}

/// Longest table `comment` Excel accepts, in characters.
pub(crate) const TABLE_COMMENT_MAX: usize = 32767;

pub fn read_table(cx: &mut Ctx<'_>, x: &El) -> Option<Table> {
    let range = x.attr("ref").and_then(RangeRef::parse)?;
    let name = x.attr("displayName").or_else(|| x.attr("name")).unwrap_or("Table").to_string();
    let header_row = x.attr_u32("headerRowCount").unwrap_or(1) > 0;
    let totals_row = x.attr_u32("totalsRowCount").unwrap_or(0) > 0;
    let columns = x
        .child("tableColumns")
        .map(|tc| {
            tc.kids("tableColumn")
                .map(|c| {
                    let totals = match c.attr("totalsRowFunction").unwrap_or("none") {
                        "average" => TotalsFn::Average,
                        "count" => TotalsFn::Count,
                        "countNums" => TotalsFn::CountNums,
                        "max" => TotalsFn::Max,
                        "min" => TotalsFn::Min,
                        "sum" => TotalsFn::Sum,
                        "stdDev" => TotalsFn::StdDev,
                        "var" => TotalsFn::Var,
                        "custom" => TotalsFn::Custom,
                        _ => TotalsFn::None,
                    };
                    let totals_label = if totals == TotalsFn::Custom {
                        c.child("totalsRowFormula").map(|f| from_file(f.text.trim()))
                    } else {
                        c.attr("totalsRowLabel").map(str::to_string)
                    };
                    TableColumn {
                        name: xml::decode_xstring(c.attr("name").unwrap_or("")),
                        totals,
                        totals_label,
                        formula: c.child("calculatedColumnFormula").map(|f| from_file(f.text.trim())),
                        unique_name: c.attr("uniqueName").map(str::to_string),
                        query_field_id: c.attr_u32("queryTableFieldId"),
                        xml: c.child("xmlColumnPr").and_then(|x| {
                            Some(XmlColumnPr {
                                map_id: x.attr_u32("mapId")?,
                                xpath: x.attr("xpath")?.to_string(),
                                data_type: x.attr("xmlDataType").unwrap_or("string").to_string(),
                                denormalized: x.flag("denormalized", false),
                            })
                        }),
                        header_row_dxf: table_dxf(cx, c, "headerRowDxfId"),
                        data_dxf: table_dxf(cx, c, "dataDxfId"),
                        totals_row_dxf: table_dxf(cx, c, "totalsRowDxfId"),
                        header_row_cell_style: table_cell_style(c, "headerRowCellStyle"),
                        data_cell_style: table_cell_style(c, "dataCellStyle"),
                        totals_row_cell_style: table_cell_style(c, "totalsRowCellStyle"),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let alt = x.child("extLst").and_then(|list| {
        list.kids("ext")
            .find(|ext| ext.attr("uri").is_some_and(|uri| uri.eq_ignore_ascii_case("{504A1905-F514-4f6f-8877-14C23A59335A}")))
            .and_then(|ext| ext.child("table"))
    });
    let si = x.child("tableStyleInfo");
    // A query table's definition hangs off the table part: `read_query_table` attaches it.
    let xml_table = x.attr("tableType") == Some("xml");
    let af = x.child("autoFilter");
    Some(Table {
        alt_text: alt.and_then(|a| a.attr("altText")).filter(|v| !v.is_empty()).map(str::to_string),
        alt_text_summary: alt.and_then(|a| a.attr("altTextSummary")).filter(|v| !v.is_empty()).map(str::to_string),
        query_table: None,
        id: x.attr_u32("id").unwrap_or(0),
        name,
        range,
        header_row,
        totals_row,
        columns,
        style: si.and_then(|s| s.attr("name")).unwrap_or("").to_string(),
        banded_rows: si.is_some_and(|s| s.flag("showRowStripes", false)),
        banded_cols: si.is_some_and(|s| s.flag("showColumnStripes", false)),
        first_col: si.is_some_and(|s| s.flag("showFirstColumn", false)),
        last_col: si.is_some_and(|s| s.flag("showLastColumn", false)),
        // A table whose Filter Button is off still carries its AutoFilter (the criteria stay), with
        // every column's button hidden.
        filter_button: af.is_some_and(|e| !autofilter_buttons_hidden(e, range.width())),
        filter: af.and_then(|e| read_autofilter(cx, e)).map(|af| af.criteria).unwrap_or_default(),
        table_type: xml_table.then(|| "xml".to_string()),
        connection_id: x.attr_u32("connectionId").filter(|_| xml_table),
        header_row_dxf: table_dxf(cx, x, "headerRowDxfId"),
        data_dxf: table_dxf(cx, x, "dataDxfId"),
        totals_row_dxf: table_dxf(cx, x, "totalsRowDxfId"),
        header_row_cell_style: table_cell_style(x, "headerRowCellStyle"),
        data_cell_style: table_cell_style(x, "dataCellStyle"),
        totals_row_cell_style: table_cell_style(x, "totalsRowCellStyle"),
        header_row_border_dxf: table_dxf(cx, x, "headerRowBorderDxfId"),
        table_border_dxf: table_dxf(cx, x, "tableBorderDxfId"),
        totals_row_border_dxf: table_dxf(cx, x, "totalsRowBorderDxfId"),
        sort: crate::table_sort::read_table_sort(cx, x, range),
        // ST_Xstring limited to 32767 characters; a longer comment is dropped, not cut.
        comment: x.attr("comment").map(xml::decode_xstring).filter(|c| c.chars().count() <= TABLE_COMMENT_MAX),
        insert_row: x.attr_bool("insertRow"),
        insert_row_shift: x.attr_bool("insertRowShift"),
        published: x.attr_bool("published"),
    })
}

/// Longest cell style name Excel accepts.
const CELL_STYLE_NAME_MAX: usize = 255;

/// The named cell style a table or table column attribute names; empty or overlong reads as none.
fn table_cell_style(x: &El, attr: &str) -> Option<String> {
    x.attr(attr).map(xml::decode_xstring).filter(|n| !n.is_empty() && n.chars().count() <= CELL_STYLE_NAME_MAX)
}

/// The differential format a table or table column attribute points at; an index outside
/// `<dxfs>` is dropped.
fn table_dxf(cx: &Ctx<'_>, x: &El, attr: &str) -> Option<gridcraft_model::Style> {
    x.attr_u32(attr).and_then(|i| cx.dxfs.get(i as usize)).cloned()
}

/// Most bytes kept for one table's query table part.
const MAX_QUERY_TABLE: u64 = 1024 * 1024;

/// Keeps the query table part a table of type `queryTable` points to. Without the part the table
/// is written as a plain table, so a file that names none stays valid.
pub(super) fn read_query_table(cx: &mut Ctx<'_>, part: &str, x: &El, t: &mut Table) {
    if x.attr("tableType") != Some("queryTable") {
        return;
    }
    let target = match cx.pkg.rels(part) {
        Ok(rels) => rels.into_iter().find(|r| r.kind == "queryTable").map(|r| r.target),
        Err(_) => None,
    };
    let kept = target.and_then(|n| {
        let bytes = cx.pkg.read_limited(&n, MAX_QUERY_TABLE).ok().flatten()?;
        // Its own relationships (none in practice) would need to be kept with it.
        let own_rels = cx.pkg.rels(&n).ok().is_none_or(|r| !r.is_empty());
        let text = String::from_utf8(bytes).ok()?;
        (!own_rels && xml::parse(text.as_bytes()).is_ok() && is_query_table_root(&text)).then_some(text)
    });
    match kept {
        Some(text) => {
            t.query_table = Some(text);
            t.table_type = Some("queryTable".to_string());
            t.connection_id = x.attr_u32("connectionId");
        }
        None => cx.warn(format!("table \"{}\": its query table could not be kept; the table was kept as a plain table", t.name)),
    }
}

/// Whether a part's root is `queryTable` in the SpreadsheetML namespace. `El` drops namespaces, so
/// this reads the root start tag itself, for a default or a prefixed namespace binding.
fn is_query_table_root(text: &str) -> bool {
    let mut reader = Reader::from_reader(text.as_bytes());
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e) | Event::Empty(e)) => {
                let raw = e.name();
                let raw = raw.as_ref();
                let (prefix, local) = match raw.iter().position(|&b| b == b':') {
                    Some(i) => (&raw[..i], &raw[i + 1..]),
                    None => (&raw[..0], raw),
                };
                return local == b"queryTable"
                    && e.attributes().flatten().any(|a| {
                        let key = a.key.as_ref();
                        let bound = if prefix.is_empty() { key == b"xmlns" } else { key.strip_prefix(b"xmlns:") == Some(prefix) };
                        bound && a.value.as_ref() == NS_MAIN.as_bytes()
                    });
            }
            Ok(Event::Decl(_) | Event::Comment(_) | Event::PI(_) | Event::DocType(_)) => {}
            Ok(Event::Text(t)) if t.iter().all(u8::is_ascii_whitespace) => {}
            _ => return false,
        }
        buf.clear();
    }
}

pub(super) fn read_comments(x: &El, sheet: &mut Sheet) {
    let authors: Vec<String> = x.child("authors").map(|a| a.kids("author").map(|a| a.text.clone()).collect()).unwrap_or_default();
    let Some(list) = x.child("commentList") else { return };
    for c in list.kids("comment") {
        let Some(cell) = c.attr("ref").and_then(CellRef::parse) else { continue };
        let author = c.attr_u32("authorId").and_then(|i| authors.get(i as usize)).cloned().unwrap_or_default();
        let mut text = c.child("text").map(xml::rich_text).unwrap_or_default();
        // Excel starts a note with a bold "Author:" line.
        if !author.is_empty()
            && let Some(rest) = text.strip_prefix(&format!("{author}:"))
        {
            text = rest.strip_prefix('\n').unwrap_or(rest).to_string();
        }
        let note_runs = c.child("text").and_then(note_runs).map(|runs| NoteRuns { text: text.clone(), runs });
        sheet.comments.insert(
            cell,
            Comment {
                author,
                text,
                replies: vec![],
                threaded: false,
                resolved: false,
                visible: false,
                dates: vec![],
                note_box: None,
                picture_fill: None,
                note_shape: None,
                note_runs,
            },
        );
    }
}

/// Most runs one note keeps; a note with more is kept as plain text.
const MAX_NOTE_RUNS: usize = 4096;

/// The `<rPr>` children a note run keeps (`CT_RPrElt`, ECMA-376 Part 1 §18.4.7), with the
/// attributes each may carry.
pub(crate) const NOTE_RUN_PROPS: &[(&str, &[&str])] = &[
    ("rFont", &["val"]),
    ("charset", &["val"]),
    ("family", &["val"]),
    ("b", &["val"]),
    ("i", &["val"]),
    ("strike", &["val"]),
    ("outline", &["val"]),
    ("shadow", &["val"]),
    ("condense", &["val"]),
    ("extend", &["val"]),
    ("color", &["auto", "indexed", "rgb", "theme", "tint"]),
    ("sz", &["val"]),
    ("u", &["val"]),
    ("vertAlign", &["val"]),
    ("scheme", &["val"]),
];

/// A note's formatted runs (`<text>` = `CT_Rst`, §18.7.7): `None` unless at least one `<r>` has
/// an `<rPr>`. A leading bare `<t>` becomes an unformatted run; phonetic children are skipped.
fn note_runs(text: &El) -> Option<Vec<NoteRun>> {
    if !text.kids("r").any(|r| r.child("rPr").is_some()) {
        return None;
    }
    let mut runs = Vec::new();
    for c in &text.children {
        let run = match c.name.as_str() {
            "t" => NoteRun { text: xml::decode_xstring(&c.text), props: vec![] },
            "r" => {
                let raw: String = c.kids("t").map(|t| t.text.as_str()).collect();
                let props = c.child("rPr").map(run_props).unwrap_or_default();
                NoteRun { text: xml::decode_xstring(&raw), props }
            }
            _ => continue,
        };
        if runs.len() >= MAX_NOTE_RUNS {
            return None;
        }
        runs.push(run);
    }
    Some(runs)
}

/// The known properties of one `<rPr>`, first occurrence of each, with their known attributes.
fn run_props(rpr: &El) -> Vec<(String, Vec<(String, String)>)> {
    let mut out: Vec<(String, Vec<(String, String)>)> = Vec::new();
    for e in &rpr.children {
        let Some((name, keys)) = NOTE_RUN_PROPS.iter().find(|(n, _)| *n == e.name) else { continue };
        if out.iter().any(|(n, _)| n == name) {
            continue;
        }
        let attrs = keys.iter().filter_map(|k| Some((k.to_string(), e.attr(k)?.to_string()))).collect();
        out.push((name.to_string(), attrs));
    }
    out
}

/// Reads the notes' VML shapes: a shape carrying `<x:Visible/>` marks its note as shown, and its
/// `<x:Anchor>` and style size become the note's box, and a `<v:fill>` naming a picture
/// relationship (`o:relid`, resolved by `picture`) becomes its picture fill. Shapes may sit in
/// groups.
pub(crate) fn read_note_shapes(x: &El, sheet: &mut Sheet, depth: usize, picture: &mut NotePictures<'_, '_>) {
    if depth > xml::MAX_DEPTH {
        return;
    }
    for e in &x.children {
        if e.name != "shape" {
            read_note_shapes(e, sheet, depth + 1, picture);
            continue;
        }
        let Some(cd) = e.child("ClientData").filter(|cd| cd.attr("ObjectType") == Some("Note")) else { continue };
        let num = |k: &str| cd.child(k).and_then(|v| v.text.trim().parse::<u32>().ok());
        let (Some(row), Some(col)) = (num("Row"), num("Column")) else { continue };
        let cell = CellRef::new(row, col);
        let Some(c) = sheet.comments.get_mut(&cell) else { continue };
        if cd.child("Visible").is_some() && !c.threaded {
            c.visible = true;
        }
        if let Some(anchor) = cd.child("Anchor") {
            c.note_box = note_box(&anchor.text, e.attr("style").unwrap_or(""), cell).filter(|b| *b != crate::sheet_write::DEFAULT_NOTE_BOX);
        }
        if let Some(fill) = e.child("fill")
            && let Some((data, mime)) = fill.attr("relid").and_then(|id| picture.get(id))
        {
            let attrs = NOTE_FILL_ATTRS.iter().filter_map(|(k, _)| Some((k.to_string(), fill.attr(k)?.to_string()))).collect();
            c.picture_fill = Some(NotePictureFill { data, mime, attrs });
        }
        c.note_shape = Some(note_shape(e, cd)).filter(|s| *s != NoteShape::DEFAULT);
    }
}

/// A note shape's colours, outline and placement flags. Colours other than `#rgb`/`#rrggbb`
/// (optionally followed by a `[n]` palette index) and stroke weights other than `0..=1584pt` are
/// dropped. A present `<x:MoveWithCells>`/`<x:SizeWithCells>` means the box does *not* move/size
/// with its cells; a missing one means it does, and stays missing on save.
fn note_shape(e: &El, cd: &El) -> NoteShape {
    let flag = |k: &str| {
        cd.child(k).is_some_and(|f| {
            let t = f.text.trim();
            t.is_empty() || t.eq_ignore_ascii_case("true") || t == "1"
        })
    };
    let on_off = |k: &str| match e.attr(k)?.trim().to_ascii_lowercase().as_str() {
        "t" | "true" | "1" => Some(true),
        "f" | "false" | "0" => Some(false),
        _ => None,
    };
    let weight = e
        .attr("strokeweight")
        .and_then(|w| w.trim().strip_suffix("pt")?.trim().parse::<f64>().ok())
        .filter(|w| w.is_finite() && (0.0..=1584.0).contains(w));
    NoteShape {
        // The usual note yellow is what a note without a kept colour writes.
        fill_color: e.attr("fillcolor").and_then(vml_hex_color).filter(|c| c != "#ffffe1"),
        stroke_color: e.attr("strokecolor").and_then(vml_hex_color),
        stroke_weight_pt: weight,
        filled: on_off("filled"),
        stroked: on_off("stroked"),
        fixed_position: flag("MoveWithCells"),
        fixed_size: flag("SizeWithCells"),
    }
}

/// A VML `#rgb` or `#rrggbb` colour, optionally followed by a ` [n]` palette index, as lowercase
/// `#rrggbb`; `None` for anything else.
fn vml_hex_color(v: &str) -> Option<String> {
    let v = v.trim();
    let v = match v.split_once('[') {
        Some((c, idx)) => {
            let n = idx.trim().strip_suffix(']')?.trim();
            if n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            c.trim()
        }
        None => v,
    };
    let hex = v.strip_prefix('#')?;
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let hex = hex.to_ascii_lowercase();
    match hex.len() {
        6 => Some(format!("#{hex}")),
        3 => Some(hex.chars().fold(String::from("#"), |mut s, c| {
            s.push(c);
            s.push(c);
            s
        })),
        _ => None,
    }
}

/// The `<v:fill>` attributes a note's picture fill keeps (local name, written name).
pub(crate) const NOTE_FILL_ATTRS: [(&str, &str); 5] =
    [("title", "o:title"), ("color2", "color2"), ("recolor", "recolor"), ("type", "type"), ("aspect", "aspect")];

/// Largest picture kept as a note's fill.
const MAX_NOTE_PICTURE: u64 = 64 * 1024 * 1024;

/// A note fill picture's bytes and MIME type.
type NotePicture = (std::sync::Arc<Vec<u8>>, String);

/// The pictures a notes VML drawing names by relationship id, read once each.
pub(crate) struct NotePictures<'p, 'a> {
    pkg: &'p mut crate::package::Package<'a>,
    rels: Vec<Rel>,
    read: HashMap<String, Option<NotePicture>>,
}

impl<'p, 'a> NotePictures<'p, 'a> {
    /// The pictures of VML part `vml` in `pkg`.
    pub(crate) fn new(pkg: &'p mut crate::package::Package<'a>, vml: &str) -> Self {
        let rels = pkg.rels(vml).unwrap_or_default();
        NotePictures { pkg, rels, read: HashMap::new() }
    }

    /// The bytes and MIME type of image relationship `id`; `None` when it isn't an internal image
    /// relationship or its part can't be read.
    fn get(&mut self, id: &str) -> Option<NotePicture> {
        if let Some(hit) = self.read.get(id) {
            return hit.clone();
        }
        let rel = self.rels.iter().find(|r| r.id == id && r.kind == "image" && !r.external);
        let found = rel.and_then(|rel| match self.pkg.read_optional_limited(&rel.target, MAX_NOTE_PICTURE) {
            Ok(Some(data)) if !data.is_empty() => Some((std::sync::Arc::new(data), picture_mime(&rel.target).to_string())),
            _ => None,
        });
        self.read.insert(id.to_string(), found.clone());
        found
    }
}

/// The MIME type a picture part's extension names; empty when unknown (the bytes decide).
fn picture_mime(part: &str) -> &'static str {
    let ext = part.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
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
        _ => "",
    }
}

/// A note's box from its VML `<x:Anchor>` (`LeftColumn, LeftOffset, TopRow, TopOffset,
/// RightColumn, RightOffset, BottomRow, BottomOffset`; offsets in pixels) and its shape's style,
/// the corners made relative to the note's `cell`. `None` when the anchor isn't eight in-sheet
/// numbers.
fn note_box(anchor: &str, style: &str, cell: CellRef) -> Option<NoteBox> {
    let v: Vec<u32> = anchor.split(',').map(|p| p.trim().parse::<u32>().ok()).collect::<Option<_>>()?;
    let [c1, dx1, r1, dy1, c2, dx2, r2, dy2] = <[u32; 8]>::try_from(v).ok()?;
    if c1.max(c2) >= MAX_COLS || r1.max(r2) >= MAX_ROWS {
        return None;
    }
    let corner = |c: u32, dx: u32, r: u32, dy: u32| NoteCorner {
        col: i64::from(c) - i64::from(cell.col),
        col_px: dx,
        row: i64::from(r) - i64::from(cell.row),
        row_px: dy,
    };
    let pt = |key: &str| {
        style
            .split(';')
            .filter_map(|d| d.split_once(':'))
            .find(|(k, _)| k.trim().eq_ignore_ascii_case(key))
            .and_then(|(_, v)| v.trim().strip_suffix("pt")?.trim().parse::<f64>().ok().filter(|n| n.is_finite() && *n > 0.0 && *n < 1e6))
    };
    Some(NoteBox { from: corner(c1, dx1, r1, dy1), to: corner(c2, dx2, r2, dy2), size_pt: pt("width").zip(pt("height")) })
}

/// Reads a threaded comments part; authors are looked up in `persons` (person id → name).
pub(crate) fn read_threaded(persons: &HashMap<String, String>, x: &El, sheet: &mut Sheet) {
    let mut by_id: HashMap<String, CellRef> = HashMap::new();
    let mut replies: Vec<(String, String, String, String)> = vec![];
    for t in x.kids("threadedComment") {
        let Some(cell) = t.attr("ref").and_then(CellRef::parse) else { continue };
        let author = t.attr("personId").and_then(|p| persons.get(p)).cloned().unwrap_or_default();
        let text = t.child("text").map(|e| e.text.clone()).unwrap_or_default();
        let date = t.attr("dT").unwrap_or("").to_string();
        match t.attr("parentId") {
            Some(p) => replies.push((p.to_string(), author, text, date)),
            None => {
                if let Some(id) = t.attr("id") {
                    by_id.insert(id.to_string(), cell);
                }
                let dates = if date.is_empty() { vec![] } else { vec![date] };
                sheet.comments.insert(
                    cell,
                    Comment {
                        author,
                        text,
                        replies: vec![],
                        threaded: true,
                        resolved: t.flag("done", false),
                        visible: false,
                        dates,
                        note_box: None,
                        picture_fill: None,
                        note_shape: None,
                        note_runs: None,
                    },
                );
            }
        }
    }
    // Replies in file order; ones whose thread is missing are dropped.
    for (parent, author, text, date) in replies {
        if let Some(c) = by_id.get(&parent)
            && let Some(cm) = sheet.comments.get_mut(c)
        {
            if !date.is_empty() {
                // `dates[0]` is the thread, `dates[i + 1]` reply i; unknown dates stay empty.
                let at = cm.replies.len() + 1;
                if cm.dates.len() < at {
                    cm.dates.resize(at, String::new());
                }
                cm.dates.push(date);
            }
            cm.replies.push((author, text));
        }
    }
}

#[cfg(test)]
mod note_shape_tests {
    use super::*;

    #[test]
    fn only_hex_colours_are_kept() {
        assert_eq!(vml_hex_color("#EEE").as_deref(), Some("#eeeeee"));
        assert_eq!(vml_hex_color(" #FBF6D6 [80] ").as_deref(), Some("#fbf6d6"));
        for bad in ["infoBackground [80]", "#12345", "#ggg", "#fff [x]", "#fff [", "red", "", "#", "#fff;x:1"] {
            assert_eq!(vml_hex_color(bad), None, "{bad}");
        }
    }

    #[test]
    fn bad_weights_and_switches_are_dropped() {
        let cd = El { name: "ClientData".into(), ..El::default() };
        for w in ["-1pt", "1585pt", "NaNpt", "infpt", "3", "3px", "pt"] {
            let mut e = El { name: "shape".into(), ..El::default() };
            e.attrs.push(("strokeweight".into(), w.into()));
            e.attrs.push(("filled".into(), "maybe".into()));
            let s = note_shape(&e, &cd);
            assert_eq!((s.stroke_weight_pt, s.filled), (None, None), "{w}");
        }
    }
}
