use super::{Key, Language, Modifiers, SheetApp, Ui, dim, i18n, json, section, vec2};

/// Excel's File › Options page: General (display theme, interface language, user name and Show formula bar),
/// Editing (AutoComplete, calculated columns in tables, automatically insert a decimal point) and Save (the autosave checkbox toggling `app.ui.autosave`), plus Formulas
/// (calculation mode, iterative calculation and Generate GetPivotData) and the display options for this workbook (sheet
/// tabs and scroll bars) when a document is active, and last the defaults for new workbooks. Theme, language, formula
/// bar, AutoComplete and calculation changes run their commands through `run_or_alert`; calculation
/// settings are saved with the workbook.
pub(super) fn options(app: &mut SheetApp, ui: &mut Ui) {
    let lang = app.ui.language;
    section(ui, lang, "Options|General");
    general_options(app, ui, lang);
    ui.add_space(6.0);
    let mut formula_bar = app.session.prefs.formula_bar;
    if ui.checkbox(&mut formula_bar, lang.tr("Show formula bar")).changed() {
        app.run_or_alert("view.formulaBar", json!({"on": formula_bar}));
    }
    let mut pirate_speak = app.ui.pirate_speak;
    if ui.checkbox(&mut pirate_speak, lang.tr("Pirate speak (greeting and flavour text only)")).changed() {
        app.run_or_alert("options.pirateSpeak", json!({"on": pirate_speak}));
    }
    let mut highlight_row = app.ui.highlight_active_row;
    if ui.checkbox(&mut highlight_row, lang.tr("Highlight the active cell's row")).changed() {
        app.run_or_alert("options.highlightActiveRow", json!({"on": highlight_row}));
    }
    ui.add_space(18.0);
    section(ui, lang, "Options|Editing");
    let mut autocomplete = app.ui.autocomplete;
    if ui.checkbox(&mut autocomplete, lang.tr("Enable AutoComplete for cell values")).changed() {
        app.run_or_alert("options.autoComplete", json!({"on": autocomplete}));
    }
    let mut fill_tables = app.session.prefs.fill_table_formulas;
    if ui.checkbox(&mut fill_tables, lang.tr("Fill formulas in tables to create calculated columns")).changed() {
        app.run_or_alert("options.fillTableFormulas", json!({"on": fill_tables}));
    }
    fixed_decimal_options(app, ui, lang);
    ui.add_space(18.0);
    section(ui, lang, "Options|Proofing");
    for (key, mut on, label) in [
        ("twoInitialCaps", app.ui.auto_correct.two_initial_caps, "Correct TWo INitial CApitals"),
        ("sentenceCaps", app.ui.auto_correct.sentence_caps, "Capitalize first letter of sentences"),
        ("dayNames", app.ui.auto_correct.day_names, "Capitalize names of days"),
        ("capsLock", app.ui.auto_correct.caps_lock, "Correct accidental use of cAPS LOCK key"),
        ("replaceText", app.ui.auto_correct.replace_text, "Replace text as you type"),
    ] {
        if ui.checkbox(&mut on, lang.tr(label)).changed() {
            app.run_or_alert("options.autoCorrect", json!({(key): on}));
        }
    }
    if ui.button(lang.tr("AutoCorrect Options...")).clicked() {
        app.run_or_alert("ui.dialog", json!({"name": "autoCorrect"}));
    }
    ui.add_space(18.0);
    section(ui, lang, "Options|Save");
    let mut autosave = app.ui.autosave;
    if ui.checkbox(&mut autosave, lang.tr("Save .xlsx workbooks automatically after every change")).changed() {
        app.toggle_autosave();
    }
    ui.add_space(18.0);
    section(ui, lang, "Custom Lists");
    custom_lists(app, ui, lang);
    #[cfg(not(target_arch = "wasm32"))]
    agents_options(app, ui, lang);
    workbook_options(app, ui, lang);
    // Last on the page so the per-workbook sections above keep their place.
    ui.add_space(18.0);
    new_workbook_options(app, ui, lang);
}

/// The sections that apply to the active workbook (display options and Formulas); nothing without one.
fn workbook_options(app: &mut SheetApp, ui: &mut Ui, lang: Language) {
    let Some((calc, view, date1904)) =
        app.session.active().map(|d| (d.wb.calc.clone(), d.wb.view, d.wb.date_system == gridcraft_engine::core::DateSystem::D1904))
    else {
        return;
    };
    ui.add_space(18.0);
    // Excel's Advanced › Display options for this workbook: saved with the workbook (#3101).
    section(ui, lang, "Display options for this workbook");
    for (on, label, id) in [
        (view.show_horizontal_scroll, "Show horizontal scroll bar", "view.showHorizontalScrollBar"),
        (view.show_vertical_scroll, "Show vertical scroll bar", "view.showVerticalScrollBar"),
        (view.show_sheet_tabs, "Show sheet tabs", "view.showSheetTabs"),
    ] {
        let mut on = on;
        if ui.checkbox(&mut on, lang.tr(label)).changed() {
            app.run_or_alert(id, json!({"on": on}));
        }
    }
    ui.add_space(18.0);
    section(ui, lang, "Display options for this worksheet");
    let mut page_breaks = app.session.active().and_then(|d| d.wb.active().map(|s| s.show_page_breaks)).unwrap_or(false);
    if ui.checkbox(&mut page_breaks, lang.tr("Show page breaks")).changed() {
        app.run_or_alert("view.showPageBreaks", json!({"on": page_breaks}));
    }
    ui.add_space(18.0);
    section(ui, lang, "Formulas");
    ui.label(lang.tr("Workbook calculation"));
    calc_options(app, ui, lang, &calc, date1904);
    ui.add_space(6.0);
    dim(ui, lang.tr("Calculation settings are saved with the workbook."));
    ui.add_space(10.0);
    ui.label(lang.tr("Working with formulas"));
    let mut generate = app.ui.generate_getpivotdata;
    if ui.checkbox(&mut generate, lang.tr("Use GetPivotData functions for PivotTable references")).changed() {
        app.run_or_alert("options.generateGetPivotData", json!({"on": generate}));
    }
}

/// The Agents section: the shared Agents page over the saved agent settings, with the suite's
/// `AI-MCP` flag (the ArtCraft Launcher's switch decides; the page has no switch of its own).
/// A change runs `options.agents`, which saves it where `gridcraft-cli mcp` reads it.
#[cfg(not(target_arch = "wasm32"))]
fn agents_options(app: &mut SheetApp, ui: &mut Ui, lang: Language) {
    use craft_automation::agents::AgentSettings;
    use craft_automation::ui::agents::AgentsPage;
    use craft_ui::patterns::preferences::SettingsDraft;
    const PAGE: &str = "integrations";
    let Some(agents) = app.agents.as_ref().filter(|a| a.mcp_flag()) else { return };
    let (settings, status) = (agents.settings().clone(), agents.status().clone());
    ui.add_space(18.0);
    section(ui, lang, "Agents");
    let mut draft = SettingsDraft::default();
    if draft.replace(&json!({ PAGE: &settings })).is_err() {
        return;
    }
    let out = AgentsPage::new(PAGE, &mut draft, &status).mcp_flag(true).show(ui);
    if !out.changed {
        return;
    }
    let Some(next) = draft.get::<AgentSettings>(PAGE).filter(|next| *next != settings) else { return };
    app.run_or_alert(
        "options.agents",
        json!({"controlPort": next.control_port, "readRoot": next.read_root, "writeRoot": next.write_root, "whenAppClosed": next.when_app_closed}),
    );
}

/// The display theme and interface language controls of the General section.
fn general_options(app: &mut SheetApp, ui: &mut Ui, lang: Language) {
    egui::Grid::new("backstage_options_general").num_columns(2).spacing(vec2(18.0, 10.0)).show(ui, |ui| {
        let label = ui.label(lang.tr("Display theme"));
        let mode = app.ui.theme_mode();
        let current = match mode {
            "system" => "System",
            "dark" => "Dark",
            "highContrast" => "High contrast",
            _ => "Light",
        };
        egui::ComboBox::from_id_salt("backstage_theme")
            .width(160.0)
            .selected_text(lang.tr(current))
            .show_ui(ui, |ui| {
                for (value, label) in [("system", "System"), ("light", "Light"), ("dark", "Dark"), ("highContrast", "High contrast")] {
                    if ui.selectable_label(mode == value, lang.tr(label)).clicked() {
                        app.run_or_alert("view.theme", json!({"mode": value}));
                    }
                }
            })
            .response
            .labelled_by(label.id);
        ui.end_row();
        let label = ui.label(lang.tr("Interface language"));
        egui::ComboBox::from_id_salt("backstage_language")
            .width(160.0)
            .selected_text(lang.name())
            .show_ui(ui, |ui| {
                for l in i18n::Language::for_picker() {
                    if ui.selectable_label(l == lang, l.name()).clicked() {
                        app.run_or_alert("app.language.set", json!({"language": l.code()}));
                    }
                }
            })
            .response
            .labelled_by(label.id);
        ui.end_row();
        let label = ui.label(lang.tr("User name"));
        let saved = app.session.prefs.user_name.clone();
        let id = ui.make_persistent_id("backstage_user_name");
        let committed = crate::widgets::committed_text(ui, id, &saved, Some(240.0));
        if let Some(response) = ui.ctx().read_response(id) {
            response.labelled_by(label.id);
        }
        // An emptied field sends nothing: the saved name shows again.
        if let Some(text) = committed
            && !text.trim().is_empty()
            && text != saved
        {
            app.run_or_alert("options.userName", json!({"name": text}));
        }
        ui.end_row();
    });
    dim(ui, lang.tr("Your name signs new notes and comments and is the author of new workbooks."));
}

/// Editing › Automatically insert a decimal point, with its Places (`options.fixedDecimal`, an
/// application preference). Places is greyed while the option is off.
fn fixed_decimal_options(app: &mut SheetApp, ui: &mut Ui, lang: Language) {
    let mut on = app.session.prefs.fixed_decimal;
    let places = app.session.prefs.fixed_decimal_places;
    if ui.checkbox(&mut on, lang.tr("Automatically insert a decimal point")).changed() {
        app.run_or_alert("options.fixedDecimal", json!({"on": on}));
    }
    ui.horizontal(|ui| {
        ui.add_space(24.0);
        ui.add_enabled_ui(on, |ui| {
            let label = ui.label(lang.tr("Places:"));
            let id = ui.make_persistent_id("backstage_fixed_decimal_places");
            let committed = crate::widgets::committed_text(ui, id, &places.to_string(), Some(60.0));
            if let Some(response) = ui.ctx().read_response(id) {
                response.labelled_by(label.id);
            }
            if let Some(text) = committed {
                match parse_places(&text) {
                    Some(n) if n != places => app.run_or_alert("options.fixedDecimal", json!({"places": n})),
                    Some(_) => {}
                    None => refuse(app, ui, "Places must be a whole number from -100 to 100."),
                }
            }
        });
    });
}

/// Places as typed: a whole number from -100 to 100, or `None`.
fn parse_places(text: &str) -> Option<i32> {
    let n = text.trim().parse::<i32>().ok()?;
    (-gridcraft_engine::core::parse::MAX_FIXED_DECIMAL_PLACES..=gridcraft_engine::core::parse::MAX_FIXED_DECIMAL_PLACES).contains(&n).then_some(n)
}

/// General › When creating new workbooks: the Normal font, its size and the number of sheets of
/// workbooks created from now on (`options.newWorkbooks`, an application preference).
fn new_workbook_options(app: &mut SheetApp, ui: &mut Ui, lang: Language) {
    ui.label(egui::RichText::new(lang.tr("New workbooks")).strong());
    let font = app.session.prefs.new_workbook_font();
    let sheets = app.session.prefs.new_workbook_sheets();
    egui::Grid::new("backstage_options_new_workbooks").num_columns(2).spacing(vec2(18.0, 10.0)).show(ui, |ui| {
        let label = ui.label(lang.tr("Use this as the default font"));
        egui::ComboBox::from_id_salt("backstage_default_font")
            .width(200.0)
            .selected_text(font.name.clone())
            .show_ui(ui, |ui| {
                for f in crate::fonts::families() {
                    if ui.selectable_label(f == font.name, &f).clicked() && f != font.name {
                        app.run_or_alert("options.newWorkbooks", json!({"font": f}));
                    }
                }
            })
            .response
            .labelled_by(label.id);
        ui.end_row();
        let label = ui.label(lang.tr("Font size"));
        let size_text = |v: f32| if v.fract() == 0.0 { format!("{}", v as i32) } else { format!("{v}") };
        egui::ComboBox::from_id_salt("backstage_default_font_size")
            .width(80.0)
            .selected_text(size_text(font.size))
            .show_ui(ui, |ui| {
                for &v in crate::ribbon::FONT_SIZES {
                    if ui.selectable_label(v == font.size, size_text(v)).clicked() && v != font.size {
                        app.run_or_alert("options.newWorkbooks", json!({"fontSize": v}));
                    }
                }
            })
            .response
            .labelled_by(label.id);
        ui.end_row();
        let label = ui.label(lang.tr("Include this many sheets"));
        let id = ui.make_persistent_id("backstage_new_workbook_sheets");
        let committed = crate::widgets::committed_text(ui, id, &sheets.to_string(), Some(80.0));
        if let Some(response) = ui.ctx().read_response(id) {
            response.labelled_by(label.id);
        }
        if let Some(text) = committed {
            match parse_sheet_count(&text) {
                Some(n) if n != sheets => app.run_or_alert("options.newWorkbooks", json!({"sheets": n})),
                Some(_) => {}
                None => refuse(app, ui, "The number of sheets must be a whole number from 1 to 255."),
            }
        }
        ui.end_row();
    });
    dim(ui, lang.tr("These settings apply to workbooks created from now on."));
}

/// The number of sheets as typed: a whole number from 1 to 255, or `None`.
fn parse_sheet_count(text: &str) -> Option<usize> {
    let n = text.trim().parse::<usize>().ok()?;
    (1..=255).contains(&n).then_some(n)
}

/// The calculation mode, iterative calculation and date system of the active workbook.
fn calc_options(app: &mut SheetApp, ui: &mut Ui, lang: Language, calc: &gridcraft_engine::model::CalcSettings, date1904: bool) {
    use gridcraft_engine::model::CalcMode;
    for (mode, id, label) in [
        (CalcMode::Automatic, "automatic", "Automatic"),
        (CalcMode::AutomaticExceptTables, "automaticExceptTables", "Automatic Except for Data Tables"),
        (CalcMode::Manual, "manual", "Manual"),
    ] {
        if ui.radio(calc.mode == mode, lang.tr(label)).clicked() && calc.mode != mode {
            app.run_or_alert("formulas.calculationOptions", json!({"mode": id}));
        }
    }
    // Live only in manual mode, as in Excel; greyed out, it keeps its state.
    let mut before_save = calc.recalculate_before_save;
    let toggled = ui
        .add_enabled_ui(calc.mode == CalcMode::Manual, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(24.0);
                ui.checkbox(&mut before_save, lang.tr("Recalculate workbook before saving")).changed()
            })
            .inner
        })
        .inner;
    if toggled {
        app.run_or_alert("formulas.calculationOptions", json!({"recalculateBeforeSave": before_save}));
    }
    ui.add_space(4.0);
    let mut iterative = calc.iterative;
    if ui.checkbox(&mut iterative, lang.tr("Enable iterative calculation")).changed() {
        app.run_or_alert("formulas.calculationOptions", json!({"iterative": iterative}));
    }
    // Maximum Iterations and Maximum Change apply only while iteration is on, as in Excel.
    iteration_options(app, ui, lang, calc, iterative);
    ui.add_space(4.0);
    // Excel's Advanced › When calculating this workbook: stored numbers are kept, so dates
    // show four years and a day later; the workbook is recalculated.
    let mut date1904 = date1904;
    if ui.checkbox(&mut date1904, lang.tr("Use 1904 date system")).changed() {
        app.run_or_alert("formulas.calculationOptions", json!({"date1904": date1904}));
    }
    // TODO: add "Set precision as displayed" here once `formulas.calculationOptions` takes
    // `precisionAsDisplayed` (PR #1366); the model already stores it.
}

/// Maximum Iterations and Maximum Change, live only while iterative calculation is on.
fn iteration_options(app: &mut SheetApp, ui: &mut Ui, lang: Language, calc: &gridcraft_engine::model::CalcSettings, iterative: bool) {
    ui.add_enabled_ui(iterative, |ui| {
        ui.horizontal(|ui| {
            ui.add_space(24.0);
            egui::Grid::new("backstage_options_iteration").num_columns(2).spacing(vec2(12.0, 6.0)).show(ui, |ui| {
                let label = ui.label(lang.tr("Maximum Iterations:"));
                let id = ui.make_persistent_id("backstage_max_iterations");
                // Text left in the field when iteration is switched off (it loses focus) is dropped.
                let committed = crate::widgets::committed_text(ui, id, &calc.max_iterations.to_string(), Some(80.0));
                if let Some(response) = ui.ctx().read_response(id) {
                    response.labelled_by(label.id);
                }
                if let Some(text) = committed.filter(|_| iterative) {
                    match parse_max_iterations(&text) {
                        Some(n) if n != calc.max_iterations => {
                            app.run_or_alert("formulas.calculationOptions", json!({"maxIterations": n}));
                        }
                        Some(_) => {}
                        None => refuse(app, ui, "Maximum Iterations must be a whole number from 1 to 32767."),
                    }
                }
                ui.end_row();
                let label = ui.label(lang.tr("Maximum Change:"));
                let id = ui.make_persistent_id("backstage_max_change");
                let committed = crate::widgets::committed_text(ui, id, &calc.max_change.to_string(), Some(80.0));
                if let Some(response) = ui.ctx().read_response(id) {
                    response.labelled_by(label.id);
                }
                if let Some(text) = committed.filter(|_| iterative) {
                    match parse_max_change(&text, lang.formula_locale()) {
                        Some(d) if d != calc.max_change => {
                            app.run_or_alert("formulas.calculationOptions", json!({"maxChange": d}));
                        }
                        Some(_) => {}
                        None => refuse(app, ui, "Maximum Change must be a number of 0 or more."),
                    }
                }
                ui.end_row();
            });
        });
    });
}

/// Advanced › Edit Custom Lists: the saved lists (AutoFill continues them, Sort can order by
/// them), an entries box with one item per line, and Add, Delete and Import. Kept with the
/// application's options, not in the workbook; every change runs its `options.*CustomList`
/// command.
fn custom_lists(app: &mut SheetApp, ui: &mut Ui, lang: Language) {
    let sel_id = ui.make_persistent_id("backstage_custom_list_selected");
    let text_id = ui.make_persistent_id("backstage_custom_list_entries");
    let lists = app.session.prefs.custom_lists.clone();
    // `None` is NEW LIST; a saved list is picked by its position.
    let mut picked: Option<usize> = ui.data(|d| d.get_temp(sel_id)).flatten().filter(|&i: &usize| i < lists.len());
    let mut entries: String = ui.data(|d| d.get_temp(text_id)).unwrap_or_default();
    dim(ui, lang.tr("AutoFill continues these lists, and Sort can order by them. They are kept with the application, not in the workbook."));
    ui.add_space(4.0);
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            let list_label = ui.label(lang.tr("Custom lists:"));
            egui::ScrollArea::vertical().id_salt("backstage_custom_lists").max_height(140.0).min_scrolled_width(220.0).show(ui, |ui| {
                let r = ui.selectable_label(picked.is_none(), lang.tr("NEW LIST")).labelled_by(list_label.id);
                if r.clicked() {
                    picked = None;
                    entries.clear();
                }
                for (i, items) in lists.iter().enumerate() {
                    let mut text = items.join(", ");
                    if text.chars().count() > 40 {
                        text = text.chars().take(39).collect::<String>() + "…";
                    }
                    if ui.selectable_label(picked == Some(i), text).labelled_by(list_label.id).clicked() {
                        picked = Some(i);
                        entries = items.join("\n");
                    }
                }
            });
        });
        ui.vertical(|ui| {
            let label = ui.label(lang.tr("List entries (one per line):"));
            ui.add(egui::TextEdit::multiline(&mut entries).desired_rows(6).desired_width(220.0)).labelled_by(label.id);
        });
    });
    ui.horizontal(|ui| {
        if ui.button(lang.tr("Add")).clicked() {
            let items: Vec<&str> = entries.lines().collect();
            let r = match picked {
                Some(i) => app.run("options.replaceCustomList", json!({"index": i, "items": items})),
                None => app.run("options.addCustomList", json!({"items": items})),
            };
            match r {
                Ok(v) => picked = v["index"].as_u64().and_then(|i| usize::try_from(i).ok()).or(picked),
                Err(e) => app.message = Some((lang.tr("Custom Lists").into(), crate::clean_error(&e))),
            }
        }
        if ui.add_enabled(picked.is_some(), egui::Button::new(lang.tr("Delete"))).clicked()
            && let Some(i) = picked
        {
            match app.run("options.deleteCustomList", json!({"index": i})) {
                Ok(_) => {
                    picked = None;
                    entries.clear();
                }
                Err(e) => app.message = Some((lang.tr("Custom Lists").into(), crate::clean_error(&e))),
            }
        }
        let range = app.session.active().and_then(|d| d.selection.ranges.first().copied());
        if ui.add_enabled(range.is_some(), egui::Button::new(lang.tr("Import list from selected cells"))).clicked()
            && let Some(r) = range
        {
            match app.run("options.importCustomList", json!({"range": r.a1()})) {
                Ok(v) => {
                    picked = v["index"].as_u64().and_then(|i| usize::try_from(i).ok());
                    entries = picked.and_then(|i| app.session.prefs.custom_lists.get(i)).map(|l| l.join("\n")).unwrap_or_default();
                }
                Err(e) => app.message = Some((lang.tr("Custom Lists").into(), crate::clean_error(&e))),
            }
        }
    });
    if let Some(i) = picked
        && let Some(items) = app.session.prefs.custom_lists.get(i)
        && entries.is_empty()
    {
        entries = items.join("\n");
    }
    ui.data_mut(|d| {
        d.insert_temp(sel_id, picked);
        d.insert_temp(text_id, entries);
    });
}

/// Refuses a typed setting with a message, leaving the workbook as it was. The Enter that
/// committed the field is consumed so it doesn't also dismiss the message box in this frame.
fn refuse(app: &mut SheetApp, ui: &mut Ui, text: &str) {
    ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
    app.message = Some((crate::brand::APP_NAME.into(), app.ui.language.tr(text).into()));
}

/// Maximum Iterations as typed: a whole number from 1 to 32767, or `None` (Excel refuses others).
fn parse_max_iterations(text: &str) -> Option<u32> {
    let n = text.trim().parse::<u32>().ok()?;
    (1..=gridcraft_engine::model::CalcSettings::MAX_ITERATIONS).contains(&n).then_some(n)
}

/// Maximum Change as typed: a finite number of 0 or more, or `None`. The interface's decimal
/// separator is accepted as well as a dot.
fn parse_max_change(text: &str, locale: gridcraft_engine::formula::FormulaLocale) -> Option<f64> {
    let d = text.trim().replace(locale.decimal_separator(), ".").parse::<f64>().ok()?;
    (d.is_finite() && d >= 0.0).then_some(d)
}

/// The platform the app was built for, e.g. "macOS (aarch64)"; the web build reports "Web".
pub(super) fn platform() -> String {
    let os = match std::env::consts::OS {
        "macos" => "macOS",
        "windows" => "Windows",
        "linux" => "Linux",
        "freebsd" => "FreeBSD",
        "openbsd" => "OpenBSD",
        "netbsd" => "NetBSD",
        _ if cfg!(target_arch = "wasm32") => return "Web".into(),
        other => other,
    };
    format!("{os} ({})", std::env::consts::ARCH)
}
