use super::{Dialog, Key, SheetApp, json, vec2};

/// One command the search box lists for a query.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Match {
    pub id: String,
    pub label: String,
    /// The ribbon path, joined with " › ".
    pub menu: String,
    /// The keyboard shortcut on this platform, if the command has one.
    pub shortcut: Option<String>,
}

/// The enabled commands whose label or id contains `query` (ignoring ASCII case), in catalog
/// order, at most 40. An empty query lists the first 40. The dialog and `ui.search` share it.
pub(crate) fn matches(session: &gridcraft_engine::Session, query: &str, mac: bool) -> Vec<Match> {
    let q = query.to_ascii_lowercase();
    session
        .commands()
        .into_iter()
        .filter(|c| c.enabled)
        .filter(|c| q.is_empty() || c.label.to_ascii_lowercase().contains(&q) || c.id.to_ascii_lowercase().contains(&q))
        .map(|c| Match { id: c.id.to_string(), label: c.label.to_string(), menu: c.menu.join(" › "), shortcut: c.shortcut_for_platform(mac) })
        .take(40)
        .collect()
}

/// Shows enabled commands and their shortcuts from engine metadata.
pub(super) fn command_search(app: &mut SheetApp, ui: &mut egui::Ui, d: &mut Dialog, confirm: &mut bool) {
    let (down, up, home, end, pgup, pgdn) = ui.input_mut(|i| {
        (
            i.consume_key(egui::Modifiers::NONE, Key::ArrowDown),
            i.consume_key(egui::Modifiers::NONE, Key::ArrowUp),
            i.consume_key(egui::Modifiers::CTRL, Key::Home),
            i.consume_key(egui::Modifiers::CTRL, Key::End),
            i.consume_key(egui::Modifiers::NONE, Key::PageUp),
            i.consume_key(egui::Modifiers::NONE, Key::PageDown),
        )
    });
    let width = ui.available_width();
    let r = ui.add(egui::TextEdit::singleline(&mut d.search).desired_width(width).hint_text("Type a command, e.g. freeze, chart, bold…"));

    if !d.focus_initialized {
        r.request_focus();
        d.focus_initialized = true;
    }

    let mac = ui.ctx().os() == egui::os::OperatingSystem::Mac;
    let cmds: Vec<(String, String, String, Option<String>)> =
        matches(&app.session, &d.search, mac).into_iter().map(|m| (m.id, m.label, m.menu, m.shortcut)).collect();

    let last = cmds.len().saturating_sub(1);

    let row_h = ui.spacing().interact_size.y.max(20.0);
    let row_step = row_h + ui.spacing().item_spacing.y;

    const LIST_HEIGHT: f32 = 320.0;

    let page_size = ((LIST_HEIGHT / row_step).floor() as usize).saturating_sub(1).max(1);

    if down {
        d.list_index = (d.list_index + 1).min(last);
    }
    if up {
        d.list_index = d.list_index.saturating_sub(1);
    }
    if pgdn {
        d.list_index = (d.list_index + page_size).min(last);
    }
    if pgup {
        d.list_index = d.list_index.saturating_sub(page_size);
    }
    if home {
        d.list_index = 0;
    }
    if end {
        d.list_index = last;
    }

    d.list_index = d.list_index.min(last);

    egui::ScrollArea::vertical().max_height(LIST_HEIGHT).auto_shrink([true, false]).show(ui, |ui| {
        let scroll_area_width = ui.available_width();
        for (i, (id, label, menu, shortcut)) in cmds.iter().enumerate() {
            let text = match shortcut {
                Some(keys) => format!("{label}  ({keys})    {menu}"),
                None => format!("{label}    {menu}"),
            };
            let r = ui.add(egui::Button::selectable(i == d.list_index, text.clone()).truncate().min_size(vec2(scroll_area_width, 20.0)));

            if (down || up || home || end || pgup || pgdn) && i == d.list_index && !ui.clip_rect().contains_rect(r.rect) {
                r.scroll_to_me(Some(if down || end || pgdn { egui::Align::Max } else { egui::Align::Min }));
            }

            if r.clicked() {
                d.list_index = i;
                *confirm = true;
            }

            r.on_hover_text(format!("{text}\n{id}"));
        }
    });
    if ui.input(|i| i.key_pressed(Key::Enter)) {
        *confirm = true;
    }
    if *confirm && let Some((id, ..)) = cmds.get(d.list_index) {
        let id = id.clone();
        app.dialog = None;
        app.run_or_alert(&id, json!({}));
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value as Json, json};

    fn app() -> crate::SheetApp {
        let mut session = gridcraft_engine::Session::new();
        session.new_workbook();
        crate::SheetApp::new(session, Default::default())
    }

    fn ids(found: &Json) -> Vec<&str> {
        found.as_array().map(|a| a.iter().filter_map(|m| m.get("id").and_then(Json::as_str)).collect()).unwrap_or_default()
    }

    #[test]
    fn ui_search_lists_what_the_box_lists_and_opens_nothing() {
        let mut app = app();
        let found = app.run("ui.search", json!({"query": "BOLD", "mac": false})).unwrap();
        let box_ids: Vec<String> = super::matches(&app.session, "bold", false).into_iter().map(|m| m.id).collect();
        assert!(ids(&found).contains(&"home.bold"), "case-insensitive match on the label or id: {found}");
        assert_eq!(ids(&found), box_ids.iter().map(String::as_str).collect::<Vec<_>>(), "same matcher as the dialog");
        let bold = found.as_array().and_then(|a| a.iter().find(|m| m["id"] == "home.bold")).cloned().unwrap_or_default();
        assert!(bold["label"].as_str().is_some_and(|l| !l.is_empty()));
        assert!(bold["shortcut"].as_str().is_some_and(|s| s.contains('B')), "the Windows shortcut comes with the match: {bold}");
        assert!(app.dialog.is_none(), "no dialog opens");
    }

    #[test]
    fn ui_search_with_no_match_is_empty() {
        let mut app = app();
        let found = app.run("ui.search", json!({"query": "zzqqxx-no-such-command"})).unwrap();
        assert_eq!(found, json!([]));
    }
}
