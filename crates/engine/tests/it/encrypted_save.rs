//! A workbook opened with its password is saved encrypted with the same password, as Excel keeps
//! a workbook's encryption password across Save. Agile encryption ([MS-OFFCRYPTO] 2.3.4.10) is
//! written; workbooks Excel opens with its default password (`VelvetSweatshop`) stay plain, and
//! formats with no package encryption (CSV, the native JSON) are written in the clear, without
//! the password anywhere in them.

use gridcraft_core::{CellRef, Value};
use gridcraft_engine::{Session, io};
use gridcraft_model::Workbook;
use gridcraft_xlsx::Format;
use serde_json::json;

const PASSWORD: &str = "Tr3asure-Map";

/// A workbook with 42 in A1 and "gold" in B1, saved as a plain package named `name`.
fn package(name: &str) -> Vec<u8> {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("cell.set", json!({"cell": "A1", "input": "42"})).unwrap();
    s.execute("cell.set", json!({"cell": "B1", "input": "gold"})).unwrap();
    io::save_bytes(&s.doc().unwrap().wb, name).unwrap()
}

fn cell(wb: &Workbook, a1: &str) -> Value {
    wb.sheet(0).unwrap().value(CellRef::parse(a1).unwrap())
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

/// `saved` is an encrypted package that needs `PASSWORD`: none and a wrong one are refused, the
/// right one opens it with its values.
fn assert_needs_password(saved: &[u8], name: &str) {
    assert_eq!(gridcraft_xlsx::sniff(saved), Format::Encrypted, "{name}: saved without encryption");
    assert!(!contains(saved, PASSWORD.as_bytes()), "{name}: the password is in the saved bytes");
    let msg = io::open_bytes_with_password(name, saved, None).unwrap_err().to_string();
    assert!(msg.contains(io::PASSWORD_REQUIRED), "{name}: {msg}");
    let msg = io::open_bytes_with_password(name, saved, Some("tr3asure-map")).unwrap_err().to_string();
    assert!(msg.contains(io::WRONG_PASSWORD), "{name}: {msg}");
    let (wb, _) = io::open_bytes_with_password(name, saved, Some(PASSWORD)).unwrap();
    assert_eq!(cell(&wb, "A1"), Value::Number(42.0), "{name}");
    assert_eq!(cell(&wb, "B1"), Value::Text("gold".into()), "{name}");
}

#[test]
fn agile_xlsx_opened_with_its_password_saves_encrypted() {
    let file = gridcraft_xlsx::testing::encrypt_workbook(&package("book.xlsx"), PASSWORD);
    let (wb, warnings) = io::open_bytes_with_password("Book.xlsx", &file, Some(PASSWORD)).unwrap();
    assert_eq!(warnings.first().map(String::as_str), Some(io::DECRYPTED_NOTICE), "{warnings:?}");
    assert!(!io::DECRYPTED_NOTICE.contains("without the password"), "the notice still says the password is dropped");
    assert!(!format!("{wb:?}").contains(PASSWORD), "Debug output shows the password");
    let saved = io::save_bytes(&wb, "Book.xlsx").unwrap();
    assert_needs_password(&saved, "Book.xlsx");
    // Saved again after reopening: still encrypted.
    let (again, _) = io::open_bytes_with_password("Book.xlsx", &saved, Some(PASSWORD)).unwrap();
    assert_needs_password(&io::save_bytes(&again, "Book.xlsx").unwrap(), "Book.xlsx");
}

#[test]
fn standard_xlsx_opened_with_its_password_saves_encrypted() {
    let file = gridcraft_xlsx::testing::encrypt_workbook_standard(&package("book.xlsx"), PASSWORD);
    let (wb, _) = io::open_bytes_with_password("Book.xlsx", &file, Some(PASSWORD)).unwrap();
    assert_needs_password(&io::save_file_bytes(&wb, "Book.xlsx").unwrap(), "Book.xlsx");
}

#[test]
fn encrypted_xlsm_saves_encrypted_as_xlsm() {
    let file = gridcraft_xlsx::testing::encrypt_workbook(&package("book.xlsm"), PASSWORD);
    let (wb, _) = io::open_bytes_with_password("Book.xlsm", &file, Some(PASSWORD)).unwrap();
    assert_needs_password(&io::save_bytes(&wb, "Book.xlsm").unwrap(), "Book.xlsm");
}

#[test]
fn default_password_workbook_saves_plain() {
    let file = gridcraft_xlsx::testing::encrypt_workbook(&package("book.xlsx"), "VelvetSweatshop");
    let (wb, _) = io::open_bytes("Book.xlsx", &file).unwrap();
    let saved = io::save_bytes(&wb, "Book.xlsx").unwrap();
    assert_ne!(gridcraft_xlsx::sniff(&saved), Format::Encrypted);
    let (again, _) = io::open_bytes("Book.xlsx", &saved).unwrap();
    assert_eq!(cell(&again, "A1"), Value::Number(42.0));
}

#[test]
fn text_and_native_saves_of_a_decrypted_workbook_never_carry_the_password() {
    let file = gridcraft_xlsx::testing::encrypt_workbook(&package("book.xlsx"), PASSWORD);
    let (wb, _) = io::open_bytes_with_password("Book.xlsx", &file, Some(PASSWORD)).unwrap();
    let csv = io::save_bytes(&wb, "Book.csv").unwrap();
    assert!(contains(&csv, b"42") && contains(&csv, b"gold"), "{}", String::from_utf8_lossy(&csv));
    assert!(!contains(&csv, PASSWORD.as_bytes()));
    let json_path = format!("Book.{}", craft_gridcraft_format_extension());
    let native = io::save_bytes(&wb, &json_path).unwrap();
    assert!(!contains(&native, PASSWORD.as_bytes()), "the native file holds the password");
    let mut s = Session::new();
    s.new_workbook();
    // A workbook that was never encrypted stays plain.
    let plain = io::save_bytes(&s.doc().unwrap().wb, "Plain.xlsx").unwrap();
    assert_ne!(gridcraft_xlsx::sniff(&plain), Format::Encrypted);
}

/// The native format's extension, as `FileKind::from_path` recognises it.
fn craft_gridcraft_format_extension() -> &'static str {
    ["gridcraft", "gcjson", "json", "scjson"]
        .into_iter()
        .find(|e| io::FileKind::from_path(&format!("x.{e}")) == Some(io::FileKind::Json))
        .expect("a native extension")
}
