use super::{Json, Notice, NoticeKind, OpenWindow, SaveRequest, SheetApp, clean_error, json};

impl SheetApp {
    pub fn open_path(&mut self, path: &str) {
        match self.run("file.open", json!({"path": path})) {
            Ok(r) => {
                self.after_open(Some(path), &r);
                self.ask_read_only_recommended(&r, json!({"path": path}));
            }
            // A password-protected workbook: ask for the password; the dialog opens it.
            Err(e) if e.contains(gridcraft_engine::io::PASSWORD_REQUIRED) => self.open_dialog("openPassword", json!({"path": path})),
            Err(e) if e.contains(gridcraft_engine::io::MODIFY_PASSWORD_REQUIRED) => {
                self.open_dialog("openPassword", json!({"path": path, "modify": true}))
            }
            Err(e) => self.message = Some((crate::brand::APP_NAME.into(), clean_error(&e))),
        }
        self.after_engine();
    }

    /// What follows a successful `file.open`: the workbook shows (not the Backstage), the Recent
    /// list (for a file on disk) and the open warnings notice. Shared by File › Open, the
    /// password dialog and the control channel.
    pub fn after_open(&mut self, path: Option<&str>, r: &Json) {
        self.backstage = None;
        if let Some(path) = path {
            self.ui.recent.retain(|p| p != path);
            self.ui.recent.insert(0, path.to_string());
            self.ui.recent.truncate(20);
        }
        self.show_open_warnings(r);
    }

    /// A workbook its author saved read-only recommended opened read-write (`readOnlyRecommended`
    /// in the `file.open` result `r`): asks whether to open it read-only instead, as Excel does.
    /// `open` is what `file.open` ran with, to open the same file again read-only on Yes.
    pub fn ask_read_only_recommended(&mut self, r: &Json, open: Json) {
        if r.get("readOnlyRecommended").and_then(Json::as_bool) != Some(true) {
            return;
        }
        let Some(doc) = self.session.active() else { return };
        let (uid, title) = (doc.uid, doc.display_title());
        self.open_dialog("readOnlyRecommended", json!({"title": title, "doc": uid, "open": open}));
    }

    /// Answers the read-only recommended question (its buttons): Yes (`Some(true)`) opens the
    /// workbook again read-only, No (`Some(false)`) keeps it open for editing, and Cancel (`None`)
    /// closes it. Nothing happens once another workbook is active, so the answer never closes
    /// the wrong one.
    pub fn answer_read_only_recommended(&mut self, answer: Option<bool>, doc: u64, open: &Json) {
        if answer == Some(false) || self.session.active().is_none_or(|d| d.uid != doc) {
            return;
        }
        self.run_or_alert("file.close", json!({"force": true, "document": true}));
        if answer == Some(true) {
            let mut params = open.clone();
            params["readOnly"] = json!(true);
            match self.run("file.open", params) {
                Ok(r) => self.show_open_warnings(&r),
                Err(e) => self.message = Some((crate::brand::APP_NAME.into(), clean_error(&e))),
            }
        }
        self.after_engine();
    }

    /// Turns the `warnings` a `file.open` result carries into an info-bar notice, choosing the
    /// most important one (a preserved VBA project outranks, say, a skipped optional part).
    /// Kept deliberately generic: any open-time warning can reach the user this way.
    pub fn show_open_warnings(&mut self, r: &Json) {
        // The opened workbook's window shows them, however it was opened (a script may have run
        // `file.open` on the session directly).
        self.follow_active_window();
        let Some(list) = r.get("warnings").and_then(Json::as_array) else {
            self.notice = None;
            return;
        };
        let msgs: Vec<&str> = list.iter().filter_map(Json::as_str).collect();
        if msgs.is_empty() {
            // A clean open clears any notice left over from the previous document.
            self.notice = None;
            return;
        }
        let vba: Vec<&str> = msgs.iter().copied().filter(|m| m.to_lowercase().contains("macro") || m.contains("VBA")).collect();
        if !vba.is_empty() {
            // The reader says "dropped" when the VBA project was missing or unreadable; never promise to keep it then.
            let dropped = vba.iter().any(|m| m.contains("dropped"));
            let text = if dropped {
                "This workbook's VBA macros could not be loaded and were dropped, so they will not be in the saved file. Keep the original file."
            } else {
                "This workbook contains VBA macros. They are kept when you save as .xlsm, but never run."
            };
            self.notice = Some(Notice { text: text.into(), kind: NoticeKind::Warning, action: Some(("What this means".into(), "macros".into())) });
        } else {
            let text = if msgs.len() == 1 {
                msgs[0].to_string()
            } else {
                format!("{} items in this file were handled differently. First: {}", msgs.len(), msgs[0])
            };
            self.notice = Some(Notice { text, kind: NoticeKind::Info, action: None });
        }
    }

    /// The open windows in order, for the Switch Windows lists.
    pub fn open_windows(&self) -> Vec<OpenWindow> {
        let active = self.session.active_window();
        self.session
            .windows()
            .iter()
            .filter_map(|w| {
                let d = self.session.documents().iter().find(|d| d.uid == w.doc_uid)?;
                let title = self.session.window_title(w.id)?;
                Some(OpenWindow { window: w.id, doc: d.uid, title, dirty: d.is_dirty(), active: active == Some(w.id) })
            })
            .collect()
    }

    /// Opens files that arrived asynchronously (web file picker, dropped files).
    pub(super) fn poll_async_opens(&mut self) {
        let arrived: Vec<(String, Vec<u8>)> = self
            .services
            .inbox
            .as_ref()
            .map(|i| std::mem::take(&mut *i.lock().unwrap_or_else(std::sync::PoisonError::into_inner)))
            .unwrap_or_default();
        for (name, bytes) in arrived {
            let b64 = gridcraft_engine::io::base64_encode(&bytes);
            match self.run("file.open", json!({"name": &name, "base64": &b64})) {
                // A file picked from File › Open (web) arrives here: show it, not the Backstage.
                Ok(r) => {
                    self.backstage = None;
                    self.show_open_warnings(&r);
                    self.ask_read_only_recommended(&r, json!({"name": &name, "base64": &b64}));
                }
                Err(e) if e.contains(gridcraft_engine::io::PASSWORD_REQUIRED) => {
                    self.backstage = None;
                    self.open_dialog("openPassword", json!({"name": name, "base64": b64}));
                }
                Err(e) if e.contains(gridcraft_engine::io::MODIFY_PASSWORD_REQUIRED) => {
                    self.backstage = None;
                    self.open_dialog("openPassword", json!({"name": name, "base64": b64, "modify": true}));
                }
                Err(e) => self.message = Some((crate::brand::APP_NAME.into(), clean_error(&e))),
            }
            self.after_engine();
        }
    }

    /// AutoSave: save workbooks that have a file shortly after they change. This decision lives in
    /// `logic` so a hidden or logic-only frame still saves; the monotonic timestamp check keeps a
    /// forced hidden UI pass from saving the same change twice.
    pub(super) fn autosave(&mut self, ctx: &egui::Context) {
        let dirty_xlsx = self.session.active().is_some_and(|d| d.is_dirty() && d.path.as_deref().is_some_and(|p| p.ends_with(".xlsx")));
        // A workbook saved since an agent changed it is the person's again.
        #[cfg(not(target_arch = "wasm32"))]
        {
            let session = &self.session;
            self.agent_changed.retain(|uid, _| session.documents().iter().any(|d| d.uid == *uid && d.is_dirty()));
        }
        if !(self.ui.autosave && dirty_xlsx) {
            self.end_autosave_hold();
        }
        let now = crate::monotonic_ms();
        let autosave_due =
            self.ui.autosave && self.editor.is_none() && self.text_box_editor.is_none() && now - self.grid.last_autosave > 2000.0 && dirty_xlsx;
        if autosave_due {
            self.grid.last_autosave = now;
            // AutoSave never drops something on its own: it waits for a Save, which asks.
            let losses = self.save_losses_to_ask(&SaveRequest::Command { id: "file.save".into(), params: json!({}) });
            if !losses.is_empty() {
                let uid = self.session.active().map(|d| d.uid).unwrap_or_default();
                if self.held_losses.get(&uid) != Some(&losses) {
                    let text = format!("AutoSave is on hold for this workbook. {}", losses.messages().join(" "));
                    self.notice = Some(Notice { text, kind: NoticeKind::Warning, action: Some(("Save…".into(), "saveLoss".into())) });
                    self.held_losses.insert(uid, losses);
                }
                return;
            }
            self.end_autosave_hold();
            self.store_view_state();
            // Changes an agent made are saved only inside its folders (an agent's edit to a workbook
            // the person opened elsewhere waits for the person's own Save).
            #[cfg(not(target_arch = "wasm32"))]
            {
                let roots = self.session.active().and_then(|d| self.agent_changed.get(&d.uid).cloned());
                let session = &mut self.session;
                let _ = gridcraft_engine::file_access::confine(roots.as_ref(), || session.run("file.save", json!({})));
            }
            #[cfg(target_arch = "wasm32")]
            let _ = self.session.run("file.save", json!({}));
        } else if self.ui.autosave && dirty_xlsx {
            // Keep checking even when no input arrives while the window is hidden.
            ctx.request_repaint_after(std::time::Duration::from_secs(2));
        }
    }

    /// AutoSave's hold on the active workbook lasts while AutoSave is on and the workbook has
    /// changes whose loss wasn't agreed to. When it ends, so does its notice (another notice stays),
    /// and a later hold is said again.
    fn end_autosave_hold(&mut self) {
        let Some(uid) = self.session.active().map(|d| d.uid) else { return };
        if self.held_losses.remove(&uid).is_some()
            && self.notice.as_ref().is_some_and(|n| n.action.as_ref().is_some_and(|(_, dialog)| dialog == "saveLoss"))
        {
            self.notice = None;
        }
    }

    /// Flip AutoSave (title-bar switch / Options ▸ Save). Persisted with the other UI
    /// preferences, so it stays as the user left it across restarts (#1901).
    pub fn toggle_autosave(&mut self) {
        self.ui.autosave = !self.ui.autosave;
    }
}

#[cfg(test)]
mod tests {
    use super::{SheetApp, json};
    use gridcraft_engine::model::{Workbook, WriteReservation};

    fn recommended_file(tag: &str) -> (std::path::PathBuf, String) {
        let dir = std::env::temp_dir().join(format!("gridcraft-ui-ro-recommended-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut wb = Workbook::new();
        wb.write_reservation = Some(WriteReservation { read_only_recommended: true, ..Default::default() });
        let path = dir.join("Rec.xlsx");
        std::fs::write(&path, gridcraft_engine::io::save_bytes(&wb, "Rec.xlsx").unwrap()).unwrap();
        let s = path.to_str().unwrap().to_string();
        (dir, s)
    }

    fn app() -> SheetApp {
        let mut session = gridcraft_engine::Session::new();
        session.new_workbook();
        SheetApp::new(session, crate::Services::default())
    }

    fn answer(app: &mut SheetApp, choice: Option<bool>) {
        let d = app.dialog.take().unwrap();
        assert_eq!(d.name(), "readOnlyRecommended");
        let doc = d.values.get("doc").and_then(serde_json::Value::as_u64).unwrap();
        let open = d.values.get("open").cloned().unwrap();
        app.answer_read_only_recommended(choice, doc, &open);
    }

    #[test]
    fn opening_a_read_only_recommended_file_asks_and_each_answer_acts() {
        let (dir, f) = recommended_file("answers");
        // Yes: the same file again, read-only.
        let mut a = app();
        a.open_path(&f);
        answer(&mut a, Some(true));
        let d = a.session.active().unwrap();
        assert_eq!(d.read_only_source.as_deref(), Some(f.as_str()));
        assert!(d.path.is_none());
        assert!(a.dialog.is_none(), "a read-only open does not ask again");
        // No: stays open for editing.
        let mut a = app();
        a.open_path(&f);
        answer(&mut a, Some(false));
        assert_eq!(a.session.active().unwrap().path.as_deref(), Some(f.as_str()));
        // Cancel: not opened.
        let mut a = app();
        a.open_path(&f);
        answer(&mut a, None);
        assert!(a.session.documents().iter().all(|d| d.path.as_deref() != Some(f.as_str()) && d.read_only_source.is_none()));
        // A plain file does not ask.
        let mut a = app();
        let _ = a.run("file.saveAs", json!({"path": dir.join("Plain.xlsx").to_str().unwrap()}));
        let mut b = app();
        b.open_path(dir.join("Plain.xlsx").to_str().unwrap());
        assert!(b.dialog.is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
