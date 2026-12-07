//! File menu: new, open, save, close, export, properties, options.

use serde_json::{Value as Json, json};

use super::{CommandSpec, Result, Session, always, bad, bool_param, cmd, edit, has_doc, ok, str_param, target_sheet, u32_param};
use crate::{DocState, EngineError};

/// The longest user name kept, in characters.
pub const MAX_USER_NAME_CHARS: usize = 200;
mod losses;
pub use losses::{SaveLosses, save_losses, xlsx_save_losses};

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(noundo "file.new", "New Workbook", ["File"], Some("Cmd+N"), "{sample?: \"budget\"|\"sales\"|\"grades\"}", always, new_workbook),
        cmd!(noundo "file.open", "Open…", ["File"], Some("Cmd+O"), "{path} | {name, base64}, plus {password} for a password-protected workbook, {modifyPassword} for one with a password to modify (or {readOnly: true} to open it without; Save then asks for a new file); a workbook saved read-only recommended opens read-write with `readOnlyRecommended: true` in the result, or read-only with {readOnly: true}, and {csvAsText?: bool} to keep every csv/tsv/txt field as text, with no number or date conversion (xlsx, xlsm, xls import, xlsb and ods data import, csv, tsv, txt, json)", always, open),
        cmd!(noundo "file.save", "Save", ["File"], Some("Cmd+S"), "{path?} (xlsx by default; .xlsb/.slk/.csv/.tsv/.json/.html/.pdf by extension; .xlsb, .slk, .csv, .tsv, .html and .pdf are copies that leave the workbook's own file and unsaved changes as they were) → {path, bytes, warnings?: what the format could not keep}", has_doc, |s, p| losses::reported(s, "file.save", p, save)),
        cmd!(noundo "file.saveAs", "Save As…", ["File"], Some("Cmd+Shift+S"), "{path} (.xlsx, .xlsb (a copy), .slk, .csv, .tsv, .json, .html, or .pdf: a PDF of the active sheet) → {path, bytes, warnings?: what the format could not keep}", has_doc, |s, p| losses::reported(s, "file.saveAs", p, save_as)),
        cmd!(query "file.saveBytes", "Encode Workbook", [], None, "{format?: xlsx|xlsb|csv|tsv|json|html} → {base64, warnings?: what the format could not keep}", has_doc, |s, p| losses::reported_bytes(s, p, save_bytes)),
        cmd!(noundo "file.close", "Close", ["File"], Some("Cmd+W"), "{force?: bool, document?: bool} (closes the active window, or with `document` the workbook and all its windows; the workbook closes with its last window)", has_doc, close),
        cmd!(noundo "file.exportCsv", "Export as CSV", ["File", "Export"], None, "{path, sheet?, values?: bool} → {path, bytes}: writes the cells as displayed, like Excel's Save As CSV; `values: true` writes raw values instead (full-precision numbers, ISO 8601 dates and times, TRUE/FALSE)", has_doc, |s, p| export(s, p, "csv")),
        cmd!(noundo "file.exportHtml", "Save as Web Page", ["File", "Export"], None, "{path}", has_doc, |s, p| export(s, p, "html")),
        cmd!(
            noundo "file.encryptWithPassword",
            "Encrypt with Password",
            ["File", "Info"],
            None,
            "{password?: string} → {encrypted: bool}: the password the workbook is encrypted with when saved as .xlsx/.xlsm (case-sensitive, at most 255 characters); \"\" removes it; {} only reports",
            has_doc,
            encrypt_with_password
        ),
        cmd!("file.properties", "Properties", ["File"], None, "{title?, subject?, author?, company?, keywords?, description?}", has_doc, properties),
        cmd!(
            "file.generalOptions",
            "General Options",
            ["File", "Save As"],
            None,
            "{modifyPassword?: string (\"\" removes it), readOnlyRecommended?: bool} → {modifyPassword: bool, readOnlyRecommended: bool}: the workbook's password to modify (saved in .xlsx as Excel does, legacy hash) and its read-only recommendation; {} only reports",
            has_doc,
            general_options
        ),
        cmd!(
            query "options.fillTableFormulas",
            "Fill Formulas in Tables to Create Calculated Columns",
            [],
            None,
            "{on?: bool} (toggles without it) → {on}: a formula entered in an empty table column fills the column",
            always,
            |s, p| {
                s.prefs.fill_table_formulas = bool_param(p, "on").unwrap_or(!s.prefs.fill_table_formulas);
                Ok(json!({"on": s.prefs.fill_table_formulas}))
            }
        ),
        cmd!(
            query "options.userName",
            "User Name",
            ["File", "Options"],
            None,
            "{name?: string} → {name}: the name that signs new notes and comments and is the author of new workbooks (an application preference). `{}` or `name: null` reports it; control characters become spaces, the ends are trimmed and at most 200 characters are kept; a blank name is refused",
            always,
            options_user_name
        ),
        cmd!(
            query "options.fixedDecimal",
            "Automatically Insert a Decimal Point",
            ["File", "Options"],
            None,
            "{on?: bool, places?: -100..100} → {on, places}: whole numbers typed into a cell get a decimal point `places` digits from the right (2834 with 2 places is 28.34; negative places add zeros). An application preference; `{}` reports it; one bad value changes nothing. Commands such as cell.set enter what they are given",
            always,
            options_fixed_decimal
        ),
        cmd!(
            query "options.newWorkbooks",
            "When Creating New Workbooks",
            [],
            None,
            "{font?: string, fontSize?: number, sheets?: 1..255} → {font, fontSize, sheets}: the Normal font, its size (1..409, rounded to half points) and the number of sheets of workbooks created from now on; open workbooks keep theirs. `{}` reports the settings; one bad value changes nothing",
            always,
            options_new_workbooks
        ),
        cmd!(
            query "file.options",
            "Options",
            ["File"],
            None,
            "{} → {calculation: {mode, iterative, maxIterations, maxChange, date1904, precisionAsDisplayed, recalculateBeforeSave}} for the active workbook (the interface opens File › Options; change settings with their own commands, e.g. formulas.calculationOptions, view.theme, app.language.set)",
            always,
            options
        ),
        cmd!(noundo "window.activate", "Switch Window", ["Window"], None, "{window} | {doc} | {index} (a window id, a workbook id, or the workbook's position in the list)", has_doc, activate_window),
        cmd!(noundo "window.next", "Next Window", ["Window"], None, "{previous?: bool} -> {window}", has_doc, next_window),
        cmd!(noundo "window.close", "Close Window", ["Window"], None, "{window?, doc?, force?: bool} → {closed, document}: closes a window (the active one by default); its workbook closes with its last window, asking first when it has unsaved changes unless `force`", has_doc, close_window),
        cmd!(query "window.list", "Windows", ["Window"], None, "{} → [{window, doc, index, title, dirty, active, hidden}]", always, |s, _| Ok(s.window_list())),
    ]
}

/// A user name as it is kept: control characters (tab, line breaks and the rest) become spaces,
/// the ends are trimmed and at most [`MAX_USER_NAME_CHARS`] characters are kept, with no space
/// left at the end by the cut. `None` when nothing is left.
pub fn clean_user_name(name: &str) -> Option<String> {
    let spaced: String = name.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let cut: String = spaced.trim().chars().take(MAX_USER_NAME_CHARS).collect();
    let cut = cut.trim_end();
    (!cut.is_empty()).then(|| cut.to_string())
}

/// `options.userName`: File › Options › General › User name, an application preference.
fn options_user_name(s: &mut Session, p: &Json) -> Result<Json> {
    const ID: &str = "options.userName";
    match p.get("name").filter(|v| !v.is_null()) {
        None => {}
        Some(v) => {
            let name = v.as_str().ok_or_else(|| bad(ID, "`name` must be text"))?;
            s.prefs.user_name = clean_user_name(name).ok_or_else(|| bad(ID, "`name` can't be blank"))?;
        }
    }
    Ok(json!({"name": s.prefs.user_name}))
}

/// Places for "Automatically insert a decimal point": a whole number in -100..=100 (`4.0` is 4).
pub(crate) fn fixed_decimal_places(v: &Json) -> Option<i32> {
    let max = i64::from(gridcraft_core::parse::MAX_FIXED_DECIMAL_PLACES);
    let n = match v.as_i64() {
        Some(n) => n,
        None => {
            let f = v.as_f64().filter(|f| f.fract() == 0.0 && f.abs() <= max as f64)?;
            f as i64
        }
    };
    if (-max..=max).contains(&n) { i32::try_from(n).ok() } else { None }
}

/// `options.fixedDecimal`: File › Options › Advanced › Automatically insert a decimal point. Both
/// values are checked before either is stored.
fn options_fixed_decimal(s: &mut Session, p: &Json) -> Result<Json> {
    const ID: &str = "options.fixedDecimal";
    let given = |key: &str| p.get(key).filter(|v| !v.is_null());
    let on = match given("on") {
        None => None,
        Some(v) => Some(v.as_bool().ok_or_else(|| bad(ID, "`on` must be true or false"))?),
    };
    let places = match given("places") {
        None => None,
        Some(v) => Some(fixed_decimal_places(v).ok_or_else(|| bad(ID, "`places` must be a whole number from -100 to 100"))?),
    };
    if let Some(on) = on {
        s.prefs.fixed_decimal = on;
    }
    if let Some(places) = places {
        s.prefs.fixed_decimal_places = places;
    }
    Ok(json!({"on": s.prefs.fixed_decimal, "places": s.prefs.fixed_decimal_places}))
}

/// `options.newWorkbooks`: an application preference, as Excel's File › Options › General ›
/// When creating new workbooks. Every value is checked before any is stored.
fn options_new_workbooks(s: &mut Session, p: &Json) -> Result<Json> {
    const ID: &str = "options.newWorkbooks";
    let given = |key: &str| p.get(key).filter(|v| !v.is_null());
    let font = match given("font") {
        None => None,
        Some(v) => {
            let name = v.as_str().ok_or_else(|| bad(ID, "font must be a font name"))?;
            Some(crate::valid_font_name(name).ok_or_else(|| bad(ID, "font must be 1 to 31 characters, with no control characters"))?.to_string())
        }
    };
    let size = match given("fontSize") {
        None => None,
        Some(v) => {
            let n = v.as_f64().ok_or_else(|| bad(ID, "fontSize must be a number"))?;
            let n = (n * 2.0).round() / 2.0;
            if !crate::valid_font_size(n) {
                return Err(bad(ID, "fontSize must be between 1 and 409"));
            }
            Some(n as f32)
        }
    };
    let sheets = match given("sheets") {
        None => None,
        Some(v) => {
            let n = v.as_u64().filter(|n| (1..=255).contains(n)).ok_or_else(|| bad(ID, "sheets must be a whole number from 1 to 255"))?;
            Some(usize::try_from(n).map_err(|_| bad(ID, "sheets must be a whole number from 1 to 255"))?)
        }
    };
    if let Some(font) = font {
        s.prefs.default_font = font;
    }
    if let Some(size) = size {
        s.prefs.default_font_size = size;
    }
    if let Some(sheets) = sheets {
        s.prefs.sheets_in_new_workbook = sheets;
    }
    let f = s.prefs.new_workbook_font();
    Ok(json!({"font": f.name, "fontSize": f64::from(f.size), "sheets": s.prefs.new_workbook_sheets()}))
}

fn new_workbook(s: &mut Session, p: &Json) -> Result<Json> {
    let i = match str_param(p, "sample") {
        Some(name) => {
            let wb = crate::sample::build(name).ok_or_else(|| bad("file.new", format!("unknown sample `{name}`")))?;
            let title = crate::sample::title(name);
            s.add_document(DocState::new(wb, None, title, crate::Trust::Local))
        }
        None => s.new_workbook(),
    };
    Ok(json!({"index": i, "title": s.doc()?.display_title()}))
}

fn open(s: &mut Session, p: &Json) -> Result<Json> {
    let (name, bytes) = if let Some(b) = str_param(p, "base64") {
        (str_param(p, "name").unwrap_or("Book.xlsx").to_string(), crate::io::base64_decode(b).ok_or_else(|| bad("file.open", "invalid base64"))?)
    } else if let Some(path) = str_param(p, "path") {
        // Already open? Switch to it.
        if let Some(i) = s.documents().iter().position(|d| d.path.as_deref() == Some(path)) {
            s.set_active(i);
            return Ok(json!({"index": i, "alreadyOpen": true}));
        }
        (path.to_string(), crate::io::read_file(path)?)
    } else {
        s.ui_requests.push(crate::UiRequest::Dialog("open".into(), json!({})));
        return ok();
    };
    let encrypted = gridcraft_xlsx::sniff(&bytes) == gridcraft_xlsx::Format::Encrypted;
    let (mut wb, warnings) = crate::io::open_bytes_with(&name, &bytes, str_param(p, "password"), bool_param(p, "csvAsText").unwrap_or(false))?;
    // `readOnly` matters only for a workbook reserved with a password to modify or saved
    // read-only recommended (ECMA-376 Part 1 §18.2.10); any other file opens normally.
    let recommended = wb.write_reservation.as_ref().is_some_and(|r| r.read_only_recommended);
    let reserved = wb.write_reservation.as_ref().is_some_and(|r| r.password.is_some());
    let read_only = (recommended || reserved) && bool_param(p, "readOnly").unwrap_or(false);
    // A password to modify: the right one or a read-only open, or the workbook doesn't open.
    if let Some(hash) = wb.write_reservation.as_ref().and_then(|r| r.password.as_ref()) {
        match str_param(p, "modifyPassword") {
            _ if read_only => {}
            None => return Err(EngineError::Other(format!("'{name}' {}", crate::io::MODIFY_PASSWORD_REQUIRED))),
            Some(pw) if !hash.verify(pw).map_err(|e| bad("file.open", e))? => {
                return Err(EngineError::Other(crate::io::WRONG_PASSWORD.into()));
            }
            Some(_) => {}
        }
    }
    wb.source_dir = str_param(p, "path").and_then(crate::io::source_dir);
    // What `CELL("filename")` reports (#1489). A workbook opened from bytes knows its name but
    // never a folder, so it reports `[name]Sheet` with none; an import reports the file it came
    // from, as Excel does, even though Save must still ask where to put the .xlsx.
    wb.source_path = match str_param(p, "path") {
        Some(path) => crate::io::source_path(path),
        None => Some(std::path::PathBuf::from(&name)),
    };
    let imported = gridcraft_xlsx::is_sylk(&bytes)
        || matches!(
            crate::io::FileKind::from_path(&name),
            Some(crate::io::FileKind::Ods | crate::io::FileKind::Xlsb | crate::io::FileKind::Xls | crate::io::FileKind::Sylk)
        )
        || matches!(gridcraft_xlsx::sniff(&bytes), gridcraft_xlsx::Format::Ods | gridcraft_xlsx::Format::Xlsb | gridcraft_xlsx::Format::Xls);
    let title = if imported {
        format!("{} (imported).xlsx", std::path::Path::new(&name).file_stem().and_then(std::ffi::OsStr::to_str).unwrap_or("Book"))
    } else {
        std::path::Path::new(&name).file_name().and_then(std::ffi::OsStr::to_str).unwrap_or("Book").to_string()
    };
    // An import has no save target: ordinary Save must ask for a new destination. Neither does a
    // workbook decrypted with its password, so Save never replaces the encrypted original with
    // an unprotected copy.
    let path = str_param(p, "path").filter(|_| !imported && !encrypted && !read_only).map(str::to_string);
    // Replace an untouched blank Book1 like Excel does.
    if s.documents().len() == 1
        && s.active().is_some_and(|d| d.path.is_none() && !d.is_dirty() && d.undo.is_empty() && d.wb.sheets.iter().all(|sh| sh.cells.is_empty()))
    {
        s.close_document(0);
    }
    // Someone else may have made the file: its active content asks before it runs.
    let mut doc = DocState::new_with_images(wb, path, title, crate::Trust::FromFile, s.image_fetcher());
    if read_only {
        doc.read_only_source = str_param(p, "path").map(str::to_string);
    }
    if imported {
        doc.import_source = str_param(p, "path").map(str::to_string);
    }
    if crate::io::FileKind::from_path(&name).is_none() && gridcraft_xlsx::sniff(&bytes) == gridcraft_xlsx::Format::Xlsx {
        doc.content_kind = Some(crate::io::FileKind::Xlsx);
    }
    let i = s.add_document(doc);
    // The decrypted-workbook notice is for the info bar, not a message box.
    let shown: Vec<&str> = warnings.iter().map(String::as_str).filter(|w| *w != crate::io::DECRYPTED_NOTICE).collect();
    if !shown.is_empty() {
        let mut message = shown.iter().take(5).copied().collect::<Vec<_>>().join("\n\n");
        if shown.len() > 5 {
            message.push_str(&format!("\n\n{} additional import warnings.", shown.len() - 5));
        }
        s.ui_requests.push(crate::UiRequest::Message(message));
    }
    let d = s.doc()?;
    let mut r = json!({"index": i, "title": d.display_title(), "sheets": d.wb.sheets.iter().map(|s| s.name.clone()).collect::<Vec<_>>(), "warnings": warnings});
    // Opened read-write although its author recommends read-only: the caller may ask the person.
    if recommended && !read_only {
        r["readOnlyRecommended"] = json!(true);
    }
    Ok(r)
}

/// Whether two paths name one file, whatever their spelling (`./book.xlsx`, a symlink).
fn same_file(a: &str, b: &str) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

/// [`same_file`], also for a destination that differs only by case or does not exist yet, so a
/// save never lands on the file at `src` on a case-insensitive file system either.
fn same_destination(src: &str, dest: &str) -> bool {
    if same_file(src, dest) {
        return true;
    }
    match (crate::io::resolve_destination(src), crate::io::resolve_destination(dest)) {
        (Some(a), Some(b)) => a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase(),
        _ => src.to_lowercase() == dest.to_lowercase(),
    }
}

fn save(s: &mut Session, p: &Json) -> Result<Json> {
    save_to(s, p, false)
}

/// Saves the active document. `as_new` (Save As) writes the path as chosen, never comparing it
/// with where the document's own file was when opened.
fn save_to(s: &mut Session, p: &Json, as_new: bool) -> Result<Json> {
    let path = match str_param(p, "path").map(str::to_string).or_else(|| s.active().and_then(|d| d.path.clone())) {
        Some(p) => p,
        None => {
            s.ui_requests.push(crate::UiRequest::Dialog("saveAs".into(), json!({})));
            return ok();
        }
    };
    if s.active().and_then(|d| d.read_only_source.as_deref()).is_some_and(|src| same_file(src, &path)) {
        return Err(bad("file.save", "is reserved by its author and open read-only. Save As to another file."));
    }
    if s.active().and_then(|d| d.import_source.as_deref()).is_some_and(|src| same_destination(src, &path)) {
        return Err(bad("file.save", "was opened as a data import and holds more than this workbook. Save As to another file name."));
    }
    // A PDF is a print of the sheet (Page Setup applies), not a copy of the workbook: the
    // document keeps its file and its unsaved changes.
    if std::path::Path::new(&path).extension().and_then(std::ffi::OsStr::to_str).is_some_and(|e| e.eq_ignore_ascii_case("pdf")) {
        return super::print::export_pdf(s, &json!({"path": path}));
    }
    recalculate_before_save(s)?;
    let d = s.doc_mut()?;
    // Relative paths to linked workbooks are rewritten for the new folder.
    let kind = save_kind(d, &path);
    let rebased = crate::io::source_dir(&path).and_then(|f| gridcraft_xlsx::rebase_links(&d.wb, &f));
    let wb = rebased.as_ref().unwrap_or(&d.wb);
    let bytes = match kind {
        Some(kind) => crate::io::save_bytes_as(wb, &path, kind)?,
        None => crate::io::save_bytes(wb, &path)?,
    };
    // Save to the document's own file goes through the link it was opened by into the file it
    // led to then, and refuses if the link has been pointed elsewhere since.
    let expected = if !as_new && d.path.as_deref() == Some(path.as_str()) { d.resolved_path.clone() } else { None };
    let written = crate::io::write_file_expecting(&path, &bytes, expected.as_deref())?;
    // Only a field the user was not told about yet raises the notice: a known path is no proof,
    // since a Distinct Count added after an earlier save is still unreported.
    let distinct = distinct_count_fields(wb);
    let distinct_notice = kind == Some(crate::io::FileKind::Xlsx) && distinct.iter().any(|f| !d.distinct_disclosed.contains(f));
    if kind == Some(crate::io::FileKind::Xlsx) {
        d.distinct_disclosed = distinct;
    }
    // Only a full-fidelity format clears the dirty flag and becomes the document's file.
    if matches!(kind, Some(crate::io::FileKind::Xlsx | crate::io::FileKind::Json)) {
        // The new file is the workbook's own now, so `CELL("filename")` reports it (#1489). Set
        // before the `saved` snapshot, or the workbook would read as dirty the moment it was
        // saved; and only when it changes, so an ordinary Save does not clone the workbook.
        let file = crate::io::source_path(&path);
        if d.wb.source_path != file {
            std::sync::Arc::make_mut(&mut d.wb).source_path = file;
        }
        d.saved = d.wb.clone();
        d.path = Some(path.clone());
        d.resolved_path = Some(written);
    }
    if distinct_notice {
        s.ui_requests.push(crate::UiRequest::Message(DISTINCT_COUNT_NOTICE.into()));
    }
    Ok(json!({"path": path, "bytes": bytes.len()}))
}

/// The format saving `d` at `path` writes: the document's own file keeps the format its content
/// had when opened; any other path goes by its extension.
fn save_kind(d: &DocState, path: &str) -> Option<crate::io::FileKind> {
    crate::io::FileKind::from_path(path).or(d.content_kind.filter(|_| d.path.as_deref() == Some(path)))
}

/// Shown when a workbook with a Distinct Count PivotTable value field is saved as .xlsx for the first time (#3336): the
/// file stores a plain Count that only GridCraft's private marker turns back into Distinct Count.
const DISTINCT_COUNT_NOTICE: &str = "This workbook has a PivotTable with a Distinct Count value field. In the .xlsx file it is stored as a plain Count plus a marker that only GridCraft reads, so Excel's Refresh turns it into a plain count.";

/// Every Distinct Count value field of the workbook, as (sheet, pivot, value) positions.
fn distinct_count_fields(wb: &gridcraft_model::Workbook) -> Vec<(usize, usize, usize)> {
    let mut fields = Vec::new();
    for (si, sheet) in wb.sheets.iter().enumerate() {
        for (pi, pt) in sheet.pivots.iter().enumerate() {
            for (vi, v) in pt.values.iter().enumerate() {
                if v.func == gridcraft_model::PivotFunc::DistinctCount {
                    fields.push((si, pi, vi));
                }
            }
        }
    }
    fields
}

fn save_as(s: &mut Session, p: &Json) -> Result<Json> {
    if str_param(p, "path").is_none() {
        s.ui_requests.push(crate::UiRequest::Dialog("saveAs".into(), json!({})));
        return ok();
    }
    save_to(s, p, true)
}

fn save_bytes(s: &mut Session, p: &Json) -> Result<Json> {
    let fmt = str_param(p, "format").unwrap_or("xlsx");
    recalculate_before_save(s)?;
    let d = s.doc()?;
    let name = format!("{}.{fmt}", std::path::Path::new(&d.display_title()).file_stem().and_then(|x| x.to_str()).unwrap_or("Book"));
    // The file name goes into a PivotChart's link to its PivotTable.
    let bytes = crate::io::save_bytes(&d.wb, &name)?;
    if fmt == "xlsx" && !distinct_count_fields(&d.wb).is_empty() {
        s.ui_requests.push(crate::UiRequest::Message(DISTINCT_COUNT_NOTICE.into()));
    }
    Ok(json!({"name": name, "base64": crate::io::base64_encode(&bytes), "bytes": bytes.len()}))
}

/// File › Options › Formulas › Recalculate workbook before saving: in manual mode every save,
/// copy and export recalculates the open workbook first, so the file holds current results (the
/// open workbook's values change too, as Excel's do). No undo step of its own; a recalculation
/// that changes nothing leaves the workbook (and so its saved state) as it was.
fn recalculate_before_save(s: &mut Session) -> Result<()> {
    let d = s.doc_mut()?;
    if !d.wb.calc.recalculates_on_save() {
        return Ok(());
    }
    let mut wb = (*d.wb).clone();
    d.calc.recalc_all(&mut wb);
    d.last_data_tables_recalculated = crate::cmd::whatif::recalc_data_tables(&mut d.calc, &mut wb, None);
    if wb != *d.wb {
        d.wb = std::sync::Arc::new(wb);
    }
    Ok(())
}

/// File › Close closes the active window; the workbook closes with its last window.
fn close(s: &mut Session, p: &Json) -> Result<Json> {
    if !bool_param(p, "document").unwrap_or(false)
        && let Some(id) = s.active_window()
        && let Some(doc) = s.window(id).map(|w| w.doc_uid)
        && s.windows().iter().filter(|w| w.doc_uid == doc).count() > 1
    {
        s.close_window(id);
        return Ok(json!({"closed": true, "document": false}));
    }
    let force = bool_param(p, "force").unwrap_or(false);
    let d = s.doc()?;
    if d.is_dirty() && !force {
        s.ui_requests.push(crate::UiRequest::Dialog("saveChanges".into(), json!({"title": d.display_title()})));
        return Ok(json!({"closed": false, "dirty": true}));
    }
    let i = s.active_index();
    s.close_document(i);
    Ok(json!({"closed": true}))
}

fn export(s: &mut Session, p: &Json, ext: &str) -> Result<Json> {
    let path = str_param(p, "path").ok_or_else(|| bad("file.export", "missing `path`"))?.to_string();
    recalculate_before_save(s)?;
    let d = s.doc()?;
    let wb = (*d.wb).clone();
    if p.get("sheet").is_some() {
        wb.set_active_sheet(target_sheet(s, p)?);
    }
    let target = if path.ends_with(&format!(".{ext}")) { path.clone() } else { format!("{path}.{ext}") };
    let bytes = if ext == "csv" && bool_param(p, "values").unwrap_or(false) {
        crate::io::csv_values_bytes(&wb)?
    } else {
        crate::io::save_bytes(&wb, &target)?
    };
    crate::io::write_file(&target, &bytes)?;
    Ok(json!({"path": target, "bytes": bytes.len()}))
}

/// The longest file password, in characters (Excel's Encrypt Document box stops there).
pub const MAX_OPEN_PASSWORD_CHARS: usize = 255;

/// File › Info › Protect Workbook › Encrypt with Password: sets, replaces or (with `""`) removes
/// the password `.xlsx`/`.xlsm` saves are encrypted with. Not undoable, but the workbook then
/// needs saving. Neither the result nor an error ever holds the password.
fn encrypt_with_password(s: &mut Session, p: &Json) -> Result<Json> {
    const ID: &str = "file.encryptWithPassword";
    let password = match p.get("password") {
        None | Some(Json::Null) => None,
        Some(Json::String(pw)) => Some(pw.as_str()),
        Some(_) => return Err(bad(ID, "the password must be text")),
    };
    let d = s.doc_mut()?;
    let Some(pw) = password else {
        return Ok(json!({"encrypted": d.wb.open_password.is_some()}));
    };
    if pw.chars().count() > MAX_OPEN_PASSWORD_CHARS {
        return Err(bad(ID, format!("a password can be at most {MAX_OPEN_PASSWORD_CHARS} characters")));
    }
    let new = (!pw.is_empty()).then(|| gridcraft_model::OpenPassword::new(pw));
    // A changed workbook (a new `Arc`, unlike the saved one) needs saving.
    std::sync::Arc::make_mut(&mut d.wb).open_password = new;
    d.revision += 1;
    Ok(json!({"encrypted": d.wb.open_password.is_some()}))
}

fn properties(s: &mut Session, p: &Json) -> Result<Json> {
    edit(s, |cx| {
        let pr = &mut cx.wb.props;
        for (k, slot) in [
            ("title", &mut pr.title),
            ("subject", &mut pr.subject),
            ("author", &mut pr.author),
            ("company", &mut pr.company),
            ("keywords", &mut pr.keywords),
            ("description", &mut pr.description),
        ] {
            if let Some(v) = str_param(p, k) {
                *slot = v.to_string();
            }
        }
        Ok(serde_json::to_value(&cx.wb.props).unwrap_or_default())
    })
}

/// The longest password to modify: the legacy hash `.xlsx` stores it as keeps 15 characters.
const MAX_MODIFY_PASSWORD_CHARS: usize = 15;
/// The longest `userName` kept beside a password to modify in `<fileSharing>`.
const MAX_RESERVATION_USER_CHARS: usize = 54;

fn reservation_report(r: Option<&gridcraft_model::WriteReservation>) -> Json {
    json!({
        "modifyPassword": r.is_some_and(|r| r.password.is_some()),
        "readOnlyRecommended": r.is_some_and(|r| r.read_only_recommended),
    })
}

/// Save As › Tools › General Options: the password to modify and read-only recommended. Every
/// value is checked before anything changes; the password never appears in a result or error.
fn general_options(s: &mut Session, p: &Json) -> Result<Json> {
    const ID: &str = "file.generalOptions";
    let password = match p.get("modifyPassword") {
        None | Some(Json::Null) => None,
        Some(Json::String(pw)) if pw.chars().count() <= MAX_MODIFY_PASSWORD_CHARS => Some(pw.clone()),
        Some(Json::String(_)) => return Err(bad(ID, "`modifyPassword` can be at most 15 characters")),
        Some(_) => return Err(bad(ID, "`modifyPassword` must be a string")),
    };
    let recommended = match p.get("readOnlyRecommended") {
        None | Some(Json::Null) => None,
        Some(Json::Bool(b)) => Some(*b),
        Some(_) => return Err(bad(ID, "`readOnlyRecommended` must be true or false")),
    };
    if password.is_none() && recommended.is_none() {
        return Ok(reservation_report(s.doc()?.wb.write_reservation.as_ref()));
    }
    let user: String = s.prefs.user_name.chars().take(MAX_RESERVATION_USER_CHARS).collect::<String>().trim().to_string();
    let user = if user.is_empty() { gridcraft_core::brand::DEFAULT_USER.to_string() } else { user };
    let sets_password = password.as_deref().is_some_and(|pw| !pw.is_empty());
    edit(s, |cx| {
        let mut r = cx.wb.write_reservation.take().unwrap_or_default();
        if let Some(pw) = password {
            r.password = (!pw.is_empty()).then(|| gridcraft_model::PasswordHash::Legacy(gridcraft_model::password::legacy_hash(&pw)));
        }
        if let Some(b) = recommended {
            r.read_only_recommended = b;
        }
        if r.user_name.is_empty() || sets_password {
            r.user_name = user;
        }
        cx.wb.write_reservation = (r.password.is_some() || r.read_only_recommended).then_some(r);
        Ok(reservation_report(cx.wb.write_reservation.as_ref()))
    })
}

/// File › Options: reports the workbook-level settings and asks the interface to show its Options
/// page. Nothing changes here; every setting has its own command.
fn options(s: &mut Session, _: &Json) -> Result<Json> {
    s.ui_requests.push(crate::UiRequest::Dialog("options".into(), json!({})));
    let calculation = s.active().map(|d| {
        let c = &d.wb.calc;
        let mode = match c.mode {
            gridcraft_model::CalcMode::Automatic => "automatic",
            gridcraft_model::CalcMode::AutomaticExceptTables => "automaticExceptTables",
            gridcraft_model::CalcMode::Manual => "manual",
        };
        json!({"mode": mode, "iterative": c.iterative, "maxIterations": c.max_iterations, "maxChange": c.max_change, "date1904": d.wb.date_system == gridcraft_core::DateSystem::D1904, "precisionAsDisplayed": c.precision_as_displayed, "recalculateBeforeSave": c.recalculate_before_save})
    });
    Ok(json!({"calculation": calculation}))
}

fn activate_window(s: &mut Session, p: &Json) -> Result<Json> {
    let id = match u32_param(p, "index").filter(|_| p.get("window").is_none_or(Json::is_null) && p.get("doc").is_none_or(Json::is_null)) {
        Some(i) => {
            let uid = s.documents().get(i as usize).map(|d| d.uid).ok_or_else(|| bad("window.activate", "no such window"))?;
            s.doc_window(uid).ok_or_else(|| bad("window.activate", "no such window"))?
        }
        None if p.get("window").is_none_or(Json::is_null) && p.get("doc").is_none_or(Json::is_null) => {
            return Err(bad("window.activate", "missing `window`"));
        }
        None => super::extra::window_param(s, "window.activate", p)?,
    };
    s.unhide_window(id);
    ok()
}

/// Ctrl+F6 / Ctrl+Shift+F6: activates the next (or previous) visible window in the window list,
/// wrapping at either end. Hidden windows are skipped and never unhidden.
fn next_window(s: &mut Session, p: &Json) -> Result<Json> {
    let previous = match p.get("previous") {
        None | Some(Json::Null) => false,
        Some(Json::Bool(b)) => *b,
        Some(_) => return Err(bad("window.next", "`previous` must be true or false")),
    };
    let visible: Vec<u64> = s.windows().iter().filter(|w| !w.hidden).map(|w| w.id).collect();
    let n = visible.len();
    let current = s.active_window();
    let target = match current.and_then(|a| visible.iter().position(|&w| w == a)) {
        Some(i) if n > 0 => visible.get(if previous { (i + n - 1) % n } else { (i + 1) % n }).copied(),
        _ if previous => visible.last().copied(),
        _ => visible.first().copied(),
    };
    let Some(id) = target else { return Ok(json!({"window": current})) };
    if Some(id) != current {
        s.activate_window(id);
    }
    Ok(json!({"window": s.active_window()}))
}

fn close_window(s: &mut Session, p: &Json) -> Result<Json> {
    let id = super::extra::window_param(s, "window.close", p)?;
    let doc = s.window(id).map(|w| w.doc_uid).unwrap_or_default();
    if s.windows().iter().filter(|w| w.doc_uid == doc).count() > 1 {
        s.close_window(id);
        return Ok(json!({"closed": true, "document": false}));
    }
    let force = bool_param(p, "force").unwrap_or(false);
    let d = s.documents().iter().find(|d| d.uid == doc).ok_or(crate::EngineError::NoDocument)?;
    if d.is_dirty() && !force {
        let title = d.display_title();
        s.activate_window(id);
        s.ui_requests.push(crate::UiRequest::Dialog("saveChanges".into(), json!({"title": title})));
        return Ok(json!({"closed": false, "dirty": true}));
    }
    s.close_window(id);
    Ok(json!({"closed": true, "document": true}))
}
