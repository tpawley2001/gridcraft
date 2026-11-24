//! A defined name that starts with an R1C1-style reference holding a digit (`C1244`, `R1C1`, `R2`) and has
//! a non-ASCII character anywhere (`C1244\u{3141}1430`, `C1244\u{e4}`) makes Excel repair the saved
//! `.xlsx` (it drops the name), though Excel loads such NAME records from a legacy `.xls` without complaint.
//! Measured with Excel on files differing by one name: an A1-style prefix (`A1\u{3141}`), a bare `C`
//! (`C\u{3141}1430`), a non-reference prefix (`XFE1\u{3141}`, `xC1244...`) and ASCII-only names (`C000_V`)
//! open fine. Import renames the bad ones with one `_` in front.

use super::xls_tests::{bof, cat, compound, eof, rec, u16s};
use crate::{read_xls, write_xlsx};

/// PtgErr #REF!.
const REF_ERR: [u8; 2] = [0x1C, 0x17];

/// NAME (Lbl) record, workbook scope, no flags, name stored as 16-bit characters.
fn lbl16(name: &str) -> Vec<u8> {
    let units: Vec<u16> = name.encode_utf16().collect();
    let chars: Vec<u8> = units.iter().flat_map(|u| u.to_le_bytes()).collect();
    rec(0x0018, &cat(&[&u16s(&[0]), &[0, units.len() as u8], &u16s(&[REF_ERR.len() as u16, 0, 0]), &[0; 4], &[1], &chars, &REF_ERR]))
}

/// One empty worksheet "Sheet1" and the given NAME records.
fn file(names: &[&str]) -> Vec<u8> {
    let globals = |pos: u32| {
        let mut g = cat(&[&bof(0x0005), &rec(0x0085, &cat(&[&pos.to_le_bytes(), &[0, 0, 6, 0], b"Sheet1"]))]);
        for n in names {
            g.extend(lbl16(n));
        }
        g.extend(eof());
        g
    };
    let sheet = cat(&[&bof(0x0010), &eof()]);
    let pos = globals(0).len() as u32;
    compound("Workbook", &cat(&[&globals(pos), &sheet]))
}

fn workbook_xml(bytes: &[u8]) -> String {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut s = String::new();
    std::io::Read::read_to_string(&mut z.by_name("xl/workbook.xml").unwrap(), &mut s).unwrap();
    s
}

fn imported_names(names: &[&str]) -> (Vec<String>, String) {
    let (wb, _report) = read_xls(&file(names)).unwrap();
    let got: Vec<String> = wb.names.iter().map(|n| n.name.to_string()).collect();
    let xml = workbook_xml(&write_xlsx(&wb).unwrap());
    (got, xml)
}

#[test]
fn r1c1_prefix_names_with_non_ascii_get_an_underscore() {
    let bad = [
        "C1244\u{3141}1430",
        "C1244\u{3141}",
        "C1244\u{ac00}",
        "C1244\u{e4}",
        "C1244\u{3b1}",
        "C1244\u{4e2d}",
        "C1244\u{ff71}",
        "C1244\u{ff41}",
        "C1244\u{1106}",
        "C1244_\u{3141}1430",
        "R1C1\u{3141}",
        "r12\u{e4}",
        "RC3\u{e4}",
    ];
    let (got, xml) = imported_names(&bad);
    let want: Vec<String> = bad.iter().map(|n| format!("_{n}")).collect();
    assert_eq!(got, want);
    for (old, new) in bad.iter().zip(&want) {
        assert!(xml.contains(&format!("name=\"{new}\"")), "{new} missing in {xml}");
        assert!(!xml.contains(&format!("name=\"{old}\"")), "{old} kept in {xml}");
    }
}

#[test]
fn names_excel_opens_are_unchanged() {
    let good = [
        "A1\u{3141}",
        "LC3\u{cc28}\u{c11c}",
        "P1\u{c815}\u{ce58}",
        "C\u{3141}1430",
        "XFE1\u{3141}",
        "xC1244\u{3141}1430",
        "C000_V",
        "\u{3141}1430",
        "R\u{e4}",
        "RC\u{e4}",
    ];
    let (got, xml) = imported_names(&good);
    assert_eq!(got, good.iter().map(|n| n.to_string()).collect::<Vec<_>>());
    for n in good {
        assert!(xml.contains(&format!("name=\"{n}\"")), "{n} missing in {xml}");
    }
}

#[test]
fn a_renamed_name_moves_out_of_the_way_of_an_existing_one() {
    let (got, _) = imported_names(&["_C1244\u{e4}", "C1244\u{e4}"]);
    assert_eq!(got, vec!["_C1244\u{e4}".to_string(), "__C1244\u{e4}".to_string()]);
}
