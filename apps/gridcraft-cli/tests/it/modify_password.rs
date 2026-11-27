//! A workbook reserved with a password to modify (`<fileSharing>`, ECMA-376 Part 1 §18.2.10) opens
//! read-only in the CLI instead of being refused; `--modify-password` unlocks saving in place.
use gridcraft_engine::model::{PasswordHash, Workbook, WriteReservation};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PW: &str = "synthetic-modify-pw";

fn dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("gridcraft-modify-pw-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn reserved_book(dir: &Path) -> PathBuf {
    let mut wb = Workbook::new();
    wb.write_reservation = Some(WriteReservation { password: Some(PasswordHash::new_sha512(PW, b"0123456789abcdef")), ..Default::default() });
    let path = dir.join("Reserved.xlsx");
    std::fs::write(&path, gridcraft_engine::io::save_bytes(&wb, "Reserved.xlsx").unwrap()).unwrap();
    path
}

fn cli(args: &[&std::ffi::OsStr]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gridcraft-cli")).args(args).output().unwrap()
}

fn text(o: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

#[test]
fn info_and_convert_open_a_reserved_workbook_read_only() {
    let d = dir("convert");
    let f = reserved_book(&d);
    let o = cli(&["info".as_ref(), f.as_os_str()]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(String::from_utf8_lossy(&o.stderr).contains("opened read-only"), "{}", text(&o));

    let pdf = d.join("out.pdf");
    let o = cli(&["convert".as_ref(), f.as_os_str(), pdf.as_os_str()]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(std::fs::read(&pdf).unwrap().starts_with(b"%PDF"));

    // Save As to another file keeps the reservation.
    let out = d.join("out.xlsx");
    let o = cli(&["convert".as_ref(), f.as_os_str(), out.as_os_str()]);
    assert!(o.status.success(), "{}", text(&o));
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(std::fs::read(&out).unwrap())).unwrap();
    let mut xml = String::new();
    std::io::Read::read_to_string(&mut zip.by_name("xl/workbook.xml").unwrap(), &mut xml).unwrap();
    assert!(xml.contains("<fileSharing"), "{xml}");
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn saving_in_place_needs_the_modify_password() {
    let d = dir("save");
    let f = reserved_book(&d);
    let save = |extra: &[&str]| {
        let mut a: Vec<&std::ffi::OsStr> = vec!["run".as_ref(), "--in".as_ref(), f.as_os_str()];
        a.extend(extra.iter().map(std::ffi::OsStr::new));
        a.extend([std::ffi::OsStr::new("--cmd"), std::ffi::OsStr::new("file.save={}")]);
        cli(&a)
    };
    let o = save(&[]);
    assert!(!o.status.success(), "a read-only open must not save over the file: {}", text(&o));
    assert!(text(&o).contains("read-only"), "{}", text(&o));

    let o = save(&["--modify-password", "not-it"]);
    assert!(!o.status.success(), "{}", text(&o));
    assert!(text(&o).contains(gridcraft_engine::io::WRONG_PASSWORD), "{}", text(&o));

    let o = save(&["--modify-password", PW]);
    assert!(o.status.success(), "{}", text(&o));
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn an_unreserved_workbook_opens_and_saves_as_before() {
    let d = dir("plain");
    let f = d.join("Plain.xlsx");
    std::fs::write(&f, gridcraft_engine::io::save_bytes(&Workbook::new(), "Plain.xlsx").unwrap()).unwrap();
    let o = cli(&["info".as_ref(), f.as_os_str()]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(!String::from_utf8_lossy(&o.stderr).contains("read-only"), "{}", text(&o));
    let o = cli(&["run".as_ref(), "--in".as_ref(), f.as_os_str(), "--cmd".as_ref(), "file.save={}".as_ref()]);
    assert!(o.status.success(), "{}", text(&o));
    std::fs::remove_dir_all(d).unwrap();
}
