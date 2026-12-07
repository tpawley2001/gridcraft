//! Ctrl+F5 restores, Ctrl+F9 minimizes and Ctrl+F10 maximizes or restores the workbook window
//! (Windows and Linux key bindings), as in Excel.

use egui::{Key, Modifiers};
use gridcraft_ui_egui::keymap::{Shortcut, lookup};
use serde_json::json;

const CTRL: Modifiers = Modifiers { ctrl: true, command: true, ..Modifiers::NONE };
const CTRL_ALT: Modifiers = Modifiers { ctrl: true, command: true, alt: true, ..Modifiers::NONE };

fn key(k: Key, m: Modifiers) -> Option<Shortcut> {
    lookup(k, Some(k), m, false)
}

#[test]
fn ctrl_f5_restores_the_window() {
    assert_eq!(key(Key::F5, CTRL), Some(Shortcut::Run("ui.window.maximize", json!({"on": false}))));
}

#[test]
fn ctrl_f9_minimizes_the_window() {
    assert_eq!(key(Key::F9, CTRL), Some(Shortcut::Run("ui.window.minimize", json!({}))));
}

#[test]
fn ctrl_f10_maximizes_or_restores_the_window() {
    assert_eq!(key(Key::F10, CTRL), Some(Shortcut::Run("ui.window.maximize", json!({"toggle": true}))));
}

#[test]
fn existing_function_key_bindings_are_kept() {
    assert_eq!(key(Key::F9, CTRL_ALT), Some(Shortcut::Run("formulas.calculateNow", json!({}))));
    assert_eq!(key(Key::F9, Modifiers::SHIFT), Some(Shortcut::Run("formulas.calculateSheet", json!({}))));
    assert_eq!(key(Key::F10, Modifiers::SHIFT), Some(Shortcut::ContextMenu));
    assert_eq!(key(Key::F5, Modifiers::SHIFT), Some(Shortcut::Dialog("find", json!({}))));
    assert_eq!(key(Key::F5, Modifiers::NONE), Some(Shortcut::Dialog("goTo", json!({}))));
}

#[test]
fn mac_keeps_these_keys_off_the_window_commands() {
    let mac_ctrl = Modifiers { ctrl: true, ..Modifiers::NONE };
    let mac_cmd = Modifiers { command: true, mac_cmd: true, ..Modifiers::NONE };
    for m in [mac_ctrl, mac_cmd] {
        for k in [Key::F5, Key::F9, Key::F10] {
            let got = lookup(k, Some(k), m, true);
            assert!(!matches!(got, Some(Shortcut::Run("ui.window.maximize" | "ui.window.minimize", _))), "{k:?} {m:?} gave {got:?}");
        }
    }
}
