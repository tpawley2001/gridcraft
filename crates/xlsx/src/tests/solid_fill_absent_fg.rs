//! A solid fill saved with no foreground colour keeps having none: writing `<fgColor indexed="64"/>`
//! (the system foreground) into it makes Excel paint the cells solid black. Synthetic workbook.
use super::minimal;
use crate::package::Package;
use crate::xml::{El, parse};
use crate::{read_xlsx, write_xlsx};

fn part(bytes: &[u8], name: &str) -> El {
    parse(&Package::open(bytes).unwrap().read(name).unwrap().unwrap()).unwrap()
}

fn save(bytes: &[u8]) -> Vec<u8> {
    let (wb, _) = read_xlsx(bytes).unwrap();
    write_xlsx(&wb).unwrap()
}

/// A1..D1 use fills 2..5: solid with only `bgColor indexed=64`, solid with only `bgColor rgb=black`,
/// solid with an explicit red foreground, and a dark-gray pattern with no colours at all.
fn workbook() -> Vec<u8> {
    let styles = r#"<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><fonts count="1"><font><sz val="11"/><name val="Example Sans"/></font></fonts><fills count="6"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill><fill><patternFill patternType="solid"><bgColor indexed="64"/></patternFill></fill><fill><patternFill patternType="solid"><bgColor rgb="FF000000"/></patternFill></fill><fill><patternFill patternType="solid"><fgColor rgb="FFFF0000"/><bgColor indexed="64"/></patternFill></fill><fill><patternFill patternType="darkGray"/></fill></fills><borders count="1"><border/></borders><cellXfs count="5"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/><xf numFmtId="0" fontId="0" fillId="2" borderId="0" applyFill="1"/><xf numFmtId="0" fontId="0" fillId="3" borderId="0" applyFill="1"/><xf numFmtId="0" fontId="0" fillId="4" borderId="0" applyFill="1"/><xf numFmtId="0" fontId="0" fillId="5" borderId="0" applyFill="1"/></cellXfs></styleSheet>"#;
    minimal(
        r#"<sheetData><row r="1"><c r="A1" s="1"><v>1</v></c><c r="B1" s="2"><v>2</v></c><c r="C1" s="3"><v>3</v></c><c r="D1" s="4"><v>4</v></c></row></sheetData>"#,
        &[("xl/styles.xml", styles)],
        r#"<Relationship Id="styles" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>"#,
        "",
    )
}

/// The `<patternFill>` the saved file gives cell `a1`.
fn pattern_of(saved: &[u8], a1: &str) -> El {
    let sheet = part(saved, "xl/worksheets/sheet1.xml");
    let s: usize = sheet
        .path(&["sheetData", "row"])
        .and_then(|row| row.kids("c").find(|c| c.attr("r") == Some(a1)))
        .and_then(|c| c.attr("s"))
        .unwrap_or("0")
        .parse()
        .unwrap();
    let styles = part(saved, "xl/styles.xml");
    let xf = styles.child("cellXfs").unwrap().kids("xf").nth(s).unwrap();
    let fill_id = xf.attr_u32("fillId").unwrap_or(0) as usize;
    let fill = styles.child("fills").unwrap().kids("fill").nth(fill_id).unwrap();
    fill.child("patternFill").unwrap().clone()
}

#[test]
fn a_solid_fill_with_no_foreground_is_saved_with_none() {
    for saved in [save(&workbook()), save(&save(&workbook()))] {
        for a1 in ["A1", "B1"] {
            let p = pattern_of(&saved, a1);
            assert_eq!(p.attr("patternType"), Some("solid"), "{a1}");
            assert!(p.child("fgColor").is_none(), "{a1}: no foreground colour is added (Excel would paint it black)");
            assert!(p.child("bgColor").is_some(), "{a1}: the background colour is kept");
        }
    }
}

#[test]
fn an_explicit_foreground_and_other_patterns_are_written_as_before() {
    let saved = save(&workbook());
    let red = pattern_of(&saved, "C1");
    assert_eq!(red.child("fgColor").and_then(|c| c.attr("rgb")), Some("FFFF0000"), "an explicit foreground stays");
    let gray = pattern_of(&saved, "D1");
    assert_eq!(gray.attr("patternType"), Some("darkGray"));
    assert_eq!(
        gray.child("fgColor").and_then(|c| c.attr("indexed")),
        Some("64"),
        "a pattern's absent foreground is still the automatic one, as before"
    );
}
