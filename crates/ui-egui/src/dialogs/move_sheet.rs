use super::{Dialog, Json, json};
use crate::SheetApp;

/// The value of `targetWorkbook` for (new book).
const NEW_BOOK: &str = "new";

/// The open workbooks the To book list offers: id, title and sheet names.
fn books(app: &SheetApp) -> Vec<(u64, String, Vec<String>)> {
    app.session.documents().iter().map(|d| (d.uid, d.display_title(), d.wb.sheets.iter().map(|s| s.name.clone()).collect())).collect()
}

/// Opens Move or Copy for the sheet `params.sheet` names (a name or an index; else the active
/// sheet), in its own workbook, before itself, as Excel does.
pub(super) fn open(app: &SheetApp, params: &Json, d: &mut Dialog) {
    let Some(doc) = app.session.active() else { return };
    let source = match params.get("sheet") {
        Some(Json::String(name)) => doc.wb.sheet_index(name),
        Some(v) => v.as_u64().and_then(|i| usize::try_from(i).ok()).filter(|i| *i < doc.wb.sheets.len()),
        None => None,
    }
    .unwrap_or_else(|| doc.wb.active_sheet());
    if let Some(s) = params.get("sheet") {
        d.values.insert("sheet".into(), s.clone());
    }
    d.values.insert("sourceDoc".into(), json!(doc.uid));
    d.values.insert("sourceSheetIndex".into(), json!(source));
    d.values.insert("targetWorkbook".into(), json!(doc.uid));
    d.values.insert("before".into(), json!(source));
    d.values.insert("copy".into(), json!(false));
    d.values.insert("to".into(), json!(source));
}

/// The `sheet.move` parameters for the dialog's choices: `to` is where the sheet lands in the
/// chosen book's list, which for a move within its own book is counted without the sheet.
pub(super) fn params(d: &Dialog) -> Json {
    let mut v = d.values.clone();
    let source = v.get("sourceDoc").and_then(Json::as_u64);
    let target = v.get("targetWorkbook").cloned().unwrap_or(Json::Null);
    if target.as_u64().is_some() && target.as_u64() == source {
        v.remove("targetWorkbook");
    }
    for k in ["sourceDoc", "sourceSheetIndex", "before"] {
        v.remove(k);
    }
    Json::Object(v)
}

/// Works out `to` from the selected Before sheet entry (`None`: (move to end)).
fn place(d: &mut Dialog, before: Option<usize>, count: usize) {
    let same = d.values.get("targetWorkbook").and_then(Json::as_u64).is_some_and(|t| Some(t) == d.values.get("sourceDoc").and_then(Json::as_u64));
    let copy = d.values.get("copy").and_then(Json::as_bool).unwrap_or(false);
    let source = d.values.get("sourceSheetIndex").and_then(Json::as_u64).and_then(|i| usize::try_from(i).ok()).unwrap_or(0);
    let at = before.unwrap_or(count);
    let to = if same && !copy && at > source { at - 1 } else { at };
    d.values.insert("before".into(), before.map_or(Json::Null, |b| json!(b)));
    d.values.insert("to".into(), json!(to));
}

/// Home › Format › Move or Copy Sheet: To book (the open workbooks and (new book)), Before
/// sheet (the chosen book's sheets and (move to end)), Create a copy.
pub(super) fn move_sheet(app: &SheetApp, ui: &mut egui::Ui, d: &mut Dialog, confirm: &mut bool, open: &mut bool) {
    let lang = crate::i18n::current(ui.ctx());
    let books = books(app);
    let target = d.values.get("targetWorkbook").cloned().unwrap_or(Json::Null);
    let new_book = target.as_str() == Some(NEW_BOOK);
    let chosen = target.as_u64().and_then(|uid| books.iter().find(|(id, ..)| *id == uid));
    let sheets: Vec<String> = chosen.map(|(_, _, s)| s.clone()).unwrap_or_default();
    let before = d.values.get("before").and_then(Json::as_u64).and_then(|b| usize::try_from(b).ok());
    ui.label(egui::RichText::new(lang.tr("Move selected sheets")).strong());
    let book_label = ui.label(lang.tr("To book:"));
    let shown = if new_book { lang.tr("(new book)").to_string() } else { chosen.map(|(_, t, _)| t.clone()).unwrap_or_default() };
    let mut pick: Option<Json> = None;
    craft_ui::ComboBox::from_id_salt("moveSheetBook")
        .selected_text(shown)
        .width(300.0)
        .show_ui(ui, |ui| {
            for (uid, title, _) in &books {
                if ui.selectable_label(target.as_u64() == Some(*uid), title.as_str()).clicked() {
                    pick = Some(json!(uid));
                }
            }
            if ui.selectable_label(new_book, lang.tr("(new book)")).clicked() {
                pick = Some(json!(NEW_BOOK));
            }
        })
        .response
        .labelled_by(book_label.id);
    if let Some(p) = pick.filter(|p| *p != target) {
        let count = p.as_u64().and_then(|uid| books.iter().find(|(id, ..)| *id == uid)).map_or(0, |(_, _, s)| s.len());
        d.values.insert("targetWorkbook".into(), p);
        // Another book's list starts at its first sheet, as Excel's does.
        place(d, (count > 0).then_some(0), count);
    }
    ui.label(lang.tr("Before sheet:"));
    if !new_book {
        let end = lang.tr("(move to end)").to_string();
        egui::ScrollArea::vertical().id_salt("moveSheetBefore").max_height(180.0).auto_shrink([false, true]).show(ui, |ui| {
            ui.set_width(300.0);
            let entries = sheets.iter().map(String::as_str).enumerate().map(|(i, s)| (Some(i), s)).chain(std::iter::once((None, end.as_str())));
            for (i, text) in entries {
                let on = before == i;
                let r = ui.add(egui::Button::selectable(on, text).truncate().min_size(egui::vec2(300.0, 0.0)));
                r.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListItem, true, on, text));
                if r.clicked() {
                    place(d, i, sheets.len());
                }
                if r.double_clicked() {
                    *confirm = true;
                }
            }
        });
    }
    let mut copy = d.values.get("copy").and_then(Json::as_bool).unwrap_or(false);
    if ui.checkbox(&mut copy, lang.tr("Create a copy")).changed() {
        d.values.insert("copy".into(), json!(copy));
        let before = d.values.get("before").and_then(Json::as_u64).and_then(|b| usize::try_from(b).ok());
        place(d, if new_book { Some(0) } else { before }, sheets.len());
    }
    buttons(ui, confirm, open);
}

/// OK (also Enter) and Cancel, named as their visible words.
fn buttons(ui: &mut egui::Ui, confirm: &mut bool, open: &mut bool) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let lang = crate::i18n::current(ui.ctx());
            let t = crate::theme::Tokens::get(ui.ctx());
            let size = egui::vec2(72.0, 0.0);
            let ok = ui.add(egui::Button::new(egui::RichText::new(lang.tr("OK")).color(t.on_accent)).fill(t.accent).min_size(size));
            if ok.clicked() || ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                *confirm = true;
            }
            if ui.add(egui::Button::new(lang.tr("Cancel")).min_size(size)).clicked() {
                *open = false;
            }
        })
    });
}
