//! Ctrl+F6 / Ctrl+Shift+F6 run `window.next` (Windows and Linux key bindings), as in Excel.

use egui::{Key, Modifiers};
use gridcraft_ui_egui::keymap::{Shortcut, lookup};
use serde_json::json;

const CTRL: Modifiers = Modifiers { ctrl: true, command: true, ..Modifiers::NONE };
const CTRL_SHIFT: Modifiers = Modifiers { ctrl: true, command: true, shift: true, ..Modifiers::NONE };

#[test]
fn ctrl_f6_runs_window_next_and_ctrl_shift_f6_runs_it_backwards() {
    assert_eq!(lookup(Key::F6, Some(Key::F6), CTRL, false), Some(Shortcut::Run("window.next", json!({}))));
    assert_eq!(lookup(Key::F6, Some(Key::F6), CTRL_SHIFT, false), Some(Shortcut::Run("window.next", json!({"previous": true}))));
}

#[test]
fn plain_and_shift_f6_are_not_window_switching() {
    // F6 / Shift+F6 are Excel's pane and ribbon cycling: not part of this change.
    for m in [Modifiers::NONE, Modifiers::SHIFT] {
        let got = lookup(Key::F6, Some(Key::F6), m, false);
        assert!(!matches!(got, Some(Shortcut::Run("window.next", _))), "{m:?} gave {got:?}");
    }
}
