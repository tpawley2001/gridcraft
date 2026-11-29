//! File > Info > Protect Workbook > Encrypt with Password: `file.encryptWithPassword` adds,
//! changes or removes the password a workbook is encrypted with when saved as `.xlsx`/`.xlsm`.
//! An empty password removes the encryption; `{}` only reports whether there is one.

use gridcraft_core::{CellRef, Value};
use gridcraft_engine::{Session, io};
use gridcraft_xlsx::Format;
use serde_json::json;

const PASSWORD: &str = "Tr3asure-Map";

fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("cell.set", json!({"cell": "A1", "input": "42"})).unwrap();
    s
}

fn saved(s: &Session, name: &str) -> Vec<u8> {
    io::save_bytes(&s.doc().unwrap().wb, name).unwrap()
}

fn a1(bytes: &[u8], name: &str, password: Option<&str>) -> Value {
    let (wb, _) = io::open_bytes_with_password(name, bytes, password).unwrap();
    wb.sheet(0).unwrap().value(CellRef::parse("A1").unwrap())
}

fn encrypt(s: &mut Session, p: serde_json::Value) -> serde_json::Value {
    s.execute("file.encryptWithPassword", p).unwrap()
}

#[test]
fn a_password_added_to_a_plain_workbook_encrypts_the_saved_file() {
    let mut s = session();
    assert_eq!(encrypt(&mut s, json!({})), json!({"encrypted": false}));
    let r = encrypt(&mut s, json!({"password": PASSWORD}));
    assert_eq!(r, json!({"encrypted": true}));
    assert!(!r.to_string().contains(PASSWORD));
    assert_eq!(encrypt(&mut s, json!({})), json!({"encrypted": true}));
    for name in ["a.xlsx", "a.xlsm"] {
        let bytes = saved(&s, name);
        assert_eq!(gridcraft_xlsx::sniff(&bytes), Format::Encrypted, "{name}");
        let msg = io::open_bytes_with_password(name, &bytes, None).unwrap_err().to_string();
        assert!(msg.contains(io::PASSWORD_REQUIRED), "{name}: {msg}");
        // Case-sensitive.
        let msg = io::open_bytes_with_password(name, &bytes, Some("tr3asure-map")).unwrap_err().to_string();
        assert!(msg.contains(io::WRONG_PASSWORD), "{name}: {msg}");
        assert_eq!(a1(&bytes, name, Some(PASSWORD)), Value::Number(42.0), "{name}");
    }
}

#[test]
fn the_password_can_be_changed() {
    let mut s = session();
    encrypt(&mut s, json!({"password": "first"}));
    encrypt(&mut s, json!({"password": PASSWORD}));
    let bytes = saved(&s, "a.xlsx");
    let msg = io::open_bytes_with_password("a.xlsx", &bytes, Some("first")).unwrap_err().to_string();
    assert!(msg.contains(io::WRONG_PASSWORD), "{msg}");
    assert_eq!(a1(&bytes, "a.xlsx", Some(PASSWORD)), Value::Number(42.0));
}

#[test]
fn an_empty_password_removes_the_encryption_of_an_opened_encrypted_workbook() {
    let mut s = session();
    encrypt(&mut s, json!({"password": PASSWORD}));
    let bytes = saved(&s, "a.xlsx");
    let path = std::env::temp_dir().join(format!("gridcraft-encrypt-cmd-{}.xlsx", std::process::id()));
    std::fs::write(&path, &bytes).unwrap();
    let mut s = Session::new();
    s.execute("file.open", json!({"path": path.to_str().unwrap(), "password": PASSWORD})).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(encrypt(&mut s, json!({})), json!({"encrypted": true}));
    assert_eq!(encrypt(&mut s, json!({"password": ""})), json!({"encrypted": false}));
    let plain = saved(&s, "a.xlsx");
    assert_ne!(gridcraft_xlsx::sniff(&plain), Format::Encrypted);
    assert_eq!(a1(&plain, "a.xlsx", None), Value::Number(42.0));
}

#[test]
fn bad_passwords_are_refused_and_change_nothing() {
    let mut s = session();
    encrypt(&mut s, json!({"password": PASSWORD}));
    // 255 characters (not bytes) is the longest; 'é' is two bytes.
    let longest: String = "é".repeat(255);
    assert_eq!(encrypt(&mut s, json!({"password": longest})), json!({"encrypted": true}));
    let too_long: String = "x".repeat(256);
    let err = s.execute("file.encryptWithPassword", json!({"password": too_long})).unwrap_err().to_string();
    assert!(!err.contains(&too_long));
    assert!(s.execute("file.encryptWithPassword", json!({"password": 5})).is_err());
    // Still the 255-character password set before the refusals.
    let bytes = saved(&s, "a.xlsx");
    assert_eq!(a1(&bytes, "a.xlsx", Some(&"é".repeat(255))), Value::Number(42.0));
}

#[test]
fn the_command_is_listed_under_file() {
    let s = Session::new();
    let info = s.commands().into_iter().find(|c| c.id == "file.encryptWithPassword").expect("file.encryptWithPassword is not in the command list");
    assert_eq!(info.menu, vec!["File", "Info"]);
}
