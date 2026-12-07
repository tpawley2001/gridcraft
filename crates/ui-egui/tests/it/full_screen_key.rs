//! Ctrl+Shift+F1 switches full-screen mode on and off: the ribbon and the status bar are hidden
//! while it is on, and the user's own ribbon / status-bar settings come back unchanged, as in Excel.

use egui::os::OperatingSystem;
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable as _;
use gridcraft_engine::Session;
use gridcraft_ui_egui::SheetApp;
use gridcraft_ui_egui::keymap::{Shortcut, lookup};
use serde_json::json;

const CTRL: Modifiers = Modifiers { ctrl: true, command: true, ..Modifiers::NONE };
const CTRL_SHIFT: Modifiers = Modifiers { ctrl: true, command: true, shift: true, ..Modifiers::NONE };
const ALT: Modifiers = Modifiers { alt: true, ..Modifiers::NONE };
const ALT_SHIFT: Modifiers = Modifiers { alt: true, shift: true, ..Modifiers::NONE };

fn harness() -> egui_kittest::Harness<'static, SheetApp> {
    let mut s = Session::new();
    s.new_workbook();
    let mut h = crate::common::os_harness(s, OperatingSystem::Nix);
    h.run_steps(4);
    h
}

#[test]
fn ctrl_shift_f1_runs_the_full_screen_command() {
    assert_eq!(lookup(Key::F1, Some(Key::F1), CTRL_SHIFT, false), Some(Shortcut::Run("view.fullScreen", json!({}))));
}

#[test]
fn the_other_f1_bindings_are_kept() {
    assert_eq!(lookup(Key::F1, Some(Key::F1), CTRL, false), Some(Shortcut::Run("view.collapseRibbon", json!({}))));
    assert_eq!(lookup(Key::F1, Some(Key::F1), ALT, false), Some(Shortcut::Run("insert.chart", json!({}))));
    assert_eq!(lookup(Key::F1, Some(Key::F1), ALT_SHIFT, false), Some(Shortcut::Run("home.insertSheet", json!({}))));
}

#[test]
fn mac_does_not_bind_the_key() {
    let mac_ctrl_shift = Modifiers { ctrl: true, shift: true, ..Modifiers::NONE };
    let mac_cmd_shift = Modifiers { command: true, mac_cmd: true, shift: true, ..Modifiers::NONE };
    for m in [mac_ctrl_shift, mac_cmd_shift] {
        let got = lookup(Key::F1, Some(Key::F1), m, true);
        assert!(!matches!(got, Some(Shortcut::Run("view.fullScreen", _))), "{m:?} gave {got:?}");
    }
}

#[test]
fn the_command_toggles_and_takes_an_explicit_state() {
    let mut h = harness();
    assert!(!h.state().ui.full_screen, "a session starts windowed");
    h.state_mut().run("view.fullScreen", json!({})).unwrap();
    assert!(h.state().ui.full_screen);
    h.state_mut().run("view.fullScreen", json!({"on": true})).unwrap();
    assert!(h.state().ui.full_screen, "on: true while on stays on");
    h.state_mut().run("view.fullScreen", json!({})).unwrap();
    assert!(!h.state().ui.full_screen);
    h.state_mut().run("view.fullScreen", json!({"on": false})).unwrap();
    assert!(!h.state().ui.full_screen, "on: false while off stays off");
}

#[test]
fn full_screen_hides_the_ribbon_and_leaving_shows_it_again() {
    let mut h = harness();
    assert!(h.query_all_by_label("Page Layout").next().is_some(), "the ribbon's tab row is drawn when windowed");
    h.state_mut().run("view.fullScreen", json!({})).unwrap();
    h.run_steps(4);
    assert!(h.query_all_by_label("Page Layout").next().is_none(), "no ribbon tab row in full-screen mode");
    h.state_mut().run("view.fullScreen", json!({})).unwrap();
    h.run_steps(4);
    assert!(h.query_all_by_label("Page Layout").next().is_some(), "the ribbon is back");
}

#[test]
fn the_users_ribbon_and_status_bar_settings_survive_full_screen() {
    for (collapsed, status_bar) in [(false, true), (true, true), (false, false), (true, false)] {
        let mut h = harness();
        h.state_mut().ui.ribbon_collapsed = collapsed;
        h.state_mut().ui.status_bar = status_bar;
        h.run_steps(2);
        h.state_mut().run("view.fullScreen", json!({})).unwrap();
        h.run_steps(4);
        h.state_mut().run("view.fullScreen", json!({})).unwrap();
        h.run_steps(4);
        assert_eq!(h.state().ui.ribbon_collapsed, collapsed, "ribbon_collapsed");
        assert_eq!(h.state().ui.status_bar, status_bar, "status_bar");
        assert!(!h.state().ui.full_screen);
    }
}

#[test]
fn asking_for_a_ribbon_tab_leaves_full_screen() {
    let mut h = harness();
    h.state_mut().run("view.fullScreen", json!({})).unwrap();
    h.run_steps(4);
    h.state_mut().run("ui.ribbonTab", json!({"tab": "Insert"})).unwrap();
    h.run_steps(4);
    assert!(!h.state().ui.full_screen);
    assert_eq!(h.state().ui.ribbon_tab, "Insert");
    assert!(h.query_all_by_label("Page Layout").next().is_some(), "the ribbon is drawn again");
}
