//! Floating objects slide under frozen panes instead of covering them, as Excel: an object anchored
//! in the scrolling pane is clipped at the freeze line and does not take presses on the frozen cells;
//! one anchored in the frozen rows or columns is not cut at the freeze line.
//! From storytold/gridcraft#1333 by marcoarnulfo.

use std::io::Cursor;

use egui::{Rect, Shape, TextureId, pos2, vec2};
use gridcraft_engine::Session;
use gridcraft_engine::core::CellRef;
use gridcraft_engine::model::ObjKind;
use gridcraft_ui_egui::grid::{DISPLAY_SCALE, Geo};
use gridcraft_ui_egui::{Services, SheetApp, chartview};
use serde_json::json;

fn png() -> Vec<u8> {
    let image = image::RgbaImage::from_fn(120, 60, |x, _| if x < 60 { image::Rgba([24, 150, 110, 255]) } else { image::Rgba([62, 104, 204, 255]) });
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

fn harness() -> egui_kittest::Harness<'static, SheetApp> {
    let mut session = Session::new();
    session.new_workbook();
    let mut h = crate::common::builder().with_size(vec2(1200.0, 800.0)).build_ui_state(
        |ui, app: &mut SheetApp| {
            app.logic(&ui.ctx().clone());
            app.ui(ui);
        },
        crate::common::prepare(SheetApp::new(session, Services::default())),
    );
    h.run_steps(4);
    h
}

/// Every textured mesh painted (the pictures): its bounds and its clip rect.
fn image_meshes(h: &egui_kittest::Harness<'static, SheetApp>) -> Vec<(Rect, Rect)> {
    h.output()
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            Shape::Mesh(mesh) if mesh.texture_id != TextureId::default() => {
                let mut bounds = Rect::NOTHING;
                for vertex in &mesh.vertices {
                    bounds.extend_with(vertex.pos);
                }
                Some((bounds, shape.clip_rect))
            }
            _ => None,
        })
        .collect()
}

fn geo(h: &egui_kittest::Harness<'static, SheetApp>) -> Geo {
    h.state().grid.geo.clone().expect("grid painted")
}

#[test]
fn pictures_slide_under_the_frozen_top_row() {
    let mut h = harness();
    let base64 = gridcraft_engine::io::base64_encode(&png());
    h.state_mut().run("view.freezeTopRow", json!({})).unwrap();
    h.state_mut().run("insert.picture", json!({"base64": base64, "at": "B5", "width": 120, "height": 60})).unwrap();
    let (frozen_h, scroll) = {
        let sheet = h.state().session.active().unwrap().wb.active().unwrap();
        (sheet.row_height(0), (sheet.row_top(4) - sheet.row_top(1)) as f32 + 10.0)
    };
    // Scrolled so the picture's top 10 points are under the frozen row and the rest below it.
    h.state_mut().view_mut().unwrap().scroll.y = scroll;
    h.run_steps(6);
    let cells = h.state().grid.cells_rect.unwrap();
    let split = cells.top() + frozen_h * DISPLAY_SCALE;
    let meshes = image_meshes(&h);
    assert_eq!(meshes.len(), 1);
    assert!(meshes[0].0.top() < split, "the picture must reach under the frozen row: {:?}", meshes[0].0);
    assert!(meshes[0].1.top() >= split - 0.01, "the picture must be clipped below the frozen row: {:?}", meshes[0].1);

    // A press on the frozen row over the hidden part reaches the cell, not the picture.
    let g = geo(&h);
    let x = meshes[0].0.center().x;
    {
        let app = h.state();
        let sheet = app.session.active().unwrap().wb.active().unwrap();
        assert!(chartview::hit(app, &g, sheet, pos2(x, split - 3.0)).is_none());
        let below = chartview::hit(app, &g, sheet, pos2(x, split + 3.0)).expect("the picture below the freeze line");
        assert_eq!(below.0.kind, ObjKind::Image);
    }

    // A picture anchored in the frozen row stays whole, also where it reaches below the freeze line.
    h.state_mut().run("insert.picture", json!({"base64": base64, "at": "F1", "width": 120, "height": 60})).unwrap();
    h.run_steps(6);
    let frozen = image_meshes(&h).into_iter().find(|(r, _)| r.left() > meshes[0].0.right()).expect("frozen picture painted");
    assert!((frozen.0.top() - cells.top()).abs() < 0.5, "{frozen:?}");
    assert!(frozen.0.bottom() > split, "{frozen:?}");
    assert!(frozen.1.contains_rect(frozen.0), "a picture in the frozen row is not cut at the freeze line: {frozen:?}");
}

#[test]
fn shapes_slide_under_the_frozen_first_column() {
    let mut h = harness();
    h.state_mut().run("view.freezeFirstColumn", json!({})).unwrap();
    h.state_mut().run("insert.shape", json!({"kind": "rectangle", "at": "D3", "width": 150, "height": 60, "fill": "FF0000"})).unwrap();
    let (frozen_w, scroll) = {
        let sheet = h.state().session.active().unwrap().wb.active().unwrap();
        (sheet.col_width(0), (sheet.col_left(3) - sheet.col_left(1)) as f32 + 20.0)
    };
    // Scrolled so the shape's left 20 points are under the frozen column.
    h.state_mut().view_mut().unwrap().scroll.x = scroll;
    h.run_steps(6);
    let cells = h.state().grid.cells_rect.unwrap();
    let split = cells.left() + frozen_w * DISPLAY_SCALE;
    let g = geo(&h);
    let app = h.state();
    let sheet = app.session.active().unwrap().wb.active().unwrap();
    let r = chartview::object_rect(&g, sheet, sheet_shape(sheet)).expect("shape rect");
    assert!(r.left() < split - 5.0, "the shape must reach under the frozen column: {r:?}");
    let y = r.center().y;
    assert!(chartview::hit(app, &g, sheet, pos2(split - 3.0, y)).is_none(), "a press on the frozen column reaches the cell");
    assert_eq!(chartview::hit(app, &g, sheet, pos2(split + 3.0, y)).map(|o| o.0.kind), Some(ObjKind::Shape));
    // Nothing of the shape is painted over the frozen column.
    let red = h
        .output()
        .shapes
        .iter()
        .filter(|s| matches!(&s.shape, Shape::Rect(rs) if rs.fill == egui::Color32::from_rgb(255, 0, 0)))
        .map(|s| s.clip_rect)
        .collect::<Vec<_>>();
    assert!(!red.is_empty(), "the shape's fill is painted");
    assert!(red.iter().all(|c| c.left() >= split - 0.01), "clipped at the freeze line: {red:?}");
}

fn sheet_shape(sheet: &gridcraft_engine::model::Sheet) -> gridcraft_engine::model::ObjRef {
    gridcraft_engine::model::ObjRef::new(ObjKind::Shape, sheet.shapes[0].id)
}

#[test]
fn without_frozen_panes_objects_use_the_whole_cell_area() {
    let mut h = harness();
    h.run_steps(2);
    let g = geo(&h);
    for c in [CellRef::new(0, 0), CellRef::new(4, 1), CellRef::new(200, 30)] {
        assert_eq!(g.object_area(c), g.cells);
    }
    h.state_mut().run("view.freezePanes", json!({"cell": "C3"})).unwrap();
    h.run_steps(4);
    let g = geo(&h);
    assert_eq!(g.object_area(CellRef::new(0, 0)), g.cells);
    let scrolling = g.object_area(CellRef::new(5, 5));
    assert!((scrolling.left() - (g.cells.left() + g.frozen_w)).abs() < 0.01);
    assert!((scrolling.top() - (g.cells.top() + g.frozen_h)).abs() < 0.01);
    assert_eq!(scrolling.max, g.cells.max);
    let in_frozen_rows = g.object_area(CellRef::new(1, 5));
    assert_eq!(in_frozen_rows.top(), g.cells.top());
    assert!((in_frozen_rows.left() - (g.cells.left() + g.frozen_w)).abs() < 0.01);
}
