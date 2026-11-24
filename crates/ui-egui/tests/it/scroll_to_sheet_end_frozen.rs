//! Scrolled as far as possible, the last column and row end at the cell area's right and bottom
//! edges, with and without frozen panes, at any zoom (#3065).

use gridcraft_engine::core::{MAX_COLS, MAX_ROWS};

#[test]
fn last_line_meets_the_cell_area_edge_with_frozen_panes() {
    for freeze in [false, true] {
        let mut h = crate::support::blank_harness(4);
        if freeze {
            h.state_mut().session.execute("view.freezePanes", serde_json::json!({"cell": "C3"})).expect("freeze");
        }
        for zoom in [100u32, 70, 200] {
            h.state_mut().session.execute("view.zoom", serde_json::json!({"percent": zoom})).expect("view.zoom");
            h.run_steps(30);
            h.state_mut().view_mut().unwrap().scroll = egui::vec2(1.0e9, 1.0e9);
            h.run_steps(10);
            let app = h.state();
            let sheet = app.session.active().unwrap().wb.active().unwrap();
            let geo = app.grid.geo.as_ref().unwrap();
            assert_eq!(geo.fc > 0, freeze, "freeze {freeze}: frozen columns");
            let scroll = app.view().scroll;
            let z = f64::from(geo.z);
            // Computed in f64: the sheet is taller than f32 resolves to a pixel.
            let right = f64::from(geo.cells.left() + geo.frozen_w)
                + (sheet.col_left(MAX_COLS) as f64 - sheet.col_left(geo.fc) as f64 - f64::from(scroll.x)) * z;
            let bottom =
                f64::from(geo.cells.top() + geo.frozen_h) + (sheet.row_top(MAX_ROWS) as f64 - sheet.row_top(geo.fr) as f64 - f64::from(scroll.y)) * z;
            // One sheet unit of f32 scroll rounding at this distance, plus a pixel.
            let tol = 1.0 + z * f64::from(f32::EPSILON) * f64::from(scroll.y.abs().max(scroll.x.abs()));
            let (edge_r, edge_b) = (f64::from(geo.cells.right()), f64::from(geo.cells.bottom()));
            assert!((right - edge_r).abs() <= tol, "freeze {freeze} zoom {zoom}: last column ends at {right}, cell area at {edge_r}");
            assert!((bottom - edge_b).abs() <= tol, "freeze {freeze} zoom {zoom}: last row ends at {bottom}, cell area at {edge_b}");
        }
    }
}
