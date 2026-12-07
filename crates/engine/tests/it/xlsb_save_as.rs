//! Save As Excel Binary Workbook (.xlsb): `file.saveAs` with an .xlsb path and
//! `file.saveBytes {format: "xlsb"}` write the workbook with the .xlsb writer. Until that writer
//! keeps everything, the save is a copy (the document keeps its file and its unsaved changes) and
//! what the writer leaves out is reported: as `warnings` by the commands and as the save-loss
//! question's messages. The file a workbook was imported from is never written over.

use gridcraft_core::{CellRef, Value};
use gridcraft_engine::cmd::file::save_losses;
use gridcraft_engine::{Session, io};
use gridcraft_model::Workbook;
use gridcraft_xlsx::Format;
use serde_json::json;

/// A session with 42 in A1, "gold" in B1 and `=A1+1` in A2.
fn plain() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("cell.set", json!({"cell": "A1", "input": "42"})).unwrap();
    s.execute("cell.set", json!({"cell": "B1", "input": "gold"})).unwrap();
    s.execute("cell.set", json!({"cell": "A2", "input": "=A1+1"})).unwrap();
    s
}

/// [`plain`] with content the .xlsb writer leaves out. If the writer learns to keep tables, give
/// this workbook another kind `gridcraft_xlsx::xlsb_save_losses` still lists.
fn lossy() -> Session {
    let mut s = plain();
    s.execute("cell.set", json!({"cell": "D1", "input": "Item"})).unwrap();
    s.execute("cell.set", json!({"cell": "D2", "input": "rum"})).unwrap();
    s.execute("insert.table", json!({"range": "D1:D2", "header": true})).unwrap();
    assert!(!gridcraft_xlsx::xlsb_save_losses(&s.doc().unwrap().wb).is_empty(), "the fixture must hold something the writer leaves out");
    s
}

fn cell(wb: &Workbook, a1: &str) -> Value {
    wb.sheet(0).unwrap().value(CellRef::parse(a1).unwrap())
}

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("gridcraft-xlsb-save-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn assert_plain_values(bytes: &[u8], what: &str) {
    assert_eq!(gridcraft_xlsx::sniff(bytes), Format::Xlsb, "{what}: not an .xlsb package");
    let (wb, _) = io::open_bytes("copy.xlsb", bytes).unwrap();
    assert_eq!(cell(&wb, "A1"), Value::Number(42.0), "{what}");
    assert_eq!(cell(&wb, "B1"), Value::Text("gold".into()), "{what}");
    assert_eq!(cell(&wb, "A2"), Value::Number(43.0), "{what}");
}

/// Whether the .xlsb writer keeps everything in the session's workbook.
fn keeps_everything(s: &Session) -> bool {
    gridcraft_xlsx::xlsb_save_losses(&s.doc().unwrap().wb).is_empty()
}

/// The `warnings` of a save result, empty when the key is absent.
fn warnings(r: &serde_json::Value) -> Vec<String> {
    r.get("warnings").and_then(|w| w.as_array()).map(|a| a.iter().filter_map(|m| m.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

#[test]
fn save_as_xlsb_writes_a_binary_workbook_that_reads_back() {
    let dir = temp_dir("write");
    let path = dir.join("out.xlsb");
    let mut s = plain();
    let r = s.execute("file.saveAs", json!({"path": path})).expect("Save As .xlsb");
    assert_plain_values(&std::fs::read(&path).unwrap(), "file.saveAs");
    assert_eq!(warnings(&r).is_empty(), keeps_everything(&s), "a warning exactly when the writer leaves something out: {r}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn save_as_xlsb_is_a_copy_the_document_keeps_its_file_and_changes() {
    let dir = temp_dir("copy");
    let own = dir.join("book.xlsx");
    let mut s = plain();
    s.execute("file.saveAs", json!({"path": own})).unwrap();
    assert!(!s.doc().unwrap().is_dirty());
    s.execute("cell.set", json!({"cell": "A1", "input": "7"})).unwrap();
    assert!(s.doc().unwrap().is_dirty());
    s.execute("file.saveAs", json!({"path": dir.join("copy.xlsb")})).expect("Save As .xlsb");
    let d = s.doc().unwrap();
    assert!(d.is_dirty(), "an .xlsb copy does not make the workbook saved");
    assert_eq!(d.path.as_deref(), own.to_str(), "the document's file is still the .xlsx");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn save_bytes_encodes_xlsb() {
    let mut s = plain();
    let r = s.execute("file.saveBytes", json!({"format": "xlsb"})).expect("file.saveBytes xlsb");
    assert!(r["name"].as_str().is_some_and(|n| n.ends_with(".xlsb")), "{r}");
    let bytes = io::base64_decode(r["base64"].as_str().unwrap()).unwrap();
    assert_plain_values(&bytes, "file.saveBytes");
    assert_eq!(warnings(&r).is_empty(), keeps_everything(&s), "{r}");
}

#[test]
fn what_the_writer_leaves_out_is_reported_as_warnings() {
    let dir = temp_dir("warn");
    let mut s = lossy();
    let kinds = gridcraft_xlsx::xlsb_save_losses(&s.doc().unwrap().wb);
    for r in [
        s.execute("file.saveAs", json!({"path": dir.join("lossy.xlsb")})).expect("Save As .xlsb"),
        s.execute("file.saveBytes", json!({"format": "xlsb"})).expect("file.saveBytes xlsb"),
    ] {
        let w = warnings(&r);
        assert_eq!(w.len(), 1, "one message for the .xlsb losses: {w:?}");
        assert!(w[0].contains(".xlsb"), "the message names the format: {w:?}");
        for kind in &kinds {
            assert!(w[0].contains(kind.as_str()), "the message names {kind:?}: {w:?}");
        }
    }
    // The values are written all the same.
    assert_plain_values(&std::fs::read(dir.join("lossy.xlsb")).unwrap(), "lossy save");
    // Saving the same workbook as .xlsx warns about none of this.
    let r = s.execute("file.saveAs", json!({"path": dir.join("full.xlsx")})).unwrap();
    assert!(warnings(&r).is_empty(), "{r}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_save_loss_question_covers_xlsb() {
    let lossy = lossy();
    let plain = plain();
    let to_xlsb = json!({"path": "/tmp/anywhere/book.xlsb"});
    let asked = save_losses(&lossy, "file.saveAs", &to_xlsb);
    assert!(!asked.is_empty(), "an .xlsb save of a workbook with a table is asked about");
    let messages = asked.messages();
    assert_eq!(messages.len(), 1, "{messages:?}");
    for kind in gridcraft_xlsx::xlsb_save_losses(&lossy.doc().unwrap().wb) {
        assert!(messages[0].contains(kind.as_str()), "{messages:?}");
    }
    assert_eq!(
        save_losses(&plain, "file.saveAs", &to_xlsb).is_empty(),
        keeps_everything(&plain),
        "asked exactly when the writer leaves something out"
    );
    assert!(save_losses(&lossy, "file.saveAs", &json!({"path": "/tmp/anywhere/book.xlsx"})).is_empty(), "the .xlsx save keeps the table");
    // Agreeing to one loss is not agreeing to another: the kinds are part of the comparison.
    assert_ne!(asked, save_losses(&plain, "file.saveAs", &to_xlsb));
    assert_eq!(asked, save_losses(&lossy, "file.saveAs", &to_xlsb));
}

#[test]
fn the_imported_xlsb_file_is_never_written_over() {
    let dir = temp_dir("source");
    let source = dir.join("source.xlsb");
    let bytes = io::save_bytes(&plain().doc().unwrap().wb, "source.xlsb").expect("io::save_bytes writes .xlsb");
    std::fs::write(&source, &bytes).unwrap();
    let mut s = Session::new();
    s.execute("file.open", json!({"path": source})).unwrap();
    s.execute("cell.set", json!({"cell": "A1", "input": "43"})).unwrap();
    assert!(s.execute("file.saveAs", json!({"path": source})).is_err(), "Save As onto the imported file is refused");
    assert_eq!(std::fs::read(&source).unwrap(), bytes, "the imported file is untouched");
    // Another .xlsb name is fine.
    let other = dir.join("other.xlsb");
    s.execute("file.saveAs", json!({"path": other})).expect("Save As to another .xlsb");
    let (wb, _) = io::open_bytes("other.xlsb", &std::fs::read(&other).unwrap()).unwrap();
    assert_eq!(cell(&wb, "A1"), Value::Number(43.0));
    assert_eq!(std::fs::read(&source).unwrap(), bytes, "the imported file is still untouched");
    let _ = std::fs::remove_dir_all(&dir);
}
