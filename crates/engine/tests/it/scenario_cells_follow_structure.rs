//! A worksheet's What-If scenarios name their changing cells and result cells by address
//! (ECMA-376 Part 1 18.3.1.52 / 18.3.1.75 / 18.3.1.76). Inserting or deleting rows, columns or
//! cells moves those addresses with the cells, as Excel does; a deleted changing cell is kept
//! and marked deleted.

use std::sync::Arc;

use gridcraft_engine::Session;
use gridcraft_model::{ScenarioDef, ScenarioInputCell, Scenarios};
use serde_json::json;

fn input(r: &str, val: &str) -> ScenarioInputCell {
    ScenarioInputCell { r: r.into(), val: val.into(), ..Default::default() }
}

fn session_with(cells: &[&str], sqref: Option<&str>) -> Session {
    let mut s = Session::new();
    s.new_workbook();
    let list = vec![ScenarioDef {
        name: "High".into(),
        locked: true,
        cells: cells.iter().enumerate().map(|(i, r)| input(r, &format!("{}", 100 + i))).collect(),
        ..Default::default()
    }];
    let sc = Scenarios { sqref: sqref.map(str::to_string), list, ..Default::default() };
    Arc::make_mut(&mut s.active_mut().unwrap().wb).sheet_mut(0).unwrap().scenarios = Some(sc);
    s
}

fn scenarios(s: &Session) -> Scenarios {
    s.doc().unwrap().wb.sheets[0].scenarios.clone().expect("scenarios kept")
}

fn addresses(s: &Session) -> Vec<String> {
    scenarios(s).list[0].cells.iter().map(|c| c.r.clone()).collect()
}

#[test]
fn insert_row_moves_changing_and_result_cells() {
    let mut s = session_with(&["C3", "D10", "A1"], Some("H8"));
    s.execute("home.insertRows", json!({"rows": "3:3"})).unwrap();
    assert_eq!(addresses(&s), ["C4", "D11", "A1"]);
    assert_eq!(scenarios(&s).sqref.as_deref(), Some("H9"));
    assert!(scenarios(&s).list[0].cells.iter().all(|c| !c.deleted));
}

#[test]
fn insert_column_moves_changing_cells() {
    let mut s = session_with(&["C3"], None);
    s.execute("home.insertColumns", json!({"cols": "C:C"})).unwrap();
    assert_eq!(addresses(&s), ["D3"]);
}

#[test]
fn delete_row_and_column_move_cells_up_and_left() {
    let mut s = session_with(&["C3"], None);
    s.execute("home.deleteRows", json!({"rows": "2:2"})).unwrap();
    assert_eq!(addresses(&s), ["C2"]);
    let mut s = session_with(&["C3"], None);
    s.execute("home.deleteColumns", json!({"cols": "B:B"})).unwrap();
    assert_eq!(addresses(&s), ["B3"]);
}

#[test]
fn deleted_changing_cell_is_marked_not_dropped() {
    let mut s = session_with(&["C3", "C5"], Some("H3 H8"));
    s.execute("home.deleteRows", json!({"rows": "3:3"})).unwrap();
    let sc = scenarios(&s);
    assert_eq!(sc.list.len(), 1, "the scenario is kept");
    let cells = &sc.list[0].cells;
    assert_eq!(cells.len(), 2, "the deleted input cell is kept");
    assert_eq!((cells[0].r.as_str(), cells[0].deleted, cells[0].val.as_str()), ("C3", true, "100"));
    assert_eq!((cells[1].r.as_str(), cells[1].deleted, cells[1].val.as_str()), ("C4", false, "101"));
    assert_eq!(sc.sqref.as_deref(), Some("H7"));
}

#[test]
fn insert_cells_shift_down_moves_only_that_column() {
    let mut s = session_with(&["C3", "D3"], None);
    s.execute("home.insertCells", json!({"range": "C2", "shift": "down"})).unwrap();
    assert_eq!(addresses(&s), ["C4", "D3"]);
}

#[test]
fn undo_restores_addresses() {
    let mut s = session_with(&["C3"], None);
    s.execute("home.insertRows", json!({"rows": "3:3"})).unwrap();
    assert_eq!(addresses(&s), ["C4"]);
    s.execute("edit.undo", json!({})).unwrap();
    assert_eq!(addresses(&s), ["C3"]);
}

#[test]
fn moved_address_survives_save_and_reopen() {
    let mut s = session_with(&["C3"], None);
    s.execute("home.insertRows", json!({"rows": "3:3"})).unwrap();
    let b64 = s.execute("file.saveBytes", json!({"format": "xlsx"})).unwrap()["base64"].as_str().unwrap().to_string();
    s.execute("file.open", json!({"name": "scenarios.xlsx", "base64": b64})).unwrap();
    assert_eq!(addresses(&s), ["C4"]);
}
