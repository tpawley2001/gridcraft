//! The High contrast display theme: a chrome palette with 7:1 text, chosen like Light and Dark.

use gridcraft_engine::Session;
use gridcraft_ui_egui::theme::{Tokens, contrast};
use gridcraft_ui_egui::{SheetApp, UiState, control};
use serde_json::json;

fn harness(ui: UiState) -> egui_kittest::Harness<'static, SheetApp> {
    let mut session = Session::new();
    session.new_workbook();
    let mut app = crate::common::app(session);
    app.ui = ui;
    let mut h = crate::common::builder().with_size(egui::vec2(1200.0, 800.0)).with_step_dt(1.0 / 60.0).build_ui_state(
        |ui, app: &mut SheetApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        app,
    );
    h.run_steps(4);
    h
}

fn set_mode(h: &mut egui_kittest::Harness<'static, SheetApp>, mode: &str) -> serde_json::Value {
    let ctx = h.ctx.clone();
    let control::Outcome::Done(response) =
        control::handle(h.state_mut(), &ctx, "engine.execute", &json!({"command": "view.theme", "params": {"mode": mode}}))
    else {
        panic!("engine.execute should return a response");
    };
    h.run_steps(2);
    response
}

#[test]
fn high_contrast_palette_meets_aaa_text_and_visible_borders() {
    let t = Tokens::high_contrast();
    let surfaces = [
        ("window", t.window),
        ("ribbon", t.ribbon),
        ("menu", t.menu_bg),
        ("input", t.input_bg),
        ("status bar", t.status_bar),
        ("tab bar", t.tab_bar),
        ("active tab", t.tab_active),
        ("hover", t.hover),
        ("pressed", t.pressed),
    ];
    let mut bad = Vec::new();
    let mut check = |name: String, fg, bg, min: f32| {
        let c = contrast(fg, bg);
        if c < min {
            bad.push(format!("{name}: {c:.2} < {min}"));
        }
    };
    for (name, bg) in surfaces {
        check(format!("text on {name}"), t.text, bg, 7.0);
        check(format!("dim text on {name}"), t.text_dim, bg, 7.0);
        check(format!("accent on {name}"), t.accent_dark, bg, 4.5);
    }
    check("danger on window".into(), t.danger, t.window, 4.5);
    check("on_accent on accent".into(), t.on_accent, t.accent, 7.0);
    check("header text".into(), t.header_text, t.header_bg, 7.0);
    check("cell text".into(), t.cell_text, t.grid_bg, 7.0);
    check("input border".into(), t.input_border, t.input_bg, 3.0);
    check("separator".into(), t.separator, t.window, 3.0);
    check("selection border".into(), t.sel_border, t.grid_bg, 3.0);
    check("gridline".into(), t.gridline, t.grid_bg, 3.0);
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn view_theme_high_contrast_applies_the_palette_and_is_saved() {
    let mut h = harness(UiState::default());
    let response = set_mode(&mut h, "highContrast");
    assert_eq!(response["ok"], true, "{response}");
    assert_eq!(h.state().ui.theme_mode(), "highContrast");
    assert!(!h.state().ui.system_theme);

    let hc = Tokens::high_contrast();
    let visuals = &h.ctx.global_style().visuals;
    assert_eq!(visuals.panel_fill, hc.window);
    assert_eq!(visuals.window_fill, hc.menu_bg);
    assert_eq!(Tokens::get(&h.ctx).window, hc.window);
    assert_eq!(Tokens::get(&h.ctx).text, hc.text);

    // The choice is a saved preference.
    let saved = serde_json::to_value(&h.state().ui).unwrap();
    assert_eq!(saved["highContrast"], true, "{saved}");
    let back: UiState = serde_json::from_value(saved).unwrap();
    assert_eq!(back.theme_mode(), "highContrast");
}

#[test]
fn choosing_light_dark_or_system_leaves_high_contrast() {
    for (mode, expected) in [("light", "light"), ("dark", "dark"), ("system", "system")] {
        let mut h = harness(UiState::default());
        set_mode(&mut h, "highContrast");
        let response = set_mode(&mut h, mode);
        assert_eq!(response["ok"], true, "{response}");
        assert_eq!(h.state().ui.theme_mode(), expected);
        assert!(!h.state().ui.high_contrast);
        assert_ne!(Tokens::get(&h.ctx).window, Tokens::high_contrast().window, "{mode}");
    }
}

#[test]
fn an_old_preferences_file_without_the_field_is_not_high_contrast() {
    let mut saved = serde_json::to_value(UiState::default()).unwrap();
    saved.as_object_mut().unwrap().remove("highContrast");
    let back: UiState = serde_json::from_value(saved).unwrap();
    assert!(!back.high_contrast);
    assert_ne!(back.theme_mode(), "highContrast");
}
