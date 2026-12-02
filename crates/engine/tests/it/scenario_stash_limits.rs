//! Scenario Manager data lives in hidden workbook names. Excel accepts a formula of at most 8,192
//! characters (ECMA-376 Part 1 18.18.35, with Excel's limit), so however many scenarios a workbook
//! holds, no saved name formula may pass that limit, and the scenarios must survive the round trip.

use gridcraft_engine::Session;
use gridcraft_model::DefinedName;
use serde_json::{Value as Json, json};

fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

fn listed(s: &mut Session) -> Vec<Json> {
    s.execute("data.scenarioManager", json!({"sheet": "*"})).unwrap()["scenarios"].as_array().unwrap().clone()
}

fn reopen(s: &mut Session) {
    let b64 = s.execute("file.saveBytes", json!({"format": "xlsx"})).unwrap()["base64"].as_str().unwrap().to_string();
    s.execute("file.open", json!({"name": "scenarios.xlsx", "base64": b64})).unwrap();
}

#[test]
fn many_long_scenarios_keep_every_name_formula_within_excel_limit() {
    let mut s = session();
    for i in 0..40 {
        let comment = format!("{i:02}{}", "c".repeat(253));
        s.execute("data.scenarioAdd", json!({"name": format!("S{i}"), "changing": "B2:B4", "values": [i, 2, 3], "comment": comment})).unwrap();
    }
    let bytes = gridcraft_xlsx::write_xlsx(&s.doc().unwrap().wb).unwrap();
    let (wb, _) = gridcraft_xlsx::read_xlsx(&bytes).unwrap();
    for n in &wb.names {
        assert!(n.formula.chars().count() <= 8192, "{} has a {}-character formula", n.name, n.formula.chars().count());
    }
    reopen(&mut s);
    let l = listed(&mut s);
    assert_eq!(l.len(), 40);
    for (i, sc) in l.iter().enumerate() {
        assert_eq!(sc["name"], format!("S{i}"));
        assert_eq!(sc["comment"].as_str().unwrap(), format!("{i:02}{}", "c".repeat(253)));
        assert_eq!(sc["values"], json!([i, 2, 3]));
    }
}

#[test]
fn legacy_single_name_scenarios_still_load_and_move_on_the_next_write() {
    let mut s = session();
    std::sync::Arc::make_mut(&mut s.active_mut().unwrap().wb).names.push(DefinedName {
        name: "_sc_scenarios".into(),
        scope: None,
        formula: r#""[{""name"":""Old"",""sheet"":""Sheet1"",""changing"":""B2"",""values"":[7],""comment"":""k""}]""#.into(),
        comment: String::new(),
        hidden: true,
    });
    let l = listed(&mut s);
    assert_eq!(l.len(), 1);
    assert_eq!(l[0]["name"], "Old");
    s.execute("data.scenarioAdd", json!({"name": "New", "changing": "B3", "values": [8]})).unwrap();
    let names: Vec<String> = listed(&mut s).iter().map(|x| x["name"].as_str().unwrap().to_string()).collect();
    assert_eq!(names, ["Old", "New"]);
    assert!(s.doc().unwrap().wb.names.iter().all(|n| !n.name.eq_ignore_ascii_case("_sc_scenarios")));
    reopen(&mut s);
    assert_eq!(listed(&mut s).len(), 2);
}

#[test]
fn deleting_the_last_scenario_leaves_no_scenario_data() {
    let mut s = session();
    let before: Vec<String> = s.doc().unwrap().wb.names.iter().map(|n| n.name.clone()).collect();
    s.execute("data.scenarioAdd", json!({"name": "Only", "changing": "B2", "values": [1], "comment": "x".repeat(9000)})).unwrap();
    s.execute("data.scenarioDelete", json!({"name": "Only"})).unwrap();
    let after: Vec<String> = s.doc().unwrap().wb.names.iter().map(|n| n.name.clone()).collect();
    assert_eq!(after, before);
    assert!(listed(&mut s).is_empty());
}
