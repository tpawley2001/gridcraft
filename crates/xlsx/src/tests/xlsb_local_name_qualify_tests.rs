//! BrtName's itab determines which sheet a PtgName refers to, regardless of the formula's sheet.
use super::xlsb_names_tests::{book, externals, name_ptg, name_record, package};
use super::xlsb_tests::{ptg_exp, record, rfx, row, worksheet};
use crate::read_xlsb;
use gridcraft_core::CellRef;

fn parsed(tokens: &[u8]) -> Vec<u8> {
    [(tokens.len() as u32).to_le_bytes().to_vec(), tokens.to_vec(), vec![0; 4]].concat()
}

fn formula(tokens: &[u8]) -> Vec<u8> {
    record(9, &[vec![0; 18], parsed(tokens)].concat())
}

#[test]
fn xlsb_local_names_keep_their_sheet_in_cells_groups_and_names() {
    let names = [
        name_record(0, 1, "Loc", &[0x1E, 7, 0]),
        name_record(0, u32::MAX, "Glob", &[0x1E, 3, 0]),
        name_record(0, 0, "Own", &[0x1E, 5, 0]),
        name_record(0, u32::MAX, "Twice", &[name_ptg(1), vec![0x1E, 2, 0, 0x05]].concat()),
        name_record(0, 1, "SameSheet", &name_ptg(1)),
        name_record(0, 1, "OtherSheet", &name_ptg(3)),
    ];
    let mut uses = vec![];
    for (r, tokens) in [
        name_ptg(1),
        name_ptg(2),
        [name_ptg(1), name_ptg(3), vec![0x03]].concat(),
        // PtgNameX through BrtSupSelf uses the same defined-name index.
        vec![0x59, 0, 0, 1, 0, 0, 0],
    ]
    .iter()
    .enumerate()
    {
        uses.extend(row(r as u32));
        uses.extend(formula(tokens));
    }
    for r in 5..=7 {
        uses.extend(row(r));
        uses.extend(formula(&ptg_exp(5)));
        if r == 5 {
            uses.extend(record(427, &[rfx(5, 7, 0, 0), parsed(&name_ptg(1))].concat()));
        }
    }
    uses.extend(row(9));
    uses.extend(formula(&ptg_exp(9)));
    uses.extend(record(426, &[rfx(9, 9, 0, 0), vec![0], parsed(&name_ptg(1))].concat()));
    let defs = [row(0), formula(&name_ptg(1)), row(1), formula(&name_ptg(3))].concat();
    let bytes = package(&book(&["Uses", "My Defs"], &externals(), &names), &[worksheet(&uses, &[]), worksheet(&defs, &[])]);
    let (wb, report) = read_xlsb(&bytes).unwrap();
    let text = |sheet: usize, r| wb.sheets[sheet].cell(CellRef::new(r, 0)).and_then(|c| c.formula.as_ref()).unwrap().text.as_str();
    for (r, expected) in [
        (0, "'My Defs'!Loc"),
        (1, "Glob"),
        (2, "'My Defs'!Loc+Own"),
        (3, "'My Defs'!Loc"),
        (5, "'My Defs'!Loc"),
        (6, "'My Defs'!Loc"),
        (7, "'My Defs'!Loc"),
        (9, "'My Defs'!Loc"),
    ] {
        assert_eq!(text(0, r), expected);
    }
    assert_eq!(text(1, 0), "Loc");
    assert_eq!(text(1, 1), "Uses!Own");
    for (name, expected) in [("Twice", "'My Defs'!Loc*2"), ("SameSheet", "Loc"), ("OtherSheet", "Uses!Own")] {
        assert_eq!(wb.names.iter().find(|n| n.name == name).unwrap().formula, expected);
    }
    assert!(!report.warnings.iter().any(|w| w.contains("kept as their saved results") || w.contains("defined names")), "{:?}", report.warnings);
}
