//! The Scenario Manager keeps its scenarios in the worksheet's own scenario list (the one .xlsx
//! `<scenarios>` reads and writes, ECMA-376 Part 1 18.3.1.76), so scenarios made in Excel show up
//! here and ours show up in Excel. Old workbooks that kept them in hidden names still load.

use gridcraft_core::{CellRef, Value};
use gridcraft_engine::Session;
use gridcraft_model::{DefinedName, ScenarioDef, ScenarioInputCell, Scenarios};
use serde_json::{Value as Json, json};

fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

fn listed(s: &mut Session) -> Vec<Json> {
    s.execute("data.scenarioManager", json!({"sheet": "*"})).unwrap()["scenarios"].as_array().unwrap().clone()
}

fn input(r: &str, val: &str) -> ScenarioInputCell {
    ScenarioInputCell { r: r.into(), val: val.into(), ..Default::default() }
}

fn def(name: &str, cells: Vec<ScenarioInputCell>) -> ScenarioDef {
    ScenarioDef { name: name.into(), locked: true, cells, ..Default::default() }
}

fn set_field(s: &mut Session, sc: Scenarios) {
    let wb = std::sync::Arc::make_mut(&mut s.active_mut().unwrap().wb);
    std::sync::Arc::make_mut(&mut wb.sheets[0]).scenarios = Some(sc);
}

fn field(s: &Session) -> Option<Scenarios> {
    s.doc().unwrap().wb.sheets[0].scenarios.clone()
}

fn value(s: &Session, a1: &str) -> Value {
    s.doc().unwrap().wb.sheets[0].value(CellRef::parse(a1).unwrap())
}

fn xlsx(s: &mut Session) -> String {
    let bytes = gridcraft_xlsx::write_xlsx(&s.doc().unwrap().wb).unwrap();
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut out = String::new();
    std::io::Read::read_to_string(&mut z.by_name("xl/worksheets/sheet1.xml").unwrap(), &mut out).unwrap();
    out
}

fn no_scenario_names(s: &Session) -> bool {
    s.doc().unwrap().wb.names.iter().all(|n| !n.name.to_ascii_lowercase().contains("scenarios"))
}

#[test]
fn a_scenarios_from_the_sheet_are_listed() {
    let mut s = session();
    let mut first = def("Low", vec![input("B2", "5"), input("B3", "abc")]);
    first.comment = Some("from Excel".into());
    set_field(&mut s, Scenarios { list: vec![first, def("High", vec![input("B2", "1.5")])], ..Default::default() });
    let l = listed(&mut s);
    assert_eq!(l.len(), 2, "{l:?}");
    assert_eq!(l[0]["name"], "Low");
    assert_eq!(l[0]["sheet"], "Sheet1");
    assert_eq!(l[0]["changing"], "B2,B3");
    assert_eq!(l[0]["values"], json!([5, "abc"]));
    assert_eq!(l[0]["comment"], "from Excel");
    assert_eq!(l[1]["values"], json!([1.5]));
}

#[test]
fn b_added_scenario_is_written_to_the_sheet_and_the_file() {
    let mut s = session();
    s.execute("data.scenarioAdd", json!({"name": "S", "changing": "B2:B3", "values": [5, "x"]})).unwrap();
    let f = field(&s).expect("scenario stored on the sheet");
    assert_eq!(f.list.len(), 1);
    let d = &f.list[0];
    assert_eq!(d.name, "S");
    assert!(d.locked);
    assert_eq!(d.cells.iter().map(|c| (c.r.as_str(), c.val.as_str())).collect::<Vec<_>>(), [("B2", "5"), ("B3", "x")]);
    assert!(no_scenario_names(&s));
    let xml = xlsx(&mut s);
    assert!(xml.contains("<scenarios"), "{xml}");
    assert!(xml.contains("name=\"S\""), "{xml}");
}

#[test]
fn c_show_applies_values_and_marks_the_scenario_shown() {
    let mut s = session();
    set_field(
        &mut s,
        Scenarios { list: vec![def("A", vec![input("B2", "1")]), def("B", vec![input("B2", "5"), input("B3", "=1+1")])], ..Default::default() },
    );
    s.execute("data.scenarioShow", json!({"name": "B"})).unwrap();
    assert_eq!(value(&s, "B2"), Value::Number(5.0));
    assert_eq!(value(&s, "B3"), Value::from("=1+1"));
    let f = field(&s).unwrap();
    assert_eq!(f.show, Some(1));
    assert_eq!(f.current, Some(1));
}

#[test]
fn d_delete_keeps_current_on_the_same_scenario() {
    let mut s = session();
    set_field(
        &mut s,
        Scenarios {
            current: Some(2),
            list: vec![def("A", vec![input("B2", "1")]), def("B", vec![input("B2", "2")]), def("C", vec![input("B2", "3")])],
            ..Default::default()
        },
    );
    s.execute("data.scenarioDelete", json!({"name": "A"})).unwrap();
    let f = field(&s).unwrap();
    assert_eq!(f.list.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(), ["B", "C"]);
    assert_eq!(f.current, Some(1));
    s.execute("data.scenarioDelete", json!({"name": "C"})).unwrap();
    assert_eq!(field(&s).unwrap().current, None);
    s.execute("data.scenarioDelete", json!({"name": "B"})).unwrap();
    assert!(field(&s).is_none());
}

#[test]
fn e_legacy_hidden_names_move_to_the_sheet_on_open() {
    let mut s = session();
    std::sync::Arc::make_mut(&mut s.active_mut().unwrap().wb).names.push(DefinedName {
        name: "_sc_scenarios".into(),
        scope: None,
        formula: r#""[{""name"":""Old"",""sheet"":""Sheet1"",""changing"":""B2"",""values"":[7],""comment"":""k""}]""#.into(),
        comment: String::new(),
        hidden: true,
    });
    let bytes = gridcraft_xlsx::write_xlsx(&s.doc().unwrap().wb).unwrap();
    let b64 = base64_encode(&bytes);
    s.execute("file.open", json!({"name": "legacy.xlsx", "base64": b64})).unwrap();
    let l = listed(&mut s);
    assert_eq!(l.len(), 1);
    assert_eq!(l[0]["name"], "Old");
    let f = field(&s).expect("moved to the sheet");
    assert_eq!(f.list[0].cells[0].val, "7");
    assert!(no_scenario_names(&s));
}

#[test]
fn f_comment_over_255_characters_is_refused() {
    let mut s = session();
    assert!(s.execute("data.scenarioAdd", json!({"name": "C", "changing": "B2", "values": [1], "comment": "c".repeat(256)})).is_err());
    assert!(s.execute("data.scenarioAdd", json!({"name": "C", "changing": "B2", "values": [1], "comment": "c".repeat(255)})).is_ok());
}

#[test]
fn g_file_flags_survive_other_edits() {
    let mut s = session();
    let mut first =
        def("Kept", vec![ScenarioInputCell { r: "B2".into(), val: "4".into(), deleted: true, num_fmt_id: Some(10), ..Default::default() }]);
    first.hidden = true;
    first.user = Some("Analyst".into());
    set_field(&mut s, Scenarios { list: vec![first.clone()], ..Default::default() });
    s.execute("data.scenarioAdd", json!({"name": "Other", "changing": "B3", "values": [1]})).unwrap();
    let f = field(&s).unwrap();
    assert_eq!(f.list.len(), 2);
    assert_eq!(f.list[0], first);
}

fn base64_encode(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for ch in bytes.chunks(3) {
        let b = [ch[0], *ch.get(1).unwrap_or(&0), *ch.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= ch.len() {
                out.push(char::from(T[((n >> (18 - 6 * i)) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}
