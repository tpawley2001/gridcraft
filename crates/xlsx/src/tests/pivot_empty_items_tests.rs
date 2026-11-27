//! A pivot field on an axis always saves at least one `<item>` inside `<items>` (ECMA-376 Part 1,
//! 18.10.1.44: CT_Items needs one or more `item` children). A source range with a header row and only
//! blank data rows must not produce `<items count="0"></items>`, which Excel refuses to open.

use std::collections::HashMap;
use std::io::Read;

use super::minimal;
use crate::{read_xlsx, write_xlsx};

const PT_RELS: &str = r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/pivotTable" Target="../pivotTables/pivotTable1.xml"/></Relationships>"#;
const PT_CACHE_RELS: &str = r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/pivotCacheDefinition" Target="../pivotCache/pivotCacheDefinition1.xml"/></Relationships>"#;

/// Header Cat | Val in A1:B1; row 2 (inside the source ref A1:B2) is blank.
const SHEET: &str =
    r#"<sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>Cat</t></is></c><c r="B1" t="inlineStr"><is><t>Val</t></is></c></row></sheetData>"#;

/// The cache as a writer that dropped the blank row would leave it: no records, no shared items.
const CACHE: &str = r#"<pivotCacheDefinition xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" saveData="0" refreshOnLoad="1" recordCount="0"><cacheSource type="worksheet"><worksheetSource ref="A1:B2" sheet="Data"/></cacheSource><cacheFields count="2"><cacheField name="Cat" numFmtId="0"><sharedItems/></cacheField><cacheField name="Val" numFmtId="0"><sharedItems/></cacheField></cacheFields></pivotCacheDefinition>"#;

fn table(axis: &str, axes: &str) -> String {
    format!(
        r#"<pivotTableDefinition xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" name="PT" cacheId="1" dataCaption="Values" subtotalHiddenItems="0"><location ref="D3:E4" firstHeaderRow="1" firstDataRow="1" firstDataCol="1"/><pivotFields count="2"><pivotField axis="{axis}" showAll="0" defaultSubtotal="0"/><pivotField dataField="1" showAll="0" defaultSubtotal="0"/></pivotFields>{axes}<dataFields count="1"><dataField name="Sum of Val" fld="1" baseField="0" baseItem="0"/></dataFields></pivotTableDefinition>"#
    )
}

fn book(table: &str) -> Vec<u8> {
    minimal(
        SHEET,
        &[
            ("xl/worksheets/_rels/sheet1.xml.rels", PT_RELS),
            ("xl/pivotTables/pivotTable1.xml", table),
            ("xl/pivotTables/_rels/pivotTable1.xml.rels", PT_CACHE_RELS),
            ("xl/pivotCache/pivotCacheDefinition1.xml", CACHE),
        ],
        "",
        "",
    )
}

fn unzip(bytes: &[u8]) -> HashMap<String, String> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut out = HashMap::new();
    for i in 0..z.len() {
        let mut f = z.by_index(i).unwrap();
        let mut s = String::new();
        if f.read_to_string(&mut s).is_ok() {
            out.insert(f.name().unwrap().to_string(), s);
        }
    }
    out
}

/// Every `<items>` element in every saved pivot table has `count >= 1`, at least one `<item`,
/// and `count` equal to its number of `<item` children.
fn assert_items_never_empty(saved: &[u8]) {
    let parts = unzip(saved);
    let tables: Vec<(&String, &String)> = parts.iter().filter(|(n, _)| n.starts_with("xl/pivotTables/pivotTable") && n.ends_with(".xml")).collect();
    assert_eq!(tables.len(), 1, "the pivot table is saved");
    for (name, xml) in tables {
        assert!(xml.contains("<pivotField"), "{name} keeps its fields");
        for chunk in xml.split("<items").skip(1) {
            let body = chunk.split("</items>").next().unwrap();
            assert!(!body.trim_start().starts_with("/>"), "empty self-closed <items/> in {name}: {xml}");
            let count: usize = body
                .split("count=\"")
                .nth(1)
                .and_then(|s| s.split('"').next())
                .and_then(|s| s.parse().ok())
                .unwrap_or_else(|| panic!("<items> without count in {name}: {xml}"));
            let children = body.matches("<item ").count() + body.matches("<item/>").count();
            assert!(count >= 1, "<items count=\"0\"> is schema-invalid (CT_Items needs an item) in {name}: {xml}");
            assert_eq!(count, children, "<items> count matches its <item> children in {name}: {xml}");
        }
    }
}

#[test]
fn row_field_over_blank_only_source_saves_no_empty_items() {
    let t = table("axisRow", r#"<rowFields count="1"><field x="0"/></rowFields>"#);
    let (wb, report) = read_xlsx(&book(&t)).unwrap();
    assert_eq!(wb.sheet(0).unwrap().pivots.len(), 1, "the pivot table is read: {:?}", report.warnings);
    assert_eq!(wb.sheet(0).unwrap().pivots[0].rows.len(), 1, "Cat stays on rows");
    let saved = write_xlsx(&wb).unwrap();
    let xml = &unzip(&saved)["xl/pivotTables/pivotTable1.xml"];
    assert!(xml.contains(r#"axis="axisRow""#) && xml.contains("<rowFields"), "Cat is still saved on rows: {xml}");
    assert_items_never_empty(&saved);
}

#[test]
fn page_field_over_blank_only_source_saves_no_empty_items() {
    let t = table("axisPage", r#"<pageFields count="1"><pageField fld="0" hier="-1"/></pageFields>"#);
    let (wb, report) = read_xlsx(&book(&t)).unwrap();
    assert_eq!(wb.sheet(0).unwrap().pivots.len(), 1, "the pivot table is read: {:?}", report.warnings);
    assert_eq!(wb.sheet(0).unwrap().pivots[0].filters.len(), 1, "Cat stays a page field");
    let saved = write_xlsx(&wb).unwrap();
    let xml = &unzip(&saved)["xl/pivotTables/pivotTable1.xml"];
    assert!(xml.contains(r#"axis="axisPage""#) && xml.contains("<pageFields"), "Cat is still saved as a page field: {xml}");
    assert_items_never_empty(&saved);
}

#[test]
fn column_field_over_blank_only_source_saves_no_empty_items() {
    let t = table("axisCol", r#"<colFields count="1"><field x="0"/></colFields>"#);
    let (wb, report) = read_xlsx(&book(&t)).unwrap();
    assert_eq!(wb.sheet(0).unwrap().pivots.len(), 1, "the pivot table is read: {:?}", report.warnings);
    assert_eq!(wb.sheet(0).unwrap().pivots[0].columns.len(), 1, "Cat stays on columns");
    let saved = write_xlsx(&wb).unwrap();
    let xml = &unzip(&saved)["xl/pivotTables/pivotTable1.xml"];
    assert!(xml.contains(r#"axis="axisCol""#) && xml.contains("<colFields"), "Cat is still saved on columns: {xml}");
    assert_items_never_empty(&saved);
}
