use super::geo::Geo;
use super::interact::{format_painter_apply, object_key};
use super::menus::is_checkbox;
use super::selection::add_mode_move;
use super::{CellRef, Drag, SelectionMode, Sheet, SheetApp, json};

/// Whether something other than the grid owns the keyboard this frame: an editor, a dialog, a
/// message, a menu or another focused widget. Kept out of [`keyboard`] to hold its complexity
/// within the workspace limit.
fn keyboard_elsewhere(app: &SheetApp, ctx: &egui::Context, resp: &egui::Response) -> bool {
    // Focus left on an editor that no longer exists goes back to the grid.
    let stale = [egui::Id::unique("gridcraft.cell_editor"), egui::Id::unique("gridcraft.formula_bar"), crate::text_box::editor_id()];
    let editing = app.editor.is_some() || app.text_box_editor.is_some();
    if !editing && ctx.memory(|m| m.focused()).is_some_and(|f| stale.contains(&f)) {
        resp.request_focus();
    }
    let other_focus = ctx.memory(|m| m.focused()).is_some_and(|f| f != resp.id && (editing || !stale.contains(&f)));
    // An open filter menu owns the keyboard even when a click inside it left focus on nothing (#1516).
    // So do the fill menu (its Esc closes it, not the copy) and the right-drag that opens it (an
    // arrow key would move the selection the menu fills from), and a macro's question.
    editing
        || app.dialog.is_some()
        || other_focus
        || app.message.is_some()
        || app.grid.filter_menu.is_some()
        || app.grid.fill_menu.is_some()
        || matches!(app.grid.drag, Drag::Fill { menu: true, .. })
        || app.macros.question.is_some()
}

/// Excel: F4 repeats the last action on the selection; with nothing to repeat, or with Shift or
/// Alt held, it does nothing.
fn repeat_last_action(app: &mut SheetApp, m: egui::Modifiers) {
    if !m.shift && !m.alt && app.session.last_action.is_some() {
        app.run_or_alert("edit.repeat", json!({}));
        app.grid.ensure_visible = true;
    }
}

/// Whether the grid does not take keys this frame ([`keyboard_elsewhere`]). End mode lasts only
/// while the grid keeps the keyboard and the window its focus.
fn grid_lost_keyboard(app: &mut SheetApp, ctx: &egui::Context, resp: &egui::Response) -> bool {
    if ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::WindowFocused(false)))) {
        app.grid.end_mode = false;
    }
    let elsewhere = keyboard_elsewhere(app, ctx, resp);
    if elsewhere {
        app.grid.end_mode = false;
    }
    elsewhere
}

/// Grid keyboard handling when no text field has focus.
pub(super) fn keyboard(app: &mut SheetApp, ctx: &egui::Context, resp: &egui::Response, geo: &Geo, sh: &Sheet) {
    if grid_lost_keyboard(app, ctx, resp) {
        return;
    }
    if ctx.memory(|m| m.focused()).is_none() {
        resp.request_focus();
    }
    // The grid owns arrows, Tab and Escape (egui would otherwise move focus between widgets).
    ctx.memory_mut(|m| {
        m.set_focus_lock_filter(resp.id, egui::EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true })
    });
    request_grid_ime(app, ctx, resp, geo, sh);
    let events = grid_events(app, ctx, sh);
    // A shortcut key that also types a character (Shift+Space sends Text(" ")) must not start an edit.
    let shortcut_pressed = events.iter().any(|e| {
        matches!(e, egui::Event::Key { pressed: true, modifiers: m, key, .. }
            if !m.alt && (m.ctrl || m.command || (m.shift && *key == egui::Key::Space)))
    });
    // Ctrl/Cmd+Shift+V pastes values. A desktop host may also send its own Paste event for the
    // same key press (it treats any Ctrl/Cmd+V as paste), before or after the key.
    let events_values_key = paste_values_key(ctx, &events);
    let page = ((geo.cells.height() / geo.z) / sh.default_row_height).floor().max(1.0) as i64;
    // Alt shortcuts type their character too on Windows and Linux (Alt+= sends Text("=")): once
    // a shortcut ran, that text must not start an edit over what it just did.
    let mut shortcut_ran = false;
    for (index, ev) in events.iter().cloned().enumerate() {
        // IME events are handled outside the match to keep this loop's complexity down. Any
        // non-commit IME event (preedit, delete-surrounding) falls through to `_ => {}` below.
        if handle_ime_commit(app, &ev, shortcut_pressed, shortcut_ran) {
            return;
        }
        match ev {
            egui::Event::Copy => {
                app.copy_to_clipboard(ctx, "edit.copy");
            }
            egui::Event::Cut => {
                app.copy_to_clipboard(ctx, "edit.cut");
            }
            egui::Event::Paste(text) => paste_event(app, ctx, events_values_key, text),
            // A picture with no text on the clipboard (a screenshot, a browser image) is pasted as
            // a floating picture at the active cell, as Excel does.
            egui::Event::PasteImage(image) => app.paste_color_image(&image),
            // PRIMARY middle-click paste belongs to egui's TextEdit; the grid has no caret to
            // insert text at, so a middle click on a cell is deliberately not a paste.
            egui::Event::MiddleClickPaste { .. } => {}
            egui::Event::Text(_) if shortcut_pressed || shortcut_ran => {}
            // A space on a checkbox cell toggles it (the `Key::Space` arm below). The same key
            // press also arrives as text, and typing text starts editing the cell -- so the cell
            // toggled *and* opened an editor holding a space, which Enter then committed over the
            // checkbox (#1951).
            egui::Event::Text(text) if text == " " && is_checkbox(sh, app) => {}
            egui::Event::Text(mut text) if text.chars().all(|c| !c.is_control()) && !text.is_empty() => {
                // On a slow frame several typed keys arrive together, and the cell editor opened
                // here reads keys only from the next frame on: start the edit with all the text
                // of this frame. Keys that are not typing wait for the next frame (`frame_end`).
                typed_in_frame(events.get(index + 1..).unwrap_or_default(), &mut text);
                seed_editor(app, text);
                return;
            }
            egui::Event::Key { key, physical_key, pressed: true, modifiers: m, repeat } => {
                use egui::Key;
                let Some((key, m)) = end_mode_key(app, ctx, key, m, repeat) else { continue };
                let painting = painter_key(app, key, m);
                let Some(m) = selection_mode_key(app, sh, key, m) else {
                    paint_after_key(app, painting);
                    continue;
                };
                let nudged = object_key(app, sh, key, m);
                if nudged || crate::keymap::dispatch(app, ctx, key, physical_key, m, geo, sh) {
                    shortcut_ran |= !nudged;
                    paint_after_key(app, painting);
                    continue;
                }
                let cmd = m.command;
                let shift = m.shift;
                let mv = |app: &mut SheetApp, dr: i64, dc: i64| move_selection(app, dr, dc, shift, cmd);
                match key {
                    Key::ArrowUp => mv(app, -1, 0),
                    Key::ArrowDown => mv(app, 1, 0),
                    // Arrows follow the screen: on a right-to-left sheet Left goes to the next column.
                    Key::ArrowLeft => mv(app, 0, if sh.right_to_left { 1 } else { -1 }),
                    Key::ArrowRight => mv(app, 0, if sh.right_to_left { -1 } else { 1 }),
                    Key::PageDown if !cmd => mv(app, page, 0),
                    Key::PageUp if !cmd => mv(app, -page, 0),
                    Key::PageDown | Key::PageUp => sheet_key(app, key == Key::PageDown, shift),
                    // Add mode: Home and End move the active cell as arrows do, keeping the selected areas.
                    Key::Home if cmd => {
                        let r = sh.freeze.map(|f| f.0).unwrap_or(0);
                        let c = sh.freeze.map(|f| f.1).unwrap_or(0);
                        let _ = app.session.run("selection.set", json!({"cell": CellRef::new(r, c).a1()}));
                        app.grid.ensure_visible = true;
                    }
                    Key::End if cmd => {
                        let end = sh.used_range().map(|u| u.end).unwrap_or_default();
                        let _ = app.session.run("selection.set", json!({"cell": end.a1()}));
                        app.grid.ensure_visible = true;
                    }
                    Key::Home => {
                        let a = app.session.active().map(|d| d.selection.active).unwrap_or_default();
                        let _ = app.session.run("selection.set", json!({"cell": CellRef::new(a.row, 0).a1()}));
                        app.grid.ensure_visible = true;
                    }
                    // Excel: Enter while a copied range is marked pastes it and ends copy mode.
                    Key::Enter if !m.alt && !m.ctrl && !shift && !cmd && app.session.clipboard.is_some() => {
                        app.run_or_alert("edit.paste", json!({}));
                        app.session.clipboard = None;
                        app.grid.ensure_visible = true;
                    }
                    Key::Enter => {
                        if m.alt || m.ctrl {
                            app.begin_edit(None, false);
                        } else {
                            app.move_after_enter(if shift { -1 } else { 1 }, 0);
                        }
                    }
                    Key::Tab => app.move_after_enter(0, if shift { -1 } else { 1 }),
                    Key::F2 => {
                        app.begin_edit(None, false);
                        if app.editor.is_some() {
                            // The new editor must not see this F2 again (it would switch straight to
                            // Enter mode); the rest of the frame's keys are its own, in order.
                            take_through_f2(ctx, m);
                            return;
                        }
                    }
                    // With an object selected, Delete and Backspace delete it, not the cells.
                    Key::Delete if app.delete_selected_object() => {}
                    Key::Delete => app.run_or_alert("edit.clearContents", json!({})),
                    Key::Backspace if app.delete_selected_object() => {}
                    Key::Backspace => {
                        // Excel for Mac: Delete clears the cell and starts editing it.
                        app.run_or_alert("edit.clearContents", json!({}));
                        if app.session.active().is_some_and(|d| d.selection.is_single_cell()) {
                            app.begin_edit(Some(String::new()), false);
                        }
                    }
                    Key::Escape if app.selected_object.is_some() => app.selected_object = None,
                    Key::Escape => cancel_pending_and_selection_mode(app),
                    Key::Space if !cmd && !shift && is_checkbox(sh, app) => app.run_or_alert("cell.toggleCheckbox", json!({})),
                    // F8 Extend Selection, Shift+F8 Add or Remove Selection: each toggles its mode.
                    Key::F8 if m.alt => {
                        app.open_dialog("macros", json!({}));
                    }
                    Key::F8 if !cmd => toggle_selection_mode(app, shift),
                    Key::F9 => app.run_or_alert("formulas.calculateNow", json!({})),
                    Key::F4 if !cmd => repeat_last_action(app, m),
                    // Ctrl+Shift+letter (⌘⇧letter) runs the macro with that shortcut, unless GridCraft uses it.
                    _ if cmd && shift && !m.alt && crate::macro_ui::run_shortcut(app, key) => {}
                    _ if cmd && !crate::keymap::altgr_text(ctx, m, ctx.os() == egui::os::OperatingSystem::Mac) => {
                        // The same key the English table reads: Ctrl+Shift+, typing `;` is Ctrl+;.
                        let (key, shift) = crate::keymap::us_key(key, physical_key, shift).unwrap_or((key, shift));
                        crate::ribbon::shortcut(app, key, egui::Modifiers { shift, ..m });
                    }
                    _ => {}
                }
                paint_after_key(app, painting);
            }
            _ => {}
        }
    }
}

/// End mode's part of a key press. Plain End turns End mode on or off (a held End toggles once);
/// while it is on, the next key ends it, and an arrow, Shift+arrow or Home is handled as its
/// Ctrl form (Ctrl+arrow, Ctrl+Shift+arrow, Ctrl+End). The key and modifiers to handle the
/// press with, or `None` when End mode took it.
fn end_mode_key(app: &mut SheetApp, ctx: &egui::Context, key: egui::Key, m: egui::Modifiers, repeat: bool) -> Option<(egui::Key, egui::Modifiers)> {
    use egui::Key;
    let plain = !m.alt && !m.ctrl && !m.command && !m.mac_cmd;
    if key == Key::End && plain && !m.shift {
        if !repeat {
            app.grid.end_mode = !app.grid.end_mode;
        }
        return None;
    }
    if !std::mem::take(&mut app.grid.end_mode) || !plain {
        return Some((key, m));
    }
    // The platform's Ctrl: Command on macOS.
    let jump = if ctx.os() == egui::os::OperatingSystem::Mac {
        egui::Modifiers { mac_cmd: true, command: true, ..m }
    } else {
        egui::Modifiers { ctrl: true, command: true, ..m }
    };
    Some(match key {
        Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight => (key, jump),
        Key::Home if !m.shift => (Key::End, jump),
        _ => (key, m),
    })
}

/// Where the selection was before a selection key pressed while the Format Painter is armed:
/// the sheet and the selected areas. `None` when no painter is armed or the key does not move
/// or extend the selection.
type PainterKey = Option<(usize, Vec<super::RangeRef>)>;

fn painter_key(app: &SheetApp, key: egui::Key, m: egui::Modifiers) -> PainterKey {
    use egui::Key;
    if app.session.format_painter.is_none() || app.selected_object.is_some() || m.alt {
        return None;
    }
    let selects = match key {
        Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight => true,
        Key::PageUp | Key::PageDown | Key::Home | Key::End => true,
        Key::Space => m.shift || m.command || m.ctrl,
        _ => false,
    };
    let d = app.session.active().filter(|_| selects)?;
    Some((d.wb.active_sheet(), d.selection.ranges.clone()))
}

/// Excel: with the Format Painter armed, a key that moves or extends the selection pastes the
/// format onto the new selection, the way a click does. A key that changed sheets only moves,
/// and selecting the whole sheet only selects.
fn paint_after_key(app: &mut SheetApp, before: PainterKey) {
    let Some((sheet, ranges)) = before else { return };
    let Some(d) = app.session.active() else { return };
    let now = d.selection.current();
    if d.wb.active_sheet() != sheet || d.selection.ranges == ranges || (now.is_full_rows() && now.is_full_cols()) {
        return;
    }
    format_painter_apply(app);
}

/// Removes this frame's input up to and including the first F2 press with `m`: the key that
/// started the edit, and what came before it, which the grid has already handled.
fn take_through_f2(ctx: &egui::Context, m: egui::Modifiers) {
    ctx.input_mut(|i| {
        let pos = i.events.iter().position(|e| matches!(e, egui::Event::Key { key: egui::Key::F2, pressed: true, modifiers, .. } if *modifiers == m));
        if let Some(pos) = pos {
            i.events.drain(..=pos);
        }
    });
}

/// Open the in-cell editor with typed or committed text and put the caret after it.
fn seed_editor(app: &mut SheetApp, text: String) {
    app.begin_edit(Some(text), false);
    if let Some(ed) = app.editor.as_mut() {
        ed.caret = ed.text.chars().count();
    }
}

/// Seed the editor from a finished composition, if `ev` is one.
///
/// Only `ImeEvent::Commit` is finished text; a preedit is the input method's in-progress
/// spelling and must not seed the editor. `Event::Ime` and `Event::Text` are mutually
/// exclusive for one keystroke, so accepting a commit cannot double-insert a character.
/// Returns whether the caller should stop handling this frame's events.
fn handle_ime_commit(app: &mut SheetApp, ev: &egui::Event, shortcut_pressed: bool, shortcut_ran: bool) -> bool {
    let egui::Event::Ime(egui::ImeEvent::Commit(text)) = ev else { return false };
    if shortcut_pressed || shortcut_ran || text.is_empty() {
        return false;
    }
    seed_editor(app, text.clone());
    true
}

/// Ask the OS to route keystrokes through the input method while the grid owns keyboard input.
///
/// egui enables IME only for a widget that publishes `PlatformOutput::ime` in that frame. The
/// in-cell `TextEdit` opens *after* the grid has consumed the first keystroke, so without this
/// the first key of a CJK composition is delivered as raw `Event::Text` and lands in the cell
/// (Wubi `xta` writes `x` and the input method only ever sees `ta`). The request must be
/// published on every focused frame, not in response to a key: winit applies it at the end of
/// the frame, so a key arriving while IME is still off cannot be recovered.
///
/// `PlatformOutput` is rebuilt every frame, so returning early (an editor, a dialog or another
/// widget taking focus) simply leaves `ime` as `None` and the input method turns off.
fn request_grid_ime(app: &SheetApp, ctx: &egui::Context, resp: &egui::Response, geo: &Geo, sh: &Sheet) {
    if !ctx.memory(|m| m.owns_ime_events(resp.id)) {
        return;
    }
    let Some(d) = app.session.active() else { return };
    let active = d.selection.active;
    let merged = sh.merge_at(active);
    // `begin_edit` refuses a locked cell on a protected sheet. Publishing an IME request for
    // one would let the user compose text that is then discarded, so skip it up front, using
    // the same merged-cell anchor and protection check as `SheetApp::begin_edit`.
    let anchor = merged.map(|m| m.start).unwrap_or(active);
    if app.session.locked_cell_message(d.wb.active_sheet(), anchor).is_some() {
        return;
    }
    // `cell_rect`/`range_rect` are logical coordinates, but `IMEOutput` needs screen ones.
    // On a right-to-left sheet the grid is mirrored, so publishing the logical rect puts the
    // candidate window on the opposite side. After mirroring, `rect.min` is the screen-side
    // start of the cell in both layouts, which is where the caret belongs.
    let rect = match merged {
        Some(m) => geo.mirror_rect(geo.range_rect(sh, m)),
        None => geo.mirror_rect(geo.cell_rect(sh, active)),
    };
    let cursor_rect = egui::Rect::from_min_size(rect.min, egui::vec2(1.0, rect.height()));
    // egui 0.37 identifies an IME context by (owner, generation). The generation must change
    // when this owner gains focus and stay stable for ordinary text and selection updates.
    let gained_focus = resp.gained_focus();
    let generation = ctx.data_mut(|data| {
        let g: &mut u64 = data.get_temp_mut_or_default(egui::Id::unique("gridcraft.grid_ime_generation"));
        if gained_focus || *g == 0 {
            *g = g.wrapping_add(1);
        }
        *g
    });
    ctx.output_mut(|o| {
        o.ime = Some(egui::output::IMEOutput::new(resp.id, generation, egui::IMEPurpose::Normal, rect, cursor_rect));
    });
}

/// The F8 selection modes' part of a key press. Extend mode makes the navigation keys extend from
/// the anchor as if Shift were held; Add mode moves Shift+Home and Ctrl+Shift+End within the area
/// being added, and Home, Ctrl+Home and Ctrl+End move the active cell keeping the areas. The modifiers to handle the key with, or `None` when the key was handled here.
/// Kept out of [`keyboard`] to hold its complexity within the workspace limit.
fn selection_mode_key(app: &mut SheetApp, sh: &Sheet, key: egui::Key, m: egui::Modifiers) -> Option<egui::Modifiers> {
    use egui::Key;
    let navigation =
        matches!(key, Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight | Key::PageUp | Key::PageDown | Key::Home | Key::End);
    let m = if navigation && app.grid.selection_mode == SelectionMode::Extend { egui::Modifiers { shift: true, ..m } } else { m };
    if app.grid.selection_mode == SelectionMode::Add && m.shift && (key == Key::Home || (m.command && key == Key::End)) {
        let from = app.session.active().map(|d| d.selection.moving_end()).unwrap_or_default();
        let to = match (key, m.command) {
            (Key::Home, true) => CellRef::new(0, 0),
            (Key::Home, false) => CellRef::new(from.row, 0),
            (Key::End, true) => sh.used_range().map(|u| u.end).unwrap_or_default(),
            _ => from,
        };
        add_mode_move(app, i64::from(to.row) - i64::from(from.row), i64::from(to.col) - i64::from(from.col), true, false);
        return None;
    }
    if add_mode_home_end(app, sh, key, m.command) {
        return None;
    }
    Some(m)
}

/// An arrow or Page key's move: `selection.move` (extending with Shift, jumping with Ctrl), or in
/// Add mode a move of the active cell that keeps the selected areas.
fn move_selection(app: &mut SheetApp, dr: i64, dc: i64, shift: bool, cmd: bool) {
    let from = app.session.active().map(|d| if shift { d.selection.moving_end() } else { d.selection.active });
    if app.grid.selection_mode == SelectionMode::Add {
        add_mode_move(app, dr, dc, shift, cmd);
        app.grid.reveal_from = from;
        return;
    }
    let _ = app.session.run("selection.move", json!({"dr": dr, "dc": dc, "extend": shift, "jump": cmd}));
    app.grid.ensure_visible = true;
    app.grid.reveal_moving_end = shift;
    app.grid.reveal_from = from;
}

/// Add mode: Home and Ctrl+Home/Ctrl+End move the active cell as the arrows do, keeping the
/// selected areas. Whether the key was one of those (and so was handled).
fn add_mode_home_end(app: &mut SheetApp, sh: &Sheet, key: egui::Key, cmd: bool) -> bool {
    if app.grid.selection_mode != SelectionMode::Add || !(cmd || key == egui::Key::Home) {
        return false;
    }
    let a = app.session.active().map(|d| d.selection.active).unwrap_or_default();
    let to = match key {
        egui::Key::Home if cmd => CellRef::new(sh.freeze.map(|f| f.0).unwrap_or(0), sh.freeze.map(|f| f.1).unwrap_or(0)),
        egui::Key::End => sh.used_range().map(|u| u.end).unwrap_or_default(),
        _ => CellRef::new(a.row, 0),
    };
    add_mode_move(app, i64::from(to.row) - i64::from(a.row), i64::from(to.col) - i64::from(a.col), false, false);
    true
}

/// Esc: what [`cancel_pending`] cancels, and the F8 selection modes end.
fn cancel_pending_and_selection_mode(app: &mut SheetApp) {
    cancel_pending(app);
    let _ = app.run("ui.selectionMode", json!({"mode": "off"}));
}

/// F8 toggles Extend Selection, Shift+F8 Add or Remove Selection.
fn toggle_selection_mode(app: &mut SheetApp, shift: bool) {
    let target = if shift { SelectionMode::Add } else { SelectionMode::Extend };
    let mode = if app.grid.selection_mode == target { SelectionMode::Off } else { target };
    let _ = app.run("ui.selectionMode", json!({"mode": mode.id()}));
}

/// This frame's input events, without those the focused form control took.
/// Whether this frame's events hold a Ctrl+Shift+V (Cmd+Shift+V on a Mac) key press.
fn paste_values_key(ctx: &egui::Context, events: &[egui::Event]) -> bool {
    let mac = ctx.os() == egui::os::OperatingSystem::Mac;
    events.iter().any(|e| {
        matches!(e, egui::Event::Key { key, physical_key, pressed: true, modifiers: m, .. }
            if physical_key.unwrap_or(*key) == egui::Key::V && crate::keymap::is_paste_values(*m, mac))
    })
}

/// A Paste event from the host. With Shift held (Ctrl/Cmd+Shift+V) it pastes values; when the
/// key press itself is in this frame's events, the key already pasted the values and this
/// paired event is dropped, so the cells are not pasted a second time in full.
fn paste_event(app: &mut SheetApp, ctx: &egui::Context, values_key: bool, text: String) {
    app.grid.end_mode = false;
    if values_key {
        return;
    }
    let mac = ctx.os() == egui::os::OperatingSystem::Mac;
    if ctx.input(|i| crate::keymap::is_paste_values(i.modifiers, mac)) {
        app.paste_values(Some(text));
        app.grid.ensure_visible = true;
    } else {
        app.paste_external(text);
    }
}

fn grid_events(app: &mut SheetApp, ctx: &egui::Context, sh: &Sheet) -> Vec<egui::Event> {
    let events = ctx.input(|i| i.events.clone());
    events.into_iter().filter(|ev| !form_control_event(app, sh, ev)).collect()
}

/// Whether the focused form control takes `ev`: arrows, Page Up and Down, Home, End, Space and
/// Enter without Ctrl, Cmd or Alt, and the space a Space press types when it must not start a
/// cell edit: for a button, which Space presses, and on a checkbox cell, which the Space key
/// toggles (a slider or spin button doesn't take Space, so Space on a cell does what it does with
/// no control focused: it toggles a checkbox cell, or its space starts a cell edit like any other
/// character). A key press the control doesn't take goes to the grid, and a focused button gives
/// the keyboard back with it.
fn form_control_event(app: &mut SheetApp, sh: &Sheet, ev: &egui::Event) -> bool {
    match ev {
        egui::Event::Text(text) => {
            text == " "
                && app.selected_object.is_none()
                && app.grid.focused_control.is_some()
                && (crate::form_controls::focused_button(app, sh) || is_checkbox(sh, app))
        }
        egui::Event::Key { key, pressed: true, repeat, modifiers: m, .. } => {
            if !m.command && !m.ctrl && !m.alt && crate::form_controls::key(app, sh, *key, *repeat) {
                return true;
            }
            crate::form_controls::key_to_grid(app, sh);
            false
        }
        _ => false,
    }
}

/// Appends to `text` the characters typed in `rest` (the events after the one that started the
/// edit) up to the first key that is not typing.
fn typed_in_frame(rest: &[egui::Event], text: &mut String) {
    for later in rest {
        match later {
            egui::Event::Text(t) if t.chars().all(|c| !c.is_control()) => text.push_str(t),
            e if ends_typing(e) => break,
            _ => {}
        }
    }
}

/// Where a frame's keyboard input ends (`SheetApp::pace_keys`): before the first key that is
/// not typing if something was typed earlier in the frame, else before the first typing after
/// the keys that are not (each with the character it typed, if any: Shift+Space). Keys that are
/// not typing are read in order within a frame, so a run of them (F2 then an arrow, a shortcut
/// then the host's paste for it) stays together. `None` when the frame takes all its events.
pub(crate) fn frame_end(events: &[egui::Event]) -> Option<usize> {
    let first = events.iter().position(ends_typing)?;
    if events.iter().take(first).any(|e| matches!(e, egui::Event::Text(_) | egui::Event::Ime(_))) {
        return Some(first);
    }
    // Whether a Text event here is the character of the key before it (Shift+Space).
    let mut own_text = false;
    for (n, e) in events.iter().enumerate().skip(first) {
        match e {
            e if ends_typing(e) => own_text = true,
            egui::Event::Text(_) if own_text => {}
            e if is_typing(e) => return Some(n),
            _ => own_text = false,
        }
    }
    None
}

/// Typing that a run of keys that are not typing ends at: a character, an input-method event, or
/// the press of a key that types one.
fn is_typing(e: &egui::Event) -> bool {
    matches!(e, egui::Event::Text(_) | egui::Event::Ime(_) | egui::Event::Key { pressed: true, .. })
}

/// Events that [`frame_end`] may hold for the next frame: the keyboard's. Pointer and window
/// events stay in their frame, since egui has already taken the pointer's state from them.
pub(crate) fn is_keyboard_event(e: &egui::Event) -> bool {
    matches!(
        e,
        egui::Event::Key { .. }
            | egui::Event::Text(_)
            | egui::Event::Ime(_)
            | egui::Event::Paste(_)
            | egui::Event::PasteImage(_)
            | egui::Event::Copy
            | egui::Event::Cut
    )
}

/// A key press that is not typing (an editing, moving or function key, or a shortcut), or a
/// clipboard command.
fn ends_typing(e: &egui::Event) -> bool {
    match e {
        egui::Event::Key { key, pressed: true, modifiers: m, .. } => {
            ((m.ctrl || m.command) && !m.alt) || (m.shift && *key == egui::Key::Space) || !types_text(*key)
        }
        egui::Event::Paste(_) | egui::Event::PasteImage(_) | egui::Event::Copy | egui::Event::Cut => true,
        _ => false,
    }
}

/// Whether a key press is typing (its character comes as a Text event) rather than an editing,
/// moving or function key.
fn types_text(key: egui::Key) -> bool {
    use egui::Key;
    !matches!(
        key,
        Key::Enter
            | Key::Tab
            | Key::Escape
            | Key::Backspace
            | Key::Delete
            | Key::Insert
            | Key::ArrowUp
            | Key::ArrowDown
            | Key::ArrowLeft
            | Key::ArrowRight
            | Key::Home
            | Key::End
            | Key::PageUp
            | Key::PageDown
            | Key::F1
            | Key::F2
            | Key::F3
            | Key::F4
            | Key::F5
            | Key::F6
            | Key::F7
            | Key::F8
            | Key::F9
            | Key::F10
            | Key::F11
            | Key::F12
    )
}
/// Esc with nothing else to dismiss drops the pending copy and the Format Painter. An open Quick
/// Analysis popup owns the key: it closes and the pending copy stays.
fn cancel_pending(app: &mut SheetApp) {
    if app.grid.quick_analysis.open.take().is_none() {
        app.session.clipboard = None;
        app.session.format_painter = None;
    }
}

/// Ctrl+Page Down / Page Up switch to the next / previous sheet; with Shift they select it too
/// (extend the sheet group).
fn sheet_key(app: &mut SheetApp, down: bool, shift: bool) {
    let id = match (down, shift) {
        (true, false) => "sheet.next",
        (false, false) => "sheet.previous",
        (true, true) => "sheet.groupNext",
        (false, true) => "sheet.groupPrevious",
    };
    app.run_or_alert(id, json!({}));
}
