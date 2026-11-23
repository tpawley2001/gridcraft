//! A `#REF!` behind a sheet prefix (`'Data Sheet'!#REF!`) keeps its sheet, as Excel writes it after the
//! cells a cross-sheet reference pointed at were deleted (port of storytold/gridcraft#3319).

use crate::adjust::{delete_sheet, rename_sheet};
use crate::{parse, print};

fn rt(src: &str) -> String {
    print(&parse(src).unwrap())
}

#[test]
fn sheet_qualified_ref_error_prints_back_with_its_sheet() {
    for (src, want) in [
        ("'Data Sheet'!#REF!", "'Data Sheet'!#REF!"),
        ("Data!#REF!", "Data!#REF!"),
        ("'It''s'!#REF!", "'It''s'!#REF!"),
        ("Jan:Dec!#REF!", "Jan:Dec!#REF!"),
        ("SUM(First!#REF!,1)", "SUM(First!#REF!,1)"),
        ("'Data Sheet'!#REF!+A1", "'Data Sheet'!#REF!+A1"),
        ("#REF!", "#REF!"),
        ("#REF!+1", "#REF!+1"),
        ("[1]Data!#REF!", "[1]Data!#REF!"),
    ] {
        assert_eq!(rt(src), want, "{src}");
        assert_eq!(rt(want), want, "second round trip of {want}");
    }
}

#[test]
fn renaming_the_sheet_renames_its_ref_error() {
    let e = parse("'Data Sheet'!#REF!+Other!#REF!").unwrap();
    assert_eq!(print(&rename_sheet(e, "Data Sheet", "Renamed Tab")), "'Renamed Tab'!#REF!+Other!#REF!");
    let e = parse("Data!#REF!").unwrap();
    assert_eq!(print(&rename_sheet(e, "Data", "It's")), "'It''s'!#REF!");
}

#[test]
fn deleting_the_sheet_leaves_a_bare_ref_error() {
    let order = vec!["First".to_string(), "Data Sheet".to_string()];
    let e = parse("'Data Sheet'!#REF!+First!#REF!").unwrap();
    assert_eq!(print(&delete_sheet(e, "Data Sheet", &order)), "#REF!+First!#REF!");
}
