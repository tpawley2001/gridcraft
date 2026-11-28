//! Saved `#SPILL!` / `#CALC!` rich values next to pictures in cells and dynamic-array metadata:
//! one rich-value list and one `metadata` part serve them all, and a workbook with neither gets
//! no rich-data parts.

use std::io::Read;
use std::sync::Arc;

use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, CellPicture, Formula, Workbook};

use crate::package::Package;
use crate::{read_xlsx, write_xlsx};

const PNG: &[u8] = b"\x89\x50\x4e\x47\x0d\x0a\x1a\x0a\x00\x00\x00\x0d\x49\x48\x44\x52\x00\x00\x00\x01\x00\x00\x00\x01\x08\x02\x00\x00\x00\x90\x77\x53\xde\x00\x00\x00\x0c\x49\x44\x41\x54\x78\x9c\x63\xf8\xcf\xc0\x00\x00\x03\x01\x01\x00\xc9\xfe\x92\xef\x00\x00\x00\x00\x49\x45\x4e\x44\xae\x42\x60\x82";

fn at(s: &str) -> CellRef {
    CellRef::parse(s).unwrap()
}

fn formula(text: &str, value: Value) -> Cell {
    let mut cell = Cell::formula(Formula::new(text));
    cell.value = value;
    cell
}

fn part(bytes: &[u8], name: &str) -> Option<String> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    let mut s = String::new();
    z.by_name(name).ok()?.read_to_string(&mut s).unwrap();
    Some(s)
}

fn names(bytes: &[u8]) -> Vec<String> {
    let z = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    z.file_names().filter_map(Result::ok).map(|n| n.to_string()).collect()
}

/// The `vm` of a saved cell.
fn vm(bytes: &[u8], address: &str) -> Option<u32> {
    let mut pkg = Package::open(bytes).unwrap();
    let sheet = pkg.read_xml("xl/worksheets/sheet1.xml").unwrap().unwrap();
    let c = sheet.child("sheetData").unwrap().kids("row").flat_map(|r| r.kids("c")).find(|c| c.attr("r") == Some(address)).unwrap();
    c.attr_u32("vm")
}

/// A picture in A1, a blocked spill in B1 (text below it), a FILTER with no match in C1 and a
/// formula passing the #SPILL! on in D1, then a second picture in A3.
fn mixed() -> Workbook {
    let mut wb = Workbook::new();
    let sh = wb.sheet_mut(0).unwrap();
    let picture = |alt: &str| Arc::new(CellPicture { data: PNG.to_vec(), mime: "image/png".into(), alt: alt.into(), sizing: Default::default() });
    sh.set_picture(at("A1"), picture(""));
    sh.set_cell(at("B1"), formula("SEQUENCE(3)", Value::Error(CellError::Spill)));
    sh.set_value(at("B2"), Value::text("in the way"));
    for (r, n) in [("E1", 1.0), ("E2", 2.0), ("E3", 3.0)] {
        sh.set_value(at(r), Value::Number(n));
    }
    sh.set_cell(at("C1"), formula("FILTER(E1:E3,E1:E3>100)", Value::Error(CellError::Calc)));
    sh.set_cell(at("D1"), formula("ISERROR(B1)+B1", Value::Error(CellError::Spill)));
    sh.set_picture(at("A3"), picture("second"));
    wb
}

#[test]
fn pictures_and_rich_errors_share_one_rich_value_list() {
    let bytes = write_xlsx(&mixed()).unwrap();
    let vms: Vec<u32> = ["A1", "B1", "C1", "D1", "A3"].iter().map(|a| vm(&bytes, a).unwrap_or_else(|| panic!("{a} has no vm"))).collect();
    let mut distinct = vms.clone();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(distinct.len(), vms.len(), "every kind of value has its own block: {vms:?}");

    let (back, report) = read_xlsx(&bytes).unwrap();
    assert!(!report.warnings.iter().any(|w| w.contains("metadata") || w.contains("picture")), "{:?}", report.warnings);
    let sh = back.sheet(0).unwrap();
    assert!(sh.cell_pictures.contains_key(&at("A1")));
    assert_eq!(sh.cell_pictures.get(&at("A3")).map(|p| p.alt.as_str()), Some("second"));
    assert_eq!(sh.value(at("B1")), Value::Error(CellError::Spill));
    assert_eq!(sh.value(at("C1")), Value::Error(CellError::Calc));
    assert_eq!(sh.value(at("D1")), Value::Error(CellError::Spill));

    // Both structure kinds in one part; the blocked anchor, the empty array and the passed-on
    // error each use Excel's key order.
    let structures = part(&bytes, "xl/richData/rdrichvaluestructure.xml").unwrap();
    assert!(structures.contains(r#"t="_localImage""#), "{structures}");
    for keys in [
        r#"<s t="_error"><k n="colOffset" t="i"/><k n="errorType" t="i"/><k n="rwOffset" t="i"/><k n="subType" t="i"/></s>"#,
        r#"<s t="_error"><k n="errorType" t="i"/><k n="propagated" t="b"/></s>"#,
        r#"<s t="_error"><k n="errorType" t="i"/><k n="subType" t="i"/></s>"#,
    ] {
        assert!(structures.contains(keys), "{keys} in {structures}");
    }
    let values = part(&bytes, "xl/richData/rdrichvalue.xml").unwrap();
    assert!(values.contains("<v>13</v><v>3</v>"), "an empty FILTER is #CALC! subtype 3: {values}");
    assert!(values.contains("<v>8</v><v>1</v>"), "passed-on #SPILL!: {values}");
    // The image list holds the pictures only.
    let rels = part(&bytes, "xl/richData/richValueRel.xml").unwrap();
    assert_eq!(rels.matches("<rel ").count(), 2, "{rels}");
}

#[test]
fn reopened_rich_errors_are_not_duplicated_on_a_second_save() {
    let first = write_xlsx(&mixed()).unwrap();
    let (back, _) = read_xlsx(&first).unwrap();
    let second = write_xlsx(&back).unwrap();
    let all = names(&second);
    let rich: Vec<_> = all.iter().filter(|n| n.to_ascii_lowercase().starts_with("xl/richdata/")).collect();
    let mut unique: Vec<String> = rich.iter().map(|n| n.to_ascii_lowercase()).collect();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), rich.len(), "{rich:?}");
    let rels = part(&second, "xl/_rels/workbook.xml.rels").unwrap();
    assert_eq!(rels.matches("/relationships/rdRichValue\"").count(), 1, "{rels}");
    let (again, _) = read_xlsx(&second).unwrap();
    let sh = again.sheet(0).unwrap();
    assert!(sh.cell_pictures.contains_key(&at("A1")));
    assert_eq!(sh.value(at("B1")), Value::Error(CellError::Spill));
    assert_eq!(sh.value(at("C1")), Value::Error(CellError::Calc));
}

#[test]
fn errors_only_workbook_writes_no_image_parts() {
    let mut wb = Workbook::new();
    wb.sheet_mut(0).unwrap().set_value(at("A1"), Value::Error(CellError::Calc));
    let bytes = write_xlsx(&wb).unwrap();
    assert!(!names(&bytes).iter().any(|n| n.contains("richValueRel") || n.starts_with("xl/media/")), "{:?}", names(&bytes));
    assert_eq!(vm(&bytes, "A1"), Some(1));
    let (back, report) = read_xlsx(&bytes).unwrap();
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    assert_eq!(back.sheet(0).unwrap().value(at("A1")), Value::Error(CellError::Calc));
}

#[test]
fn workbook_without_pictures_or_rich_errors_has_no_rich_value_metadata() {
    let mut wb = Workbook::new();
    let sh = wb.sheet_mut(0).unwrap();
    sh.set_value(at("A1"), Value::Error(CellError::Div0));
    sh.set_value(at("A2"), Value::Error(CellError::Value));
    // A dynamic-array formula: `metadata.xml` exists for its `cm`, without XLRICHVALUE.
    sh.set_cell(at("B1"), formula("SEQUENCE(2)", Value::Number(1.0)));
    sh.spill_ranges.insert(at("B1"), gridcraft_core::RangeRef::parse("B1:B2").unwrap());
    sh.spill.insert(at("B2"), Value::Number(2.0));
    let bytes = write_xlsx(&wb).unwrap();
    let all = names(&bytes);
    assert!(!all.iter().any(|n| n.to_ascii_lowercase().contains("richdata")), "{all:?}");
    let metadata = part(&bytes, "xl/metadata.xml").expect("dynamic-array metadata");
    assert!(metadata.contains("XLDAPR") && !metadata.contains("XLRICHVALUE"), "{metadata}");
    let sheet = part(&bytes, "xl/worksheets/sheet1.xml").unwrap();
    assert!(!sheet.contains(" vm=\""), "{sheet}");
}
