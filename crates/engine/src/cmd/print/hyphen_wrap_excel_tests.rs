//! Wrapped line counts around hyphens and other punctuation, against Microsoft 365 Excel's own
//! counts: a synthetic Calibri 11 sheet, one wrapped string per row in a `<col width="7">` (49 px)
//! column with no stored `ht`, which Excel re-fits to lines x 15 pt. The counts are the same with a
//! plain and a GB2312 (charset 134) Normal font. A '-' that crosses the line's edge stays on that
//! line ("EEEEEE-" is one line; "of Non-Individuals" is "of Non-" / "Individua" / "ls").
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, LineInfo, Style, Workbook};

/// (text, Excel's line count at 49 px).
const CASES: [(&str, usize); 40] = [
    ("Non-Individuals", 3),
    ("of Non-Individuals", 3),
    ("case of Non-Individuals", 4),
    ("in case of Non-Individuals", 4),
    ("non-India", 2),
    ("of non-India", 2),
    ("case of non-India", 3),
    ("Name of the Individual / Entity Name in case of Non-Individuals", 10),
    ("Correspondence Address Pin Code - (10 digit alphanumeric in case of non-India locations only.)", 17),
    ("Permanent/Registered Address Pin Code - (10 digit alphanumeric in case of non-India locations only.)", 18),
    ("EE-EE", 1),
    ("EEE-EEE", 2),
    ("EEEE-EEEE", 2),
    ("EEEEE-EEEEE", 2),
    ("EE-EEEEEEEE", 3),
    ("EEEEEEEE-EE", 2),
    ("EEEEEE-", 1),
    ("-EEEEEE", 2),
    ("E-E-E-E-E-E-E-E", 3),
    ("iiii-iiii-iiii-iiii-iiii", 3),
    ("AB -CD", 1),
    ("AB- CD", 1),
    ("Code - (10", 2),
    ("(10 digit", 2),
    ("only.)", 1),
    ("(EEEEEEEEE)", 2),
    ("EE/EE", 1),
    ("EEE/EEE", 2),
    ("EEEE/EEEE", 2),
    ("EEEEE/EEEEE", 2),
    ("Permanent/Registered", 4),
    ("Individual / Entity", 3),
    ("a/b/c/d/e/f/g/h/i", 3),
    ("EEEEEEEEE", 2),
    ("EEEE EEEE", 2),
    ("EE.EE.EE.EE", 2),
    ("EE,EE,EE,EE", 2),
    ("EE_EE_EE_EE", 2),
    ("EE+EE+EE+EE", 2),
    ("EE:EE:EE:EE", 2),
];

#[test]
fn hyphenated_and_punctuated_line_counts_match_excel() {
    let mut wb = Workbook::new();
    let mut wrapped = Style::default();
    wrapped.font.name = "Calibri".into();
    wrapped.font.size = 11.0;
    wrapped.align.wrap = true;
    let style = wb.styles.intern(wrapped);
    {
        let sh = wb.sheet_mut(0).unwrap();
        sh.cols.insert(0, LineInfo { size: Some(49.0), ..Default::default() });
        for (row, (text, _)) in CASES.iter().enumerate() {
            sh.set_cell(CellRef::new(row as u32, 0), Cell { style, value: Value::Text((*text).into()), ..Cell::default() });
        }
    }
    let sh = wb.sheet(0).unwrap();
    let st = wb.styles.get(style);
    let misses: Vec<_> = CASES
        .iter()
        .enumerate()
        .filter_map(|(row, &(text, want))| {
            let got = super::text::folded_line_count(&wb, sh, CellRef::new(row as u32, 0), st);
            (got != Some(want)).then_some((text, want, got))
        })
        .collect();
    assert!(misses.is_empty(), "(text, Excel, ours): {misses:?}");
}
