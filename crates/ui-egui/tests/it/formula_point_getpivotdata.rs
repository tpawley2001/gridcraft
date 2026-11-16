//! Generate GetPivotData: in formula point mode, clicking a PivotTable value cell inserts a
//! GETPIVOTDATA formula instead of its reference; with the option off it inserts the reference.

use egui::{Event, Modifiers, PointerButton, Pos2};
use gridcraft_engine::Session;
use gridcraft_engine::core::CellRef;
use gridcraft_ui_egui::{SheetApp, grid::Geo};
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

/// A Region × Product report of Sum of Sales on Sheet2 at A3:E8 (East is row 5, Apples column B).
fn harness() -> Harness {
    let mut s = Session::new();
    s.new_workbook();
    let rows = json!([
        ["Region", "Product", "Units", "Sales"],
        ["East", "Apples", 10, 100],
        ["West", "Apples", 5, 50],
        ["East", "Pears", 8, 120],
        ["North", "Pears", 2, 30],
        ["West", "Plums", 7, 70],
        ["East", "Plums", 4, 60]
    ]);
    s.execute("range.setValues", json!({"range": "A1", "values": rows})).unwrap();
    s.execute("selection.set", json!({"range": "A1"})).unwrap();
    s.execute("insert.pivotTable", json!({})).unwrap();
    s.execute("pivot.addField", json!({"field": "Region", "area": "rows"})).unwrap();
    s.execute("pivot.addField", json!({"field": "Product", "area": "columns"})).unwrap();
    s.execute("pivot.addField", json!({"field": "Sales", "area": "values"})).unwrap();
    s.execute("sheet.activate", json!({"sheet": "Sheet2"})).unwrap();
    s.execute("selection.set", json!({"range": "H12"})).unwrap();
    let mut h = crate::common::builder().with_size(egui::vec2(1200.0, 800.0)).build_ui_state(
        |ui, app: &mut SheetApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        crate::common::app(s),
    );
    h.run_steps(4);
    h.state_mut().begin_edit(Some("=".into()), false);
    h.run_steps(2);
    h
}

fn point(h: &Harness, a1: &str) -> Pos2 {
    let app = h.state();
    let sheet = app.session.active().unwrap().wb.active().unwrap();
    Geo::new(sheet, app.grid.rect.unwrap(), app.view().scroll).cell_rect(sheet, CellRef::parse(a1).unwrap()).center()
}

fn click(h: &mut Harness, cell: &str) {
    let pos = point(h, cell);
    h.input_mut().events.push(Event::PointerMoved(pos));
    h.run_steps(1);
    for pressed in [true, false] {
        h.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
        h.run_steps(1);
    }
    h.run_steps(2);
}

fn text(h: &Harness) -> String {
    h.state().editor.as_ref().map(|e| e.text.clone()).unwrap_or_default()
}

#[test]
fn clicking_a_value_cell_inserts_getpivotdata_and_a_second_click_replaces_it() {
    let mut h = harness();
    click(&mut h, "B5");
    assert_eq!(text(&h), "=GETPIVOTDATA(\"Sum of Sales\",$A$3,\"Region\",\"East\",\"Product\",\"Apples\")");
    click(&mut h, "E8");
    assert_eq!(text(&h), "=GETPIVOTDATA(\"Sum of Sales\",$A$3)");
    // A label cell is pointed at by reference, replacing the formula.
    click(&mut h, "A5");
    assert_eq!(text(&h), "=A5");
}

#[test]
fn with_the_option_off_a_value_cell_click_inserts_the_reference() {
    let mut h = harness();
    assert_eq!(h.state_mut().run("options.generateGetPivotData", json!({"on": false})).unwrap(), json!({"on": false}));
    click(&mut h, "B5");
    assert_eq!(text(&h), "=B5");
}
