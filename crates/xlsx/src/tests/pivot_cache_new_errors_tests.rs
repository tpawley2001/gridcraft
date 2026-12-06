//! A PivotTable cache item (`<e v="…"/>`, ECMA-376 Part 1, 18.10.1.27 `e`, in `sharedItems` or a record) holding one of
//! the newer error texts (`#SPILL!`, `#CALC!`, …) makes Excel refuse the whole file (measured on Microsoft 365 Excel,
//! with a pivot over a `#CALC!` cell, in a row field and in a summed value field; the other newer errors are treated like
//! the linked-workbook cache). The cache must save those as `#VALUE!` (the error Excel itself stores for a rich error);
//! the classic errors such as `#N/A` stay as they are.

use std::io::Read;

use super::minimal;
use crate::{read_xlsx, write_xlsx};

const PT_RELS: &str = r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/pivotTable" Target="../pivotTables/pivotTable1.xml"/></Relationships>"#;
const PT_CACHE_RELS: &str = r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/pivotCacheDefinition" Target="../pivotCache/pivotCacheDefinition1.xml"/></Relationships>"#;
const CACHE: &str = r#"<pivotCacheDefinition xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" saveData="0" refreshOnLoad="1" recordCount="0"><cacheSource type="worksheet"><worksheetSource ref="A1:B3" sheet="Data"/></cacheSource><cacheFields count="2"><cacheField name="Cat" numFmtId="0"><sharedItems/></cacheField><cacheField name="Val" numFmtId="0"><sharedItems/></cacheField></cacheFields></pivotCacheDefinition>"#;
const TABLE: &str = r#"<pivotTableDefinition xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" name="PT" cacheId="1" dataCaption="Values"><location ref="D3:E5" firstHeaderRow="1" firstDataRow="1" firstDataCol="1"/><pivotFields count="2"><pivotField axis="axisRow" showAll="0"/><pivotField dataField="1" showAll="0"/></pivotFields><rowFields count="1"><field x="0"/></rowFields><dataFields count="1"><dataField name="Sum of Val" fld="1" baseField="0" baseItem="0"/></dataFields></pivotTableDefinition>"#;

fn part(bytes: &[u8], name: &str) -> Option<String> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut s = String::new();
    z.by_name(name).ok()?.read_to_string(&mut s).unwrap();
    Some(s)
}

/// Source A1:B3 = Cat/Val, x/1, then `err` in the Cat column (`row`) or the Val column (value field); returns the
/// saved cache definition + records.
fn saved_cache(err: &str, in_row_field: bool) -> String {
    let e = format!(r#"<c r="{}" t="e"><v>{err}</v></c>"#, if in_row_field { "A3" } else { "B3" });
    let row3 = if in_row_field { format!(r#"{e}<c r="B3"><v>2</v></c>"#) } else { format!(r#"<c r="A3" t="inlineStr"><is><t>y</t></is></c>{e}"#) };
    let sheet = format!(
        r#"<sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>Cat</t></is></c><c r="B1" t="inlineStr"><is><t>Val</t></is></c></row><row r="2"><c r="A2" t="inlineStr"><is><t>x</t></is></c><c r="B2"><v>1</v></c></row><row r="3">{row3}</row></sheetData>"#
    );
    let book = minimal(
        &sheet,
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
    let mut all = part(&saved, "xl/pivotCache/pivotCacheDefinition1.xml").expect("the cache is saved");
    all.push_str(&part(&saved, "xl/pivotCache/pivotCacheRecords1.xml").unwrap_or_default());
    all
}

const REFUSED: [&str; 7] = ["#SPILL!", "#CALC!", "#BLOCKED!", "#CONNECT!", "#CIRC!", "#PYTHON!", "#TIMEOUT!"];

#[test]
fn refused_errors_in_a_row_field_save_as_value() {
    for err in REFUSED {
        let c = saved_cache(err, true);
        assert!(!c.contains(err), "{err} must not be saved in the pivot cache: {c}");
        assert!(c.contains(r##"<e v="#VALUE!"/>"##), "{err} is saved as #VALUE!: {c}");
    }
}

#[test]
fn refused_errors_in_a_value_field_save_as_value() {
    for err in REFUSED {
        let c = saved_cache(err, false);
        assert!(!c.contains(err), "{err} must not be saved in the pivot cache: {c}");
        assert!(c.contains(r##"<e v="#VALUE!"/>"##), "{err} is saved as #VALUE!: {c}");
    }
}

#[test]
fn accepted_errors_stay_as_they_are() {
    for err in ["#N/A", "#DIV/0!", "#REF!", "#NAME?", "#NUM!", "#NULL!", "#VALUE!"] {
        for in_row in [true, false] {
            let c = saved_cache(err, in_row);
            assert!(c.contains(&format!(r#"<e v="{err}"/>"#)), "{err} is kept in the pivot cache: {c}");
        }
    }
}
