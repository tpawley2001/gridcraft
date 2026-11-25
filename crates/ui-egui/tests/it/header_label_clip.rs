//! Column letters and row numbers are cut at their own header's edges: a column or row too small
//! for its label never draws over its neighbours' headers, as in Excel.

use egui::Shape;
use gridcraft_engine::Session;
use gridcraft_engine::core::CellRef;
use gridcraft_ui_egui::{SheetApp, grid::Geo};
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn harness() -> Harness {
    let mut s = Session::new();
    s.new_workbook();
    // Columns C:H are 6 px wide and rows 3:8 are 5 px high: both smaller than their labels.
    s.execute("home.columnWidth", json!({"cols": "C:H", "width": 6})).unwrap();
    s.execute("home.rowHeight", json!({"rows": "3:8", "height": 5})).unwrap();
    s.execute("selection.set", json!({"range": "M20"})).unwrap();
    let mut h = crate::common::builder().with_size(egui::vec2(1200.0, 800.0)).build_ui_state(
        |ui, app: &mut SheetApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        crate::common::app(s),
    );
    h.run_steps(4);
    h
}

/// Painted text shapes whose text is `label`: (anchor position, clip rect).
fn labels(h: &Harness, label: &str) -> Vec<(egui::Pos2, egui::Rect)> {
    h.output()
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.job.text == label => Some((t.pos, s.clip_rect)),
            _ => None,
        })
        .collect()
}

#[test]
fn narrow_column_letters_are_cut_at_their_own_column() {
    let h = harness();
    let app = h.state();
    let sheet = app.session.active().unwrap().wb.active().unwrap();
    let geo = Geo::new(sheet, app.grid.rect.unwrap(), app.view().scroll);
    let top = geo.cell_rect(sheet, CellRef::parse("A1").unwrap()).top();
    for (col, letter) in ["C", "D", "E", "F", "G", "H"].iter().enumerate() {
        let r = geo.cell_rect(sheet, CellRef::new(0, col as u32 + 2));
        // The letter painted in the column header (above row 1).
        let found: Vec<_> = labels(&h, letter).into_iter().filter(|(p, _)| p.y < top).collect();
        assert!(!found.is_empty(), "column {letter}'s letter is painted");
        for (_, clip) in found {
            assert!(
                clip.left() >= r.left() - 0.5 && clip.right() <= r.right() + 0.5,
                "column {letter}: clip {clip:?} stays within the column {:?}..{:?}",
                r.left(),
                r.right()
            );
        }
    }
}

#[test]
fn low_row_numbers_are_cut_at_their_own_row() {
    let h = harness();
    let app = h.state();
    let sheet = app.session.active().unwrap().wb.active().unwrap();
    let geo = Geo::new(sheet, app.grid.rect.unwrap(), app.view().scroll);
    let left = geo.cell_rect(sheet, CellRef::parse("A1").unwrap()).left();
    for row in 3u32..=8 {
        let r = geo.cell_rect(sheet, CellRef::new(row - 1, 0));
        let number = row.to_string();
        // The number painted in the row header (left of column A).
        let found: Vec<_> = labels(&h, &number).into_iter().filter(|(p, _)| p.x < left).collect();
        assert!(!found.is_empty(), "row {row}'s number is painted");
        for (_, clip) in found {
            assert!(
                clip.top() >= r.top() - 0.5 && clip.bottom() <= r.bottom() + 0.5,
                "row {row}: clip {clip:?} stays within the row {:?}..{:?}",
                r.top(),
                r.bottom()
            );
        }
    }
}

#[test]
fn wide_enough_headers_still_show_their_whole_label() {
    let h = harness();
    // Untouched column B and row 2 still paint their labels.
    let app = h.state();
    let sheet = app.session.active().unwrap().wb.active().unwrap();
    let geo = Geo::new(sheet, app.grid.rect.unwrap(), app.view().scroll);
    let a1 = geo.cell_rect(sheet, CellRef::parse("A1").unwrap());
    assert!(labels(&h, "B").iter().any(|(p, _)| p.y < a1.top()), "column B's letter is painted");
    assert!(labels(&h, "2").iter().any(|(p, _)| p.x < a1.left()), "row 2's number is painted");
}
