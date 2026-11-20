//! A blank data row inside a PivotTable's source range is a record (ECMA-376 Part 1, 18.10.1.68
//! `m`: the blank item): a header + one blank row saves `recordCount="1"` and a blank shared item.

use std::io::Read;

use super::minimal;
use crate::{read_xlsx, write_xlsx};

const PT_RELS: &str = r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/pivotTable" Target="../pivotTables/pivotTable1.xml"/></Relationships>"#;
const PT_CACHE_RELS: &str = r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/pivotCacheDefinition" Target="../pivotCache/pivotCacheDefinition1.xml"/></Relationships>"#;
const SHEET: &str =
    r#"<sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>Cat</t></is></c><c r="B1" t="inlineStr"><is><t>Val</t></is></c></row></sheetData>"#;
const CACHE: &str = r#"<pivotCacheDefinition xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" saveData="0" refreshOnLoad="1" recordCount="0"><cacheSource type="worksheet"><worksheetSource ref="A1:B2" sheet="Data"/></cacheSource><cacheFields count="2"><cacheField name="Cat" numFmtId="0"><sharedItems/></cacheField><cacheField name="Val" numFmtId="0"><sharedItems/></cacheField></cacheFields></pivotCacheDefinition>"#;
const TABLE: &str = r#"<pivotTableDefinition xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" name="PT" cacheId="1" dataCaption="Values"><location ref="D3:E4" firstHeaderRow="1" firstDataRow="1" firstDataCol="1"/><pivotFields count="2"><pivotField axis="axisRow" showAll="0"/><pivotField dataField="1" showAll="0"/></pivotFields><rowFields count="1"><field x="0"/></rowFields><dataFields count="1"><dataField name="Sum of Val" fld="1" baseField="0" baseItem="0"/></dataFields></pivotTableDefinition>"#;

fn part(bytes: &[u8], name: &str) -> String {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut s = String::new();
    z.by_name(name).unwrap().read_to_string(&mut s).unwrap();
    s
}

#[test]
fn blank_data_row_is_a_record_with_a_blank_shared_item() {
    let book = minimal(
        SHEET,
        &[
            ("xl/worksheets/_rels/sheet1.xml.rels", PT_RELS),
            ("xl/pivotTables/pivotTable1.xml", TABLE),
            ("xl/pivotTables/_rels/pivotTable1.xml.rels", PT_CACHE_RELS),
            ("xl/pivotCache/pivotCacheDefinition1.xml", CACHE),
        ],
        "",
        "",
    );
    let (wb, _) = read_xlsx(&book).unwrap();
    let saved = write_xlsx(&wb).unwrap();
    let cache = part(&saved, "xl/pivotCache/pivotCacheDefinition1.xml");
    assert!(cache.contains(r#"recordCount="1""#), "the blank row is one record: {cache}");
    assert!(cache.contains(r#"containsBlank="1" count="1"><m/></sharedItems>"#), "Cat has one blank shared item: {cache}");
    let records = part(&saved, "xl/pivotCache/pivotCacheRecords1.xml");
    assert!(records.contains(r#"count="1""#) && records.contains("<r><x v=\"0\"/><m/></r>"), "one blank record: {records}");
    let table = part(&saved, "xl/pivotTables/pivotTable1.xml");
    assert!(table.contains(r#"<items count="2"><item x="0"/><item t="default"/></items>"#), "the row field lists the blank item: {table}");
}
