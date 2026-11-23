//! The [MS-XLSB] Ftab continues the BIFF8 function table from 0x17C: XLSB files call these functions by number.

use super::*;

fn links() -> Links {
    Links {
        sheets: vec!["Sheet1".into()],
        names: vec![],
        name_sheets: vec![],
        skipped: vec![],
        books: vec![SupBook { internal: true, ..SupBook::default() }],
        xti: vec![Xti { book: 0, first: 0, last: 0 }],
        lists: vec![],
        pivot_fields: vec![],
        remap: vec![],
    }
}

fn text(rgce: &[u8], rgcb: &[u8]) -> Result<String, Unsupported> {
    decode(rgce, rgcb, CellRef::new(0, 0), Mode::Cell, &links()).map(|e| gridcraft_formula::print(&e))
}

#[test]
fn xlsb_function_numbers() {
    // `function` binary-searches the table: sorted, each number once.
    assert!(super::super::ftab::FTAB.windows(2).all(|w| w[0].0 < w[1].0));
    assert_eq!(function(0x17C), Some(("CUBEVALUE", -1)));
    assert_eq!(function(449), Some(("EDATE", 2)));
    assert_eq!(function(480), Some(("IFERROR", 2)));
    assert_eq!(function(482), Some(("SUMIFS", -1)));
    assert_eq!(function(484), Some(("AVERAGEIFS", -1)));
    assert_eq!(function(0x1D4), None, "unassigned");
    assert_eq!(function(0x1E5), None);
}

#[test]
fn xlsb_numbered_calls_decode() {
    // PtgInt 1, PtgInt 2, PtgFunc(0x41) IFERROR (0x01E0).
    assert_eq!(text(&[0x1E, 1, 0, 0x1E, 2, 0, 0x41, 0xE0, 0x01], &[]).unwrap(), "IFERROR(1,2)");
    // PtgInt 1, PtgInt 2, PtgStr ">0", PtgFuncVar(0x42) 3 args SUMIFS (0x01E2).
    let sumifs = [&[0x1Eu8, 1, 0][..], &[0x1E, 2, 0], &[0x17, 2, 0, b'>', b'0'], &[0x42, 3, 0xE2, 0x01]].concat();
    assert_eq!(text(&sumifs, &[]).unwrap(), "SUMIFS(1,2,\">0\")");
}

#[test]
fn every_xlsb_table_name_is_a_known_function() {
    let unknown: Vec<_> =
        super::super::ftab::FTAB.iter().filter(|(i, n, _)| *i >= 0x17C && gridcraft_functions::lookup(n).is_none()).map(|(_, n, _)| *n).collect();
    assert!(unknown.is_empty(), "not gridcraft functions: {unknown:?}");
}
