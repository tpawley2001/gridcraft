//! Workbook font changes keep the grid painted (from storytold/gridcraft#4720 and #4722).

use super::super::{Services, Session};
use super::{SheetApp, theme};

/// A test app with a new workbook and default services.
fn app() -> SheetApp {
    let mut session = Session::new();
    session.new_workbook();
    SheetApp::new(session, Services::default())
}

/// One headless pass; a test has no renderer for the texture atlas delta.
fn ui_pass(ctx: &egui::Context, raw: egui::RawInput, f: impl FnMut(&mut egui::Ui)) -> egui::FullOutput {
    let mut out = ctx.run_ui(raw, f);
    out.textures_delta.clear();
    out
}

fn raw_with_size(size: egui::Vec2) -> egui::RawInput {
    egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)), ..Default::default() }
}

#[test]
/// A new cell format in a font the set already binds (bold, another size) keeps the font set:
/// rebuilding it rebuilds the glyph atlas and skips a frame's paint, a visible flash.
fn a_new_format_in_a_bound_font_keeps_the_font_set() {
    let ctx = egui::Context::default();
    ctx.set_fonts(theme::font_definitions());
    let mut app = app();
    app.fonts_ready = true;
    app.fonts_set = true;
    app.rebind_workbook_fonts(&ctx);
    app.fonts_rebind = false;
    app.session.execute("home.bold", serde_json::json!({ "range": "A1" })).unwrap();
    app.rebind_workbook_fonts(&ctx);
    assert!(!app.fonts_rebind, "bold text in the same font needs no new font set");
}

#[test]
/// A workbook-font change (a file whose fonts the set doesn't bind yet) still paints the formula
/// bar and grid that frame, in the active set; its new families count as bound a frame later,
/// once egui has made the set live. Skipping the paint flashed them blank.
fn a_workbook_font_change_still_paints_the_grid() {
    let ctx = egui::Context::default();
    ctx.set_fonts(theme::font_definitions());
    let mut app = app();
    app.fonts_ready = true;
    app.fonts_set = true;
    let _ = ctx.run_logic(&egui::RawInput::default(), |ctx| app.logic(ctx));
    let _ = ui_pass(&ctx, raw_with_size(egui::vec2(900.0, 700.0)), |ui| app.ui(ui));

    // Fonts bound for another workbook: this one needs a new set.
    app.fonts_bound = vec!["Another Workbook's Font".into()];
    app.fonts_seen = (u64::MAX, u64::MAX);
    app.rebind_workbook_fonts(&ctx);
    assert!(app.fonts_rebind && app.fonts_bound_next.is_some(), "the new set waits for the next pass");

    app.perf.grid_ms = -1.0;
    let _ = ui_pass(&ctx, raw_with_size(egui::vec2(900.0, 700.0)), |ui| app.ui(ui));
    assert!(app.perf.grid_ms >= 0.0, "the grid is painted while the new set waits");

    let _ = ctx.run_logic(&egui::RawInput::default(), |ctx| app.logic(ctx));
    assert!(!app.fonts_rebind && app.fonts_bound_next.is_none(), "the new set's families are bound once it is live");
}
