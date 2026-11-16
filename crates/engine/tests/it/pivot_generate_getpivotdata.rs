//! `pivot.getPivotDataFormula`: the GETPIVOTDATA formula text Excel's "Generate GetPivotData"
//! inserts when a PivotTable value cell is clicked while a formula is being typed.

use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

/// Region, Product, Units, Sales: 6 records. Report (rows Region, columns Product, values Sum of
/// Sales) lands on a new Sheet2 at A3:E8 like `insert.pivotTable` always does.
fn sales(product2: &str) -> Session {
    let mut s = Session::new();
    s.new_workbook();
    let rows = json!([
        ["Region", "Product", "Units", "Sales"],
        ["East", product2, 10, 100],
        ["West", "Apples", 5, 50],
        ["East", "Pears", 8, 120],
        ["North", "Pears", 2, 30],
        ["West", "Plums", 7, 70],
        ["East", "Plums", 4, 60]
    ]);
    s.execute("range.setValues", json!({"range": "A1", "values": rows})).unwrap();
    s.execute("selection.set", json!({"range": "A1"})).unwrap();
    s.execute("insert.pivotTable", json!({})).unwrap();
    s
}

fn region_by_product(product2: &str) -> Session {
    let mut s = sales(product2);
    s.execute("pivot.addField", json!({"field": "Region", "area": "rows"})).unwrap();
    s.execute("pivot.addField", json!({"field": "Product", "area": "columns"})).unwrap();
    s.execute("pivot.addField", json!({"field": "Sales", "area": "values"})).unwrap();
    s
}

fn gpd(s: &mut Session, args: Json) -> Json {
    s.execute("pivot.getPivotDataFormula", args).unwrap()["formula"].clone()
}

#[test]
fn value_cell_gives_data_field_report_corner_and_row_then_column_items() {
    let mut s = region_by_product("Apples");
    // Report on Sheet2: A3 "Sum of Sales", B4.. Apples, Pears, Plums, Grand Total; A5.. East, North, West, Grand Total.
    assert_eq!(
        gpd(&mut s, json!({"sheet": "Sheet2", "cell": "B5", "formulaSheet": "Sheet2"})),
        json!("GETPIVOTDATA(\"Sum of Sales\",$A$3,\"Region\",\"East\",\"Product\",\"Apples\")")
    );
}

#[test]
fn formula_on_another_sheet_qualifies_the_report_reference() {
    let mut s = region_by_product("Apples");
    assert_eq!(
        gpd(&mut s, json!({"sheet": "Sheet2", "cell": "D7", "formulaSheet": "Sheet1"})),
        json!("GETPIVOTDATA(\"Sum of Sales\",Sheet2!$A$3,\"Region\",\"West\",\"Product\",\"Plums\")")
    );
}

#[test]
fn totals_name_only_the_items_they_are_inside() {
    let mut s = region_by_product("Apples");
    let a = |c: &str| json!({"sheet": "Sheet2", "cell": c, "formulaSheet": "Sheet2"});
    // Row grand total of East, column grand total of Apples, the report's grand total.
    assert_eq!(gpd(&mut s, a("E5")), json!("GETPIVOTDATA(\"Sum of Sales\",$A$3,\"Region\",\"East\")"));
    assert_eq!(gpd(&mut s, a("B8")), json!("GETPIVOTDATA(\"Sum of Sales\",$A$3,\"Product\",\"Apples\")"));
    assert_eq!(gpd(&mut s, a("E8")), json!("GETPIVOTDATA(\"Sum of Sales\",$A$3)"));
}

#[test]
fn label_header_and_outside_cells_give_no_formula() {
    let mut s = region_by_product("Apples");
    for c in ["A3", "B3", "A4", "B4", "A5", "A8", "E4", "G20"] {
        assert_eq!(gpd(&mut s, json!({"sheet": "Sheet2", "cell": c, "formulaSheet": "Sheet2"})), Json::Null, "{c}");
    }
}

#[test]
fn quotes_in_item_text_are_doubled() {
    let mut s = region_by_product("Say \"Hi\"");
    // Products sort Apples, Pears, Plums, Say "Hi" -> B4..E4, Grand Total F4; East row is A5.
    assert_eq!(
        gpd(&mut s, json!({"sheet": "Sheet2", "cell": "E5", "formulaSheet": "Sheet2"})),
        json!("GETPIVOTDATA(\"Sum of Sales\",$A$3,\"Region\",\"East\",\"Product\",\"Say \"\"Hi\"\"\")")
    );
}

#[test]
fn numeric_items_are_written_as_numbers() {
    let mut s = sales("Apples");
    s.execute("pivot.addField", json!({"field": "Units", "area": "rows"})).unwrap();
    s.execute("pivot.addField", json!({"field": "Sales", "area": "values"})).unwrap();
    // The row whose label is 10; its value is in column B.
    let wb = &s.doc().unwrap().wb;
    let sh = wb.sheets.iter().find(|sh| sh.name == "Sheet2").unwrap();
    let row = (0..40u32).find(|r| sh.value(gridcraft_core::CellRef::new(*r, 0)).display() == "10").expect("a row labelled 10") + 1;
    assert_eq!(
        gpd(&mut s, json!({"sheet": "Sheet2", "cell": format!("B{row}"), "formulaSheet": "Sheet2"})),
        json!("GETPIVOTDATA(\"Sum of Sales\",$A$3,\"Units\",10)")
    );
}

#[test]
fn the_generated_formula_evaluates_to_the_clicked_value() {
    let mut s = region_by_product("Apples");
    let f = gpd(&mut s, json!({"sheet": "Sheet2", "cell": "C5", "formulaSheet": "Sheet1"}));
    let f = f.as_str().unwrap().to_string();
    s.execute("sheet.activate", json!({"sheet": "Sheet1"})).unwrap();
    s.execute("range.setValues", json!({"range": "H1", "values": [[format!("={f}")]]})).unwrap();
    let wb = &s.doc().unwrap().wb;
    let v = wb.sheets[wb.sheets.iter().position(|sh| sh.name == "Sheet1").unwrap()].value(gridcraft_core::CellRef::parse("H1").unwrap());
    assert_eq!(v, gridcraft_core::Value::Number(120.0));
}
