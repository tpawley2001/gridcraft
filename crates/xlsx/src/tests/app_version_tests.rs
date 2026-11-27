//! Extended properties `AppVersion` (ECMA-376 Part 1 §22.2.2.2): Excel writes `16.0300`, and some
//! readers (Adobe InDesign's Excel import) refuse a workbook without it. Office only accepts a
//! version of one or two digits, a dot and one to four digits.

use std::io::{Read, Write};

use gridcraft_model::Workbook;

use crate::{read_xlsx, write_xlsx};

fn part(bytes: &[u8], name: &str) -> String {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut s = String::new();
    z.by_name(name).unwrap().read_to_string(&mut s).unwrap();
    s
}

fn app_xml(wb: &Workbook) -> String {
    part(&write_xlsx(wb).unwrap(), "docProps/app.xml")
}

#[test]
fn a_new_workbook_saves_app_version_once() {
    let app = app_xml(&Workbook::new());
    assert_eq!(app.matches("<AppVersion>16.0300</AppVersion>").count(), 1, "{app}");
    assert_eq!(app.matches("<AppVersion").count(), 1, "{app}");
    // The application name stays ours, next to the version.
    let name = format!("<Application>{}</Application>", gridcraft_core::brand::APP_NAME);
    assert!(app.contains(&name), "{app}");
}

#[test]
fn a_reopened_excel_file_is_saved_with_one_app_version() {
    // A file from Excel already has an AppVersion; the saved copy carries exactly one.
    let bytes = write_xlsx(&Workbook::new()).unwrap();
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(&bytes[..])).unwrap();
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for i in 0..z.len() {
        let mut f = z.by_index(i).unwrap();
        let name = f.name().unwrap().to_string();
        let mut data = Vec::new();
        f.read_to_end(&mut data).unwrap();
        if name == "docProps/app.xml" {
            data = br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes"><Application>Microsoft Excel</Application><DocSecurity>0</DocSecurity><AppVersion>16.0300</AppVersion></Properties>"#
                .to_vec();
        }
        out.start_file(name.as_str(), zip::write::SimpleFileOptions::default()).unwrap();
        out.write_all(&data).unwrap();
    }
    let excel = out.finish().unwrap().into_inner();
    let wb = read_xlsx(&excel).unwrap().0;
    let app = app_xml(&wb);
    assert_eq!(app.matches("<AppVersion").count(), 1, "{app}");
    assert!(app.contains("<AppVersion>16.0300</AppVersion>"), "{app}");
}
