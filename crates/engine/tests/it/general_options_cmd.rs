//! Save As > Tools > General Options: `file.generalOptions` sets the workbook's password to
//! modify and its read-only recommendation. `.xlsx` keeps them in `<fileSharing>` (ECMA-376 Part 1
//! §18.2.12) the way Excel writes them by default: the legacy 16-bit `reservationPassword` hash
//! beside a `userName` of 1 to 54 characters.

use gridcraft_engine::{Session, io};
use gridcraft_model::{PasswordHash, Workbook, password::legacy_hash};
use serde_json::{Value as Json, json};

fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("cell.set", json!({"cell": "A1", "input": "42"})).unwrap();
    s
}

fn options(s: &mut Session, p: Json) -> Json {
    s.execute("file.generalOptions", p).unwrap()
}

fn saved(s: &Session) -> Vec<u8> {
    io::save_bytes(&s.doc().unwrap().wb, "a.xlsx").unwrap()
}

fn reopened(bytes: &[u8]) -> Workbook {
    io::open_bytes("a.xlsx", bytes).unwrap().0
}

/// Opens `bytes` through `file.open` (which checks the password to modify) with `extra` params.
fn open_cmd(bytes: &[u8], tag: &str, extra: Json) -> Result<Json, String> {
    let path = std::env::temp_dir().join(format!("gridcraft-general-options-{tag}-{}.xlsx", std::process::id()));
    std::fs::write(&path, bytes).unwrap();
    let mut p = json!({"path": path.to_str().unwrap()});
    for (k, v) in extra.as_object().unwrap() {
        p[k] = v.clone();
    }
    let r = Session::new().execute("file.open", p).map_err(|e| e.to_string());
    let _ = std::fs::remove_file(&path);
    r
}

#[test]
fn a_password_to_modify_is_saved_as_the_legacy_hash_and_asked_for_on_open() {
    let mut s = session();
    s.execute("options.userName", json!({"name": "Ann Bonny"})).unwrap();
    assert_eq!(options(&mut s, json!({})), json!({"modifyPassword": false, "readOnlyRecommended": false}));
    let r = options(&mut s, json!({"modifyPassword": "pirate"}));
    assert_eq!(r, json!({"modifyPassword": true, "readOnlyRecommended": false}));
    assert!(!r.to_string().contains("pirate"));
    assert_eq!(options(&mut s, json!({})), json!({"modifyPassword": true, "readOnlyRecommended": false}));

    let bytes = saved(&s);
    let r = reopened(&bytes).write_reservation.expect("fileSharing written");
    assert_eq!(r.password, Some(PasswordHash::Legacy(legacy_hash("pirate"))));
    assert_eq!(r.user_name, "Ann Bonny");
    assert!(!r.read_only_recommended);

    let err = open_cmd(&bytes, "none", json!({})).unwrap_err();
    assert!(err.contains(io::MODIFY_PASSWORD_REQUIRED), "{err}");
    let err = open_cmd(&bytes, "wrong", json!({"modifyPassword": "Pirate"})).unwrap_err();
    assert!(err.contains(io::WRONG_PASSWORD), "{err}");
    open_cmd(&bytes, "right", json!({"modifyPassword": "pirate"})).unwrap();
    open_cmd(&bytes, "ro", json!({"readOnly": true})).unwrap();
}

#[test]
fn the_user_name_beside_the_password_is_cut_to_54_characters() {
    let mut s = session();
    let long: String = "Captain ".repeat(8); // 64 characters
    s.execute("options.userName", json!({"name": long})).unwrap();
    options(&mut s, json!({"modifyPassword": "pirate"}));
    let r = reopened(&saved(&s)).write_reservation.unwrap();
    let want: String = long.chars().take(54).collect::<String>().trim_end().to_string();
    assert_eq!(r.user_name, want);
    assert!((1..=54).contains(&r.user_name.chars().count()));
}

#[test]
fn read_only_recommended_alone_needs_no_password() {
    let mut s = session();
    assert_eq!(options(&mut s, json!({"readOnlyRecommended": true})), json!({"modifyPassword": false, "readOnlyRecommended": true}));
    let bytes = saved(&s);
    let r = reopened(&bytes).write_reservation.expect("fileSharing written");
    assert!(r.read_only_recommended);
    assert_eq!(r.password, None);
    open_cmd(&bytes, "rorec", json!({})).unwrap();
}

#[test]
fn both_options_together_and_removing_them() {
    let mut s = session();
    let r = options(&mut s, json!({"modifyPassword": "pirate", "readOnlyRecommended": true}));
    assert_eq!(r, json!({"modifyPassword": true, "readOnlyRecommended": true}));
    // Removing the password keeps the recommendation.
    assert_eq!(options(&mut s, json!({"modifyPassword": ""})), json!({"modifyPassword": false, "readOnlyRecommended": true}));
    let r = reopened(&saved(&s)).write_reservation.unwrap();
    assert_eq!((r.password, r.read_only_recommended), (None, true));
    // Clearing both leaves no fileSharing at all.
    assert_eq!(options(&mut s, json!({"readOnlyRecommended": false})), json!({"modifyPassword": false, "readOnlyRecommended": false}));
    assert!(s.doc().unwrap().wb.write_reservation.is_none());
    assert!(reopened(&saved(&s)).write_reservation.is_none());
}

#[test]
fn bad_options_are_refused_and_change_nothing() {
    let mut s = session();
    options(&mut s, json!({"modifyPassword": "pirate"}));
    // 15 characters is the longest the legacy hash keeps.
    let fifteen = "abcdefghijklmno";
    assert_eq!(options(&mut s, json!({"modifyPassword": fifteen}))["modifyPassword"], true);
    let sixteen = "abcdefghijklmnop";
    let err = s.execute("file.generalOptions", json!({"modifyPassword": sixteen, "readOnlyRecommended": true})).unwrap_err().to_string();
    assert!(!err.contains(sixteen), "{err}");
    assert!(s.execute("file.generalOptions", json!({"modifyPassword": 5})).is_err());
    assert!(s.execute("file.generalOptions", json!({"readOnlyRecommended": "yes", "modifyPassword": ""})).is_err());
    // Still the 15-character password, no recommendation.
    let r = s.doc().unwrap().wb.write_reservation.clone().unwrap();
    assert_eq!(r.password, Some(PasswordHash::Legacy(legacy_hash(fifteen))));
    assert!(!r.read_only_recommended);
}

#[test]
fn the_command_is_listed_under_save_as() {
    let s = Session::new();
    let info = s.commands().into_iter().find(|c| c.id == "file.generalOptions").expect("file.generalOptions is not in the command list");
    assert_eq!(info.menu, vec!["File", "Save As"]);
}
