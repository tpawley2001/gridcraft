//! A PivotTable report filter on a date field, read from an .xlsx, selects that date and shows it
//! as a date, as Excel (storytold/gridcraft issue #4754). Excel's pivot cache stores dates as
//! `<d v="..."/>` shared items (ECMA-376 Part 1 §18.10.1.21); the page field's `item`
//! (§18.10.1.67) or the field's hidden items (`item@h`, §18.10.1.45) pick among them.
//! Data: 11/23/2026 = 10, 11/24/2026 = 20, 11/25/2026 = 40 (serials 46349..46351).

use std::io::Write;

use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const PKG_R: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const CT: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml";

fn rels(items: &[(&str, &str, &str)]) -> String {
    let mut s = format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="{PKG_R}">"#);
    for (id, kind, target) in items {
        s.push_str(&format!(r#"<Relationship Id="{id}" Type="{R}/{kind}" Target="{target}"/>"#));
    }
    s + "</Relationships>"
}

/// The package. `date_items` is the Date pivot field's `<items>` content and `page_field` the
/// whole `<pageField .../>` element.
fn xlsx(date_items: &str, page_field: &str, filter_cell: &str) -> Vec<u8> {
    let types = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="{CT}.sheet.main+xml"/><Override PartName="/xl/styles.xml" ContentType="{CT}.styles+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="{CT}.worksheet+xml"/><Override PartName="/xl/worksheets/sheet2.xml" ContentType="{CT}.worksheet+xml"/><Override PartName="/xl/pivotTables/pivotTable1.xml" ContentType="{CT}.pivotTable+xml"/><Override PartName="/xl/pivotCache/pivotCacheDefinition1.xml" ContentType="{CT}.pivotCacheDefinition+xml"/><Override PartName="/xl/pivotCache/pivotCacheRecords1.xml" ContentType="{CT}.pivotCacheRecords+xml"/></Types>"#
    );
    let workbook = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><workbook xmlns="{MAIN}" xmlns:r="{R}"><bookViews><workbookView activeTab="0"/></bookViews><sheets><sheet name="Pivot" sheetId="1" r:id="rId1"/><sheet name="Data" sheetId="2" r:id="rId2"/></sheets><pivotCaches><pivotCache cacheId="1" r:id="rId3"/></pivotCaches></workbook>"#
    );
    let wb_rels = rels(&[
        ("rId1", "worksheet", "worksheets/sheet1.xml"),
        ("rId2", "worksheet", "worksheets/sheet2.xml"),
        ("rId3", "pivotCacheDefinition", "pivotCache/pivotCacheDefinition1.xml"),
        ("rId4", "styles", "styles.xml"),
    ]);
    let styles = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><styleSheet xmlns="{MAIN}"><fonts count="1"><font><sz val="11"/><name val="Calibri"/></font></fonts><fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill></fills><borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="2"><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/><xf numFmtId="14" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/></cellXfs></styleSheet>"#
    );
    let pivot_sheet = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><worksheet xmlns="{MAIN}"><sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>Date</t></is></c>{filter_cell}</row><row r="3"><c r="A3" t="inlineStr"><is><t>Sum of Amount</t></is></c></row><row r="4"><c r="A4"><v>20</v></c></row></sheetData></worksheet>"#
    );
    let data_sheet = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><worksheet xmlns="{MAIN}"><sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>Date</t></is></c><c r="B1" t="inlineStr"><is><t>Amount</t></is></c></row><row r="2"><c r="A2" s="1"><v>46349</v></c><c r="B2"><v>10</v></c></row><row r="3"><c r="A3" s="1"><v>46350</v></c><c r="B3"><v>20</v></c></row><row r="4"><c r="A4" s="1"><v>46351</v></c><c r="B4"><v>40</v></c></row></sheetData></worksheet>"#
    );
    let pivot_table = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><pivotTableDefinition xmlns="{MAIN}" name="PivotTable1" cacheId="1" applyNumberFormats="0" applyBorderFormats="0" applyFontFormats="0" applyPatternFormats="0" applyAlignmentFormats="0" applyWidthHeightFormats="1" dataCaption="Values" updatedVersion="8" minRefreshableVersion="3" useAutoFormatting="1" itemPrintTitles="1" createdVersion="8" indent="0" outline="1" outlineData="1" multipleFieldFilters="0"><location ref="A3:A4" firstHeaderRow="1" firstDataRow="1" firstDataCol="0" rowPageCount="1" colPageCount="1"/><pivotFields count="2"><pivotField axis="axisPage" numFmtId="14" showAll="0"{multi}><items count="4">{date_items}<item t="default"/></items></pivotField><pivotField dataField="1" showAll="0"/></pivotFields><rowItems count="1"><i/></rowItems><colItems count="1"><i/></colItems><pageFields count="1">{page_field}</pageFields><dataFields count="1"><dataField name="Sum of Amount" fld="1" baseField="0" baseItem="0"/></dataFields><pivotTableStyleInfo name="PivotStyleLight16" showRowHeaders="1" showColHeaders="1" showRowStripes="0" showColStripes="0" showLastColumn="1"/></pivotTableDefinition>"#,
        multi = if date_items.contains("h=\"1\"") { r#" multipleItemSelectionAllowed="1""# } else { "" }
    );
    let cache = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><pivotCacheDefinition xmlns="{MAIN}" xmlns:r="{R}" r:id="rId1" refreshedBy="Author" refreshedDate="46351.5" createdVersion="8" refreshedVersion="8" minRefreshableVersion="3" recordCount="3"><cacheSource type="worksheet"><worksheetSource ref="A1:B4" sheet="Data"/></cacheSource><cacheFields count="2"><cacheField name="Date" numFmtId="14"><sharedItems containsSemiMixedTypes="0" containsNonDate="0" containsDate="1" containsString="0" minDate="2026-11-23T00:00:00" maxDate="2026-11-26T00:00:00" count="3"><d v="2026-11-23T00:00:00"/><d v="2026-11-24T00:00:00"/><d v="2026-11-25T00:00:00"/></sharedItems></cacheField><cacheField name="Amount" numFmtId="0"><sharedItems containsSemiMixedTypes="0" containsString="0" containsNumber="1" containsInteger="1" minValue="10" maxValue="40"/></cacheField></cacheFields></pivotCacheDefinition>"#
    );
    let records = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><pivotCacheRecords xmlns="{MAIN}" count="3"><r><x v="0"/><n v="10"/></r><r><x v="1"/><n v="20"/></r><r><x v="2"/><n v="40"/></r></pivotCacheRecords>"#
    );
    let parts: Vec<(&str, String)> = vec![
        ("[Content_Types].xml", types),
        ("_rels/.rels", rels(&[("rId1", "officeDocument", "xl/workbook.xml")])),
        ("xl/workbook.xml", workbook),
        ("xl/_rels/workbook.xml.rels", wb_rels),
        ("xl/styles.xml", styles),
        ("xl/worksheets/sheet1.xml", pivot_sheet),
        ("xl/worksheets/_rels/sheet1.xml.rels", rels(&[("rId1", "pivotTable", "../pivotTables/pivotTable1.xml")])),
        ("xl/worksheets/sheet2.xml", data_sheet),
        ("xl/pivotTables/pivotTable1.xml", pivot_table),
        ("xl/pivotTables/_rels/pivotTable1.xml.rels", rels(&[("rId1", "pivotCacheDefinition", "../pivotCache/pivotCacheDefinition1.xml")])),
        ("xl/pivotCache/pivotCacheDefinition1.xml", cache),
        ("xl/pivotCache/_rels/pivotCacheDefinition1.xml.rels", rels(&[("rId1", "pivotCacheRecords", "pivotCacheRecords1.xml")])),
        ("xl/pivotCache/pivotCacheRecords1.xml", records),
    ];
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (path, text) in parts {
        z.start_file(path, zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(text.as_bytes()).unwrap();
    }
    z.finish().unwrap().into_inner()
}

const ALL_ITEMS: &str = r#"<item x="0"/><item x="1"/><item x="2"/>"#;
/// Excel writes the selected page item into the filter cell as the date itself.
const FILTER_CELL: &str = r#"<c r="B1" s="1"><v>46350</v></c>"#;

fn open(bytes: &[u8]) -> Session {
    let mut s = Session::new();
    s.execute("file.open", json!({"name": "pivot.xlsx", "base64": gridcraft_engine::io::base64_encode(bytes)})).unwrap();
    s
}

/// Refresh as the user does: no `replace`, so the report's own filter cells must count as the report.
fn refresh(s: &mut Session) {
    s.execute("pivot.refresh", json!({"pivot": "PivotTable1"})).unwrap();
}

fn get(s: &mut Session, cell: &str) -> Json {
    s.execute("cell.get", json!({"cell": cell, "sheet": "Pivot"})).unwrap()
}

fn total(s: &mut Session) -> f64 {
    let c = get(s, "A4");
    c["value"].as_f64().unwrap_or_else(|| panic!("Pivot!A4 is not a number: {c}"))
}

#[test]
fn single_date_page_item_filters_to_that_date() {
    let mut s = open(&xlsx(ALL_ITEMS, r#"<pageField fld="0" item="1" hier="-1"/>"#, FILTER_CELL));
    refresh(&mut s);
    assert_eq!(total(&mut s), 20.0, "only the 11/24/2026 record: {}", get(&mut s, "A4"));
    let b1 = get(&mut s, "B1");
    assert_eq!(b1["text"], json!("11/24/2026"), "the filter cell shows the date: {b1}");
}

#[test]
fn hidden_date_items_leave_the_others_selected() {
    let items = r#"<item x="0" h="1"/><item x="1"/><item x="2"/>"#;
    let mut s = open(&xlsx(items, r#"<pageField fld="0" hier="-1"/>"#, r#"<c r="B1" t="inlineStr"><is><t>(Multiple Items)</t></is></c>"#));
    refresh(&mut s);
    assert_eq!(total(&mut s), 60.0, "11/24 + 11/25: {}", get(&mut s, "A4"));
}

#[test]
fn date_page_item_survives_save_and_reopen() {
    let mut s = open(&xlsx(ALL_ITEMS, r#"<pageField fld="0" item="1" hier="-1"/>"#, FILTER_CELL));
    refresh(&mut s);
    let saved = gridcraft_engine::io::save_bytes(&s.doc().unwrap().wb, "pivot.xlsx").unwrap();
    let mut again = open(&saved);
    refresh(&mut again);
    assert_eq!(total(&mut again), 20.0, "{}", get(&mut again, "A4"));
    let b1 = get(&mut again, "B1");
    assert_eq!(b1["text"], json!("11/24/2026"), "{b1}");
}

#[test]
fn date_page_field_showing_all_keeps_every_record() {
    let mut s = open(&xlsx(ALL_ITEMS, r#"<pageField fld="0" hier="-1"/>"#, r#"<c r="B1" t="inlineStr"><is><t>(All)</t></is></c>"#));
    refresh(&mut s);
    assert_eq!(total(&mut s), 70.0, "{}", get(&mut s, "A4"));
}
