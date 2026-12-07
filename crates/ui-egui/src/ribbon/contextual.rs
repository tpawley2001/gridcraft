use super::controls::{act, anchor_keytip, control_keytip, invoke, keytip, menu_items, popup_command, sep, theme_colors};
use super::galleries::{paint_table_swatch, table_gallery};
use super::{
    Color32, Icon, Sense, SheetApp, Stroke, StrokeKind, Tokens, Ui, big_button, color_palette, icon_button, json, keytip_table, small_button, vec2,
};
use gridcraft_engine::model::ShapeKind;

/// Draws the Table Design tab: rename, resize, remove duplicates, convert to range, slicer, table options and the style strip.
pub(super) fn table_design(app: &mut SheetApp, ui: &mut Ui) {
    let Some((tname, header, totals, banded, banded_c, first, last, filter, style)) = app.session.active().and_then(|d| {
        let sh = d.wb.active()?;
        let t = sh.table_at(d.selection.active)?;
        Some((t.name.clone(), t.header_row, t.totals_row, t.banded_rows, t.banded_cols, t.first_col, t.last_col, t.filter_button, t.style.clone()))
    }) else {
        return;
    };
    ui.vertical(|ui| {
        ui.label(egui::RichText::new("Table Name:").small());
        let field = egui::Id::unique(("gridcraft.table_name", &tname));
        if let Some(name) = crate::widgets::committed_text(ui, field, &tname, Some(120.0))
            && name != tname
        {
            act(app, "table.rename", json!({"table": tname, "name": name}));
        }
    });
    let __k = big_button(ui, Icon::Table, "Resize\nTable", "Resize Table", false);
    control_keytip(app, ui, &__k, "dialog:tableResize");
    if __k.clicked() {
        app.open_dialog("tableResize", json!({}));
    }
    sep(ui);
    let __k = big_button(ui, Icon::Duplicates, "Remove\nDuplicates", "Remove Duplicates", false);
    control_keytip(app, ui, &__k, "data.removeDuplicates");
    if __k.clicked() {
        act(app, "data.removeDuplicates", json!({}));
    }
    let __k = big_button(ui, Icon::Table, "Convert\nto Range", "Convert to Range", false);
    control_keytip(app, ui, &__k, "table.convertToRange");
    if __k.clicked() {
        act(app, "table.convertToRange", json!({"table": tname}));
    }
    sep(ui);
    if big_button(ui, Icon::Filter, "Insert\nSlicer", "Insert Slicer", false).clicked() {
        act(app, "table.insertSlicer", json!({"table": tname}));
    }
    sep(ui);
    ui.vertical(|ui| {
        for (label, cmd, v) in
            [("Header Row", "table.headerRow", header), ("Total Row", "table.totalRow", totals), ("Banded Rows", "table.bandedRows", banded)]
        {
            let mut on = v;
            if ui.checkbox(&mut on, label).changed() {
                act(app, cmd, json!({"table": tname, "on": on}));
            }
        }
    });
    ui.vertical(|ui| {
        // Excel keeps the Filter Button box disabled and unchecked while the table has no header row.
        let mut on = filter && header;
        let resp = ui.add_enabled(header, egui::Checkbox::new(&mut on, "Filter Button"));
        if resp.changed() {
            act(app, "table.filterButton", json!({"table": tname, "on": on}));
        }
    });
    ui.vertical(|ui| {
        for (label, cmd, v) in [
            ("First Column", "table.firstColumn", first),
            ("Last Column", "table.lastColumn", last),
            ("Banded Columns", "table.bandedColumns", banded_c),
        ] {
            let mut on = v;
            if ui.checkbox(&mut on, label).changed() {
                act(app, cmd, json!({"table": tname, "on": on}));
            }
        }
    });
    sep(ui);
    table_style_strip(app, ui, &tname, &style);
}

/// The first page of Excel's Table Styles gallery, drawn in the ribbon. The More arrow opens the
/// full gallery (Light, Medium, Dark) as a popup.
const RIBBON_TABLE_STYLES: [&str; 7] =
    ["TableStyleLight1", "TableStyleLight2", "TableStyleLight3", "TableStyleLight4", "TableStyleLight5", "TableStyleLight6", "TableStyleLight7"];

fn table_style_strip(app: &mut SheetApp, ui: &mut Ui, tname: &str, current: &str) {
    let t = Tokens::get(ui.ctx());
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        // Borrow the workbook only while painting; the session must be free for `act` afterwards.
        let clicked = {
            let Some(d) = app.session.active() else { return };
            let wb = &d.wb;
            let mut clicked = None;
            for name in RIBBON_TABLE_STYLES {
                let (r, resp) = ui.allocate_exact_size(vec2(52.0, 40.0), Sense::click());
                paint_table_swatch(ui, r, wb, name);
                if name == current {
                    ui.painter().rect_stroke(r.expand(2.5), 2.0, Stroke::new(2.0, t.accent), StrokeKind::Outside);
                }
                if resp.hovered() {
                    ui.painter().rect_stroke(r.expand(1.0), 2.0, Stroke::new(2.0, Color32::from_rgb(0xE8, 0x7D, 0x2B)), StrokeKind::Outside);
                }
                if resp.on_hover_text(name).clicked() {
                    clicked = Some(name);
                }
            }
            clicked
        };
        if let Some(name) = clicked {
            act(app, "table.style", json!({"table": tname, "style": name}));
        }
        let more = icon_button(ui, Icon::Chevron, t.text_dim, "More Table Styles", vec2(18.0, 40.0));
        anchor_keytip(app, ui, &more, &["table.style"]);
        egui::Popup::menu(&more).show(|ui| table_gallery(app, ui, "table.style"));
    });
}

pub(super) fn chart_design(app: &mut SheetApp, ui: &mut Ui) {
    let Some(id) = app.selected_chart() else { return };
    let ae = big_button(ui, Icon::Chart, "Add Chart\nElement", "Add Chart Element", true);
    for sequence in keytip_table::group_extension(app.keytips.prefix().unwrap_or_default(), &["chart.set"]) {
        keytip(app, ui, sequence, ae.rect.center_bottom());
    }
    egui::Popup::menu(&ae).show(|ui| {
        menu_items(
            app,
            ui,
            &[
                ("Legend: Bottom", "chart.set", json!({"chart": id, "legend": "bottom"})),
                ("Legend: Right", "chart.set", json!({"chart": id, "legend": "right"})),
                ("Legend: Top", "chart.set", json!({"chart": id, "legend": "top"})),
                ("Legend: None", "chart.set", json!({"chart": id, "legend": "none"})),
                ("-", "", json!(null)),
                ("Data Labels: Show", "chart.set", json!({"chart": id, "dataLabels": true})),
                ("Data Labels: None", "chart.set", json!({"chart": id, "dataLabels": false})),
                ("Data Table: With Legend Keys", "chart.addElement", json!({"chart": id, "element": "dataTable", "dataTableKeys": true})),
                ("Data Table: No Legend Keys", "chart.addElement", json!({"chart": id, "element": "dataTable", "dataTableKeys": false})),
                ("Data Table: None", "chart.addElement", json!({"chart": id, "element": "dataTable", "on": false})),
                ("Gridlines: Show", "chart.set", json!({"chart": id, "gridlines": true})),
                ("Gridlines: None", "chart.set", json!({"chart": id, "gridlines": false})),
            ],
        );
    });
    let __k = big_button(ui, Icon::Redo, "Switch\nRow/Column", "Switch Row/Column", false);
    control_keytip(app, ui, &__k, "chart.switchRowColumn");
    if __k.clicked() {
        act(app, "chart.switchRowColumn", json!({"chart": id}));
    }
    if big_button(ui, Icon::Table, "Select\nData", "Select Data", false).clicked() {
        app.open_dialog("selectData", json!({"chart": id}));
    }
    let ct = big_button(ui, Icon::ChartBar, "Change\nChart Type", "Change Chart Type", true);
    for sequence in keytip_table::group_extension(
        app.keytips.prefix().unwrap_or_default(),
        &["column", "bar", "line", "area", "pie", "doughnut", "scatter", "radar", "waterfall", "funnel", "treemap"],
    ) {
        keytip(app, ui, sequence, ct.rect.center_bottom());
    }
    egui::Popup::menu(&ct).show(|ui| {
        for (label, k, s) in [
            ("Clustered Column", "column", ""),
            ("Stacked Column", "column", "stacked"),
            ("Bar", "bar", ""),
            ("Line", "line", "markers"),
            ("Area", "area", ""),
            ("Pie", "pie", ""),
            ("Doughnut", "doughnut", ""),
            ("Scatter", "scatter", ""),
            ("Radar", "radar", ""),
            ("Pareto", "pareto", ""),
            ("Waterfall", "waterfall", ""),
            ("Funnel", "funnel", ""),
            ("Treemap", "treemap", ""),
            ("3-D Surface", "surface", ""),
            ("Wireframe 3-D Surface", "surfaceWireframe", ""),
            ("Contour", "contour", ""),
            ("Wireframe Contour", "contourWireframe", ""),
        ] {
            if ui.button(label).clicked() {
                act(app, "chart.set", json!({"chart": id, "type": k, "subtype": s}));
            }
        }
    });
    if big_button(ui, Icon::Settings, "Format\nPane", "Format Chart pane", false).clicked() {
        app.grid.pane = Some("formatChart".into());
    }
    let __k = big_button(ui, Icon::TextBox, "Chart\nTitle", "Edit chart title", false);
    control_keytip(app, ui, &__k, "chartTitle");
    if __k.clicked() {
        app.open_dialog("chartTitle", json!({"chart": id}));
    }
    let __k = big_button(ui, Icon::Delete, "Delete\nChart", "Delete chart", false);
    control_keytip(app, ui, &__k, "chart.delete");
    if __k.clicked() {
        act(app, "chart.delete", json!({"chart": id}));
        app.selected_object = None;
    }
}

/// Picture Format (a picture selected): Crop puts crop handles on it (Enter or Escape when done),
/// Reset Crop shows the whole picture again.
pub(super) fn picture_format(app: &mut SheetApp, ui: &mut Ui) {
    let Some(id) = app.selected_image() else { return };
    let cropped =
        app.session.active().and_then(|d| d.wb.active()).and_then(|sh| sh.images.iter().find(|im| im.id == id)).is_some_and(|im| im.is_cropped());
    let crop = big_button(
        ui,
        Icon::Picture,
        "Crop",
        "Crop: drag the crop handles to cut the picture, or drag inside it to move it under its frame (Enter when done)",
        false,
    );
    control_keytip(app, ui, &crop, "picture.crop");
    if crop.clicked() {
        crate::picture_crop::toggle(app);
    }
    let reset = ui.add_enabled_ui(cropped, |ui| big_button(ui, Icon::Picture, "Reset\nCrop", "Show the whole picture again", false)).inner;
    if reset.clicked() {
        app.crop = None;
        act(app, "picture.crop", json!({"id": id, "reset": true}));
    }
}

/// The outline weights of Shape Format › Shape Outline › Weight, in points.
const OUTLINE_WEIGHTS: [(&str, f64); 9] =
    [("¼ pt", 0.25), ("½ pt", 0.5), ("¾ pt", 0.75), ("1 pt", 1.0), ("1½ pt", 1.5), ("2¼ pt", 2.25), ("3 pt", 3.0), ("4½ pt", 4.5), ("6 pt", 6.0)];

/// Shape Format (a shape, text box or WordArt selected): Shape Fill and Shape Outline (colour,
/// none, weight), then the Arrange commands for the shape.
pub(super) fn shape_format(app: &mut SheetApp, ui: &mut Ui) {
    let Some(id) = app.selected_shape() else { return };
    let Some(kind) = app.session.active().and_then(|d| d.wb.active()).and_then(|sh| sh.shapes.iter().find(|s| s.id == id)).map(|s| s.kind) else {
        return;
    };
    let line = matches!(kind, ShapeKind::Line | ShapeKind::Arrow);
    let colors = theme_colors(app);
    ui.vertical(|ui| {
        // Shape Styles: a line has no inside, so Shape Fill is greyed out for it, as in Excel.
        let fill = ui.add_enabled_ui(!line, |ui| small_button(ui, Icon::Fill, "Shape Fill", "Shape Fill: fill the shape with a colour", true)).inner;
        control_keytip(app, ui, &fill, "shape.setFill");
        let forced = !line && invoke(app, "shape.setFill");
        egui::Popup::menu(&fill)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .open_memory(popup_command(forced, fill.clicked()))
            .show(|ui| {
                if let Some(c) = color_palette(ui, &colors, "No Fill") {
                    act(app, "shape.setFill", json!({"id": id, "color": c}));
                    ui.close();
                }
            });
        let outline = small_button(ui, Icon::Pen, "Shape Outline", "Shape Outline: the colour and weight of the shape's outline", true);
        control_keytip(app, ui, &outline, "shape.setOutline");
        let forced = invoke(app, "shape.setOutline");
        egui::Popup::menu(&outline)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .open_memory(popup_command(forced, outline.clicked()))
            .show(|ui| {
                if let Some(c) = color_palette(ui, &colors, "No Outline") {
                    act(app, "shape.setOutline", json!({"id": id, "color": c}));
                    ui.close();
                }
                ui.separator();
                let lang = app.ui.language;
                ui.menu_button(lang.tr("Weight"), |ui| {
                    for (label, pt) in OUTLINE_WEIGHTS {
                        if ui.button(label).clicked() {
                            act(app, "shape.setOutline", json!({"id": id, "weight": pt}));
                            ui.close();
                        }
                    }
                });
            });
    });
    sep(ui);
    // Arrange: the same commands the Selection Pane and Page Layout key tips run.
    let obj = json!({"kind": "shape", "id": id});
    ui.vertical(|ui| {
        let forward = small_button(ui, Icon::ChevronUp, "Bring Forward", "Bring Forward: move the shape in front of one object", true);
        control_keytip(app, ui, &forward, "arrange.bringForward");
        egui::Popup::menu(&forward).show(|ui| {
            menu_items(
                app,
                ui,
                &[
                    ("Bring Forward", "arrange.bringForward", obj.clone()),
                    ("Bring to Front", "arrange.bringForward", json!({"kind": "shape", "id": id, "toFront": true})),
                ],
            );
        });
        let backward = small_button(ui, Icon::Chevron, "Send Backward", "Send Backward: move the shape behind one object", true);
        control_keytip(app, ui, &backward, "arrange.sendBackward");
        egui::Popup::menu(&backward).show(|ui| {
            menu_items(
                app,
                ui,
                &[
                    ("Send Backward", "arrange.sendBackward", obj.clone()),
                    ("Send to Back", "arrange.sendBackward", json!({"kind": "shape", "id": id, "toBack": true})),
                ],
            );
        });
        let pane = small_button(ui, Icon::SheetList, "Selection Pane", "Selection Pane: list the objects on this sheet", false);
        control_keytip(app, ui, &pane, "arrange.selectionPane");
        if pane.clicked() {
            app.open_dialog("selectionPane", json!({}));
        }
    });
    ui.vertical(|ui| {
        // Align and Group act on two or more objects; only one can be selected so far.
        let several = "Select two or more objects to align or group them (only one object can be selected at a time so far)";
        ui.add_enabled_ui(false, |ui| {
            small_button(ui, Icon::AlignLeft, "Align", several, true);
            small_button(ui, Icon::Group, "Group", several, true);
        });
        let rotate = small_button(ui, Icon::Orientation, "Rotate", "Rotate: turn the shape 90°", false);
        control_keytip(app, ui, &rotate, "arrange.rotate");
        if rotate.clicked() {
            act(app, "arrange.rotate", obj.clone());
        }
    });
}
