//! A defined name's bang reference (`!$B$2`, [MS-XLSX] 2.2.2.5): the sheet of the cell that uses
//! the name. Only a name's formula may hold one; a cell formula refuses the `!`.

use crate::ast::{Expr, RefKind, SheetSel};
use crate::{parse, parse_name, parse_typed, print};

fn rt(src: &str) -> String {
    print(&parse_name(src).unwrap())
}

#[test]
fn bang_references_in_a_name_print_back_as_written() {
    for src in ["!$B$2", "!$G$28:$G$60", "!#REF!", "SUM(!$B$2:$B$3)", "SUM(C1:OFFSET(!C1,0,MONTH(!$A$2)-1))", "!$A:$A", "!$1:$3"] {
        assert_eq!(rt(src), src);
    }
}

#[test]
fn a_bang_range_keeps_both_ends_on_the_using_sheet() {
    let Ok(Expr::Ref(r)) = parse_name("!$B$2:$B$3") else { panic!("not one reference") };
    assert_eq!(r.sheet, SheetSel::Bang);
    assert!(matches!(r.kind, RefKind::Range(..)));
}

#[test]
fn a_cell_formula_refuses_a_bang_reference() {
    for src in ["!$B$2", "=!A1", "SUM(!B2:B3)", "!#REF!"] {
        assert!(parse(src).is_err(), "{src}");
        assert!(parse_typed(src).is_err(), "{src}");
    }
}

#[test]
fn a_bang_needs_a_reference() {
    for src in ["!", "!Rate", "!1", "!(A1)", "1+!"] {
        assert!(parse_name(src).is_err(), "{src}");
    }
}

#[test]
fn an_empty_quoted_sheet_is_not_a_bang() {
    assert_ne!(parse_name("''!A1").ok(), parse_name("!A1").ok());
}
