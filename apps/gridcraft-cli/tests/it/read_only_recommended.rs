//! A workbook saved "read-only recommended" (`<fileSharing readOnlyRecommended="1"/>`, ECMA-376 Part 1
//! §18.2.10): `file.open` reports the recommendation when it opens read-write, `readOnly: true` opens it
//! read-only even without a password to modify, and the recommendation survives Save As.
use gridcraft_engine::Session;
use gridcraft_engine::model::{PasswordHash, Workbook, WriteReservation};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::Command;

const PW: &str = "synthetic-modify-pw";

fn dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("gridcraft-ro-recommended-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn book(dir: &Path, name: &str, recommended: bool, password: bool) -> String {
    let mut wb = Workbook::new();
    if recommended || password {
        wb.write_reservation = Some(WriteReservation {
            read_only_recommended: recommended,
            password: password.then(|| PasswordHash::new_sha512(PW, b"0123456789abcdef")),
            ..Default::default()
        });
    }
    let path = dir.join(name);
    std::fs::write(&path, gridcraft_engine::io::save_bytes(&wb, name).unwrap()).unwrap();
    path.to_str().unwrap().to_string()
}

fn recommended_flag(r: &serde_json::Value) -> bool {
    r.get("readOnlyRecommended").and_then(serde_json::Value::as_bool) == Some(true)
}

#[test]
fn recommended_file_opens_read_write_and_reports_the_recommendation() {
    let d = dir("rw");
    let f = book(&d, "Rec.xlsx", true, false);
    for params in [json!({"path": &f}), json!({"path": &f, "readOnly": false})] {
        let mut s = Session::new();
        let r = s.run("file.open", params.clone()).unwrap();
        assert!(recommended_flag(&r), "{params} -> {r}");
        let doc = s.active().unwrap();
        assert_eq!(doc.path.as_deref(), Some(f.as_str()), "{params}");
        assert!(doc.read_only_source.is_none(), "{params}");
    }
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn read_only_true_opens_a_recommended_file_read_only() {
    let d = dir("ro");
    let f = book(&d, "Rec.xlsx", true, false);
    let mut s = Session::new();
    let r = s.run("file.open", json!({"path": &f, "readOnly": true})).unwrap();
    assert!(!recommended_flag(&r), "{r}");
    let doc = s.active().unwrap();
    assert_eq!(doc.read_only_source.as_deref(), Some(f.as_str()));
    assert!(doc.path.is_none());

    // Save As to another file keeps the recommendation.
    let out = d.join("out.xlsx");
    s.run("file.saveAs", json!({"path": out.to_str().unwrap()})).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(std::fs::read(&out).unwrap())).unwrap();
    let mut xml = String::new();
    std::io::Read::read_to_string(&mut zip.by_name("xl/workbook.xml").unwrap(), &mut xml).unwrap();
    assert!(xml.contains("readOnlyRecommended=\"1\""), "{xml}");
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn read_only_flag_is_ignored_for_an_unreserved_file() {
    let d = dir("plain");
    let f = book(&d, "Plain.xlsx", false, false);
    let mut s = Session::new();
    let r = s.run("file.open", json!({"path": &f, "readOnly": true})).unwrap();
    assert!(!recommended_flag(&r), "{r}");
    let doc = s.active().unwrap();
    assert!(doc.read_only_source.is_none());
    assert_eq!(doc.path.as_deref(), Some(f.as_str()));
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn right_modify_password_still_reports_the_recommendation() {
    let d = dir("pw");
    let f = book(&d, "RecPw.xlsx", true, true);
    let mut s = Session::new();
    let r = s.run("file.open", json!({"path": &f, "modifyPassword": PW})).unwrap();
    assert!(recommended_flag(&r), "{r}");
    let doc = s.active().unwrap();
    assert!(doc.read_only_source.is_none());
    assert_eq!(doc.path.as_deref(), Some(f.as_str()));
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn cli_opens_a_recommended_file_read_only_with_a_note() {
    let d = dir("cli");
    let f = book(&d, "Rec.xlsx", true, false);
    let o = Command::new(env!("CARGO_BIN_EXE_gridcraft-cli")).args(["info", f.as_str()]).output().unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(o.status.success(), "{err}");
    assert!(err.contains("recommended read-only"), "{err}");
    std::fs::remove_dir_all(d).unwrap();
}
