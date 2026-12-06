//! A defined name must never be saved with a reference that has no sheet: Excel refuses to open a
//! workbook holding `<definedName name="N">$A$1</definedName>` (measured: workbook- and
//! sheet-scoped names, areas, columns, references inside functions and the print area alike).
//! The writer qualifies them: a sheet-scoped name with its own sheet, a workbook-scoped name with
//! the bang form `!$A$1` (the sheet of the cell that uses the name, [MS-XLSX] 2.2.2.5).

use std::io::Read;

use gridcraft_core::CellRef;
use gridcraft_engine::calc::Calc;
use gridcraft_engine::model::DefinedName;
use gridcraft_engine::{Session, io};
use serde_json::json;

fn part(bytes: &[u8], name: &str) -> String {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut s = String::new();
    z.by_name(name).unwrap().read_to_string(&mut s).unwrap();
    s
}

/// The text of every `<definedName>` with this name, in file order.
fn saved(xml: &str, name: &str) -> Vec<String> {
    let open = format!("<definedName name=\"{name}\"");
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(i) = rest.find(&open) {
        let after = &rest[i + open.len()..];
        let gt = after.find('>').unwrap();
        let body = &after[gt + 1..];
        let end = body.find("</definedName>").unwrap();
        out.push(body[..end].replace("&amp;", "&").replace("&apos;", "'").replace("&quot;", "\""));
        rest = &body[end..];
    }
    out
}

/// Sheet1 A1:A2 = 10, 20; 'My Data' A1:A2 = 1, 2; names defined with sheet-less references.
fn book() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [[10], [20]]})).unwrap();
    s.execute("home.insertSheet", json!({"name": "My Data"})).unwrap();
    s.execute("range.setValues", json!({"range": "A1", "values": [[1], [2]]})).unwrap();
    s.execute("sheet.activate", json!({"sheet": "Sheet1"})).unwrap();
    for (name, refers) in [
        ("Cell", "=$A$1"),
        ("Area", "=$A$1:$A$2"),
        ("Col", "=$A:$A"),
        ("Total", "=SUM($A$1:$A$2)"),
        ("Mixed", "='My Data'!$A$1+$A$2"),
        ("Already", "=Sheet1!$A$2"),
        ("Konst", "=1+2"),
    ] {
        s.execute("formulas.defineName", json!({"name": name, "refersTo": refers})).unwrap();
    }
    s.execute("formulas.defineName", json!({"name": "Local", "refersTo": "=$A$2", "scope": "My Data"})).unwrap();
    s
}

#[test]
fn sheetless_references_in_names_are_saved_with_a_sheet() {
    let s = book();
    let mut wb = (*s.doc().unwrap().wb).clone();
    // A print area that arrived sheet-less (another format, an API): scoped to 'My Data'.
    wb.names.push(DefinedName {
        name: "_xlnm.Print_Area".into(),
        scope: Some(1),
        formula: "$A$1:$A$2".into(),
        comment: String::new(),
        hidden: false,
    });
    let before = wb.names.clone();
    let bytes = gridcraft_xlsx::write_xlsx(&wb).unwrap();
    let xml = part(&bytes, "xl/workbook.xml");
    for (name, want) in [
        ("Cell", "!$A$1"),
        ("Area", "!$A$1:$A$2"),
        ("Col", "!$A:$A"),
        ("Total", "SUM(!$A$1:$A$2)"),
        ("Mixed", "'My Data'!$A$1+!$A$2"),
        ("Already", "Sheet1!$A$2"),
        ("Konst", "1+2"),
        ("Local", "'My Data'!$A$2"),
        ("_xlnm.Print_Area", "'My Data'!$A$1:$A$2"),
    ] {
        assert_eq!(saved(&xml, name), vec![want.to_string()], "{name}: {xml}");
    }
    // Saving leaves the workbook in memory alone.
    assert_eq!(wb.names, before);
}

#[test]
fn values_through_the_names_survive_the_save() {
    let mut s = book();
    let formulas = ["=Cell", "=SUM(Area)", "=Total", "=Mixed", "=SUM(Col)"];
    for sheet in ["Sheet1", "My Data"] {
        for (i, f) in formulas.iter().enumerate() {
            s.execute("cell.set", json!({"cell": format!("'{sheet}'!C{}", i + 1), "input": f})).unwrap();
        }
    }
    s.execute("cell.set", json!({"cell": "'My Data'!D1", "input": "=Local"})).unwrap();
    let wb = (*s.doc().unwrap().wb).clone();
    let cells: Vec<(usize, CellRef)> =
        (0..2).flat_map(|sh| (0..formulas.len() as u32).map(move |r| (sh, CellRef::new(r, 2)))).chain([(1, CellRef::new(0, 3))]).collect();
    let bytes = io::save_bytes(&wb, "names.xlsx").unwrap();
    let (mut back, _) = io::open_bytes("names.xlsx", &bytes).unwrap();
    Calc::new().recalc_all(&mut back);
    for (sh, c) in cells {
        let (a, b) = (wb.sheets[sh].value(c), back.sheets[sh].value(c));
        assert_eq!(a, b, "{}!{c:?}", wb.sheets[sh].name);
    }
    // Spot-check the meaning: the bang form reads the using sheet.
    assert_eq!(back.sheets[0].value(CellRef::new(0, 2)), gridcraft_core::Value::number(10.0));
    assert_eq!(back.sheets[1].value(CellRef::new(0, 2)), gridcraft_core::Value::number(1.0));
    assert_eq!(back.sheets[1].value(CellRef::new(0, 3)), gridcraft_core::Value::number(2.0));
}
