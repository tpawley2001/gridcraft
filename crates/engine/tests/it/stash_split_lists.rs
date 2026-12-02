//! Custom views, scripts and the watch list are stored in hidden defined names. Excel limits a
//! name's formula to 8,192 characters and a string literal to 255 (UTF-16 units), so a long list
//! must be split over several names, and the lists must still read back after a save.

use gridcraft_engine::model::Workbook;
use gridcraft_engine::{DocState, Session, Trust, io};
use serde_json::{Value as Json, json};

fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

/// Saves the active workbook as .xlsx, reopens it in a new session and returns both.
fn round_trip(s: &Session) -> (Workbook, Session) {
    let bytes = io::save_bytes(&s.doc().unwrap().wb, "lists.xlsx").expect("save");
    let (wb, _) = io::open_bytes("lists.xlsx", &bytes).expect("open");
    let mut again = Session::new();
    again.add_document(DocState::new(wb.clone(), None, "lists".into(), Trust::FromFile));
    (wb, again)
}

/// The contents of each `"..."` literal in a formula, `""` read as one quote.
fn literals(formula: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = formula.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '"' {
            continue;
        }
        let mut lit = String::new();
        while let Some(c) = chars.next() {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    lit.push('"');
                } else {
                    break;
                }
            } else {
                lit.push(c);
            }
        }
        out.push(lit);
    }
    out
}

/// Every defined name the file holds keeps within Excel's limits.
fn assert_names_within_excel_limits(wb: &Workbook) {
    for n in &wb.names {
        let len = n.formula.encode_utf16().count();
        assert!(len <= 8_192, "{}: formula is {len} characters", n.name);
        for lit in literals(&n.formula) {
            let units = lit.encode_utf16().count();
            assert!(units <= 255, "{}: a string literal is {units} characters", n.name);
        }
    }
}

fn has_name(wb: &Workbook, name: &str) -> bool {
    wb.names.iter().any(|n| n.name.eq_ignore_ascii_case(name))
}

fn view_name(i: usize) -> String {
    format!("View{i:02}{}", "V".repeat(240))
}

#[test]
fn many_long_custom_views_save_within_limits_and_read_back() {
    let mut s = session();
    for i in 0..40 {
        s.execute("view.customViews", json!({"save": view_name(i)})).unwrap();
    }
    let (wb, mut again) = round_trip(&s);
    assert_names_within_excel_limits(&wb);
    assert!(!has_name(&wb, "_sc_custom_views"), "the views are no longer kept in one legacy name");
    let listed = again.execute("view.customViews", json!({})).unwrap();
    let obj = listed.as_object().unwrap_or_else(|| panic!("views list is an object: {listed}"));
    assert_eq!(obj.len(), 40, "all 40 views read back");
    for i in 0..40 {
        assert!(obj.contains_key(&view_name(i)), "view {i} reads back");
    }
}

#[test]
fn a_long_script_saves_within_limits_and_reads_back() {
    let mut s = session();
    let cmds: Vec<Json> = (1..=400).map(|r| json!({"command": "range.setValues", "params": {"range": format!("A{r}"), "values": [[r]]}})).collect();
    s.execute("automate.newScript", json!({"name": "big", "commands": cmds})).unwrap();
    let (wb, mut again) = round_trip(&s);
    assert_names_within_excel_limits(&wb);
    assert!(!has_name(&wb, "_sc_scripts"), "the scripts are no longer kept in one legacy name");
    let listed = again.execute("automate.allScripts", json!({})).unwrap();
    let big = listed.as_array().and_then(|a| a.iter().find(|x| x["name"] == "big")).cloned();
    let big = big.unwrap_or_else(|| panic!("script `big` reads back: {listed}"));
    assert_eq!(big["steps"], 400, "{big}");
}

#[test]
fn a_long_watch_list_saves_within_limits_and_reads_back() {
    let mut s = session();
    for r in 1..=600 {
        s.execute("formulas.watchWindow", json!({"add": format!("Sheet1!A{r}")})).unwrap();
    }
    let (wb, mut again) = round_trip(&s);
    assert_names_within_excel_limits(&wb);
    assert!(!has_name(&wb, "_sc_watch"), "the watch list is no longer kept in one legacy name");
    let listed = again.execute("formulas.watchWindow", json!({})).unwrap();
    let rows = listed.as_array().unwrap_or_else(|| panic!("watch list is an array: {listed}"));
    assert_eq!(rows.len(), 600);
    assert_eq!(rows[0]["cell"], "Sheet1!A1");
    assert_eq!(rows[599]["cell"], "Sheet1!A600");
}

#[test]
fn legacy_single_names_still_read_and_a_new_write_replaces_them() {
    let mut s = session();
    let define = |s: &mut Session, name: &str, refers_to: &str| {
        // `force`: the name commands refuse GridCraft's own data names otherwise.
        s.execute("formulas.defineName", json!({"name": name, "refersTo": refers_to, "force": true})).unwrap();
    };
    define(&mut s, "_sc_custom_views", "\"{\"\"old\"\":{}}\"");
    define(&mut s, "_sc_scripts", "\"{\"\"legacy\"\":[{\"\"command\"\":\"\"edit.undo\"\",\"\"params\"\":{}}]}\"");
    define(&mut s, "_sc_watch", "\"[\"\"Sheet1!B2\"\"]\"");

    let views = s.execute("view.customViews", json!({})).unwrap();
    assert!(views.get("old").is_some(), "legacy view reads: {views}");
    let scripts = s.execute("automate.allScripts", json!({})).unwrap();
    assert!(scripts.as_array().is_some_and(|a| a.iter().any(|x| x["name"] == "legacy" && x["steps"] == 1)), "legacy script reads: {scripts}");
    let watch = s.execute("formulas.watchWindow", json!({})).unwrap();
    assert!(watch.as_array().is_some_and(|a| a.len() == 1 && a[0]["cell"] == "Sheet1!B2"), "legacy watch reads: {watch}");

    let views = s.execute("view.customViews", json!({"save": "new"})).unwrap();
    assert!(views.get("old").is_some() && views.get("new").is_some(), "{views}");
    let wb = &s.doc().unwrap().wb;
    assert!(!has_name(wb, "_sc_custom_views"), "writing the views replaces the legacy name");
    assert_names_within_excel_limits(wb);
}
