//! A multi-area reference (a union such as `(P2:P3,P7:P8)`) given where a function takes ONE value is
//! #VALUE!, as in Excel: element-wise functions do not lift over the union's cells. The IS* functions then
//! test that #VALUE! (ISERROR/ISERR TRUE, ERROR.TYPE 3, ISNUMBER/ISTEXT/ISBLANK/ISLOGICAL/ISNA FALSE,
//! ISNONTEXT TRUE), TYPE is 16, LEN/NOT/ABS/IFNA are #VALUE!. CELL("address", union) joins the areas'
//! addresses with commas; FORMULATEXT/ISFORMULA of a union are an array shaped like the FIRST area.
//! Measured in Microsoft 365 Excel (en-US, CalculateFull) on synthetic probe workbooks (probes 1205zze,
//! 1205zzf). Each row is wrapped as IFERROR(ARRAYTOTEXT(f,1)&"","E"&ERROR.TYPE(f)); "E3" is #VALUE!, "E7"
//! #N/A. Data: P2:P8 = 10..70, Q2 = "abc" (no formulas anywhere). Formulas and values only; no workbook bytes.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(f: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    for (i, v) in [10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0].into_iter().enumerate() {
        sheet.cells.set(CellRef::new(1 + i as u32, 15), Cell::value(Value::Number(v)));
    }
    sheet.cells.set(CellRef::new(1, 16), Cell::value(Value::Text("abc".into())));
    let at = CellRef::new(29, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(&format!("=IFERROR(ARRAYTOTEXT({f},1)&\"\",\"E\"&ERROR.TYPE({f}))"))));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn check(rows: &[(&str, &str)]) {
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval(f);
        if got != Value::Text((*want).into()) {
            bad.push(format!("{f}: want {want}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}

/// Rows where Excel's answer differs from ours before the fix.
#[test]
fn a_union_given_one_value_parameter_is_value_error_like_excel() {
    check(&[
        ("CELL(\"address\",(P2:P3,P7:P8))", "{\"$P$2,$P$7:$P$8\"}"),
        ("ISBLANK((P2:P3,P7:P8))", "{FALSE}"),
        ("ISTEXT((P2:P3,P7:P8))", "{FALSE}"),
        ("TYPE((P2:P3,P7:P8))", "{16}"),
        ("FORMULATEXT((P2:P3,P7:P8))", "{#N/A;#N/A}"),
        ("ISFORMULA((P2:P3,P7:P8))", "{FALSE;FALSE}"),
        ("CELL(\"address\",(P7:P8,P2:P3))", "{\"$P$7,$P$2:$P$3\"}"),
        ("ISBLANK((P7:P8,P2:P3))", "{FALSE}"),
        ("ISTEXT((P7:P8,P2:P3))", "{FALSE}"),
        ("TYPE((P7:P8,P2:P3))", "{16}"),
        ("FORMULATEXT((P7:P8,P2:P3))", "{#N/A;#N/A}"),
        ("ISFORMULA((P7:P8,P2:P3))", "{FALSE;FALSE}"),
        ("CELL(\"address\",(P2,P5))", "{\"$P$2,$P$5\"}"),
        ("ISBLANK((P2,P5))", "{FALSE}"),
        ("ISTEXT((P2,P5))", "{FALSE}"),
        ("TYPE((P2,P5))", "{16}"),
        ("FORMULATEXT((P2,P5))", "{#N/A}"),
        ("CELL(\"address\",(P2:Q3,P7))", "{\"$P$2,$P$7\"}"),
        ("ISBLANK((P2:Q3,P7))", "{FALSE}"),
        ("ISTEXT((P2:Q3,P7))", "{FALSE}"),
        ("TYPE((P2:Q3,P7))", "{16}"),
        ("FORMULATEXT((P2:Q3,P7))", "{#N/A,#N/A;#N/A,#N/A}"),
        ("ISFORMULA((P2:Q3,P7))", "{FALSE,FALSE;FALSE,FALSE}"),
        ("CELL(\"address\",(Q2,P2:P3))", "{\"$Q$2,$P$2:$P$3\"}"),
        ("ISBLANK((Q2,P2:P3))", "{FALSE}"),
        ("ISTEXT((Q2,P2:P3))", "{FALSE}"),
        ("TYPE((Q2,P2:P3))", "{16}"),
        ("FORMULATEXT((Q2,P2:P3))", "{#N/A}"),
        ("FORMULATEXT((P2:P3 P3:P4))", "{#N/A}"),
        ("ISERROR((P2:P3,P7:P8))", "{TRUE}"),
        ("ISERR((P2:P3,P7:P8))", "{TRUE}"),
        ("ERROR.TYPE((P2:P3,P7:P8))", "{3}"),
        ("ISLOGICAL((P2:P3,P7:P8))", "{FALSE}"),
        ("ISNONTEXT((P2:P3,P7:P8))", "{TRUE}"),
        ("LEN((P2:P3,P7:P8))", "E3"),
        ("NOT((P2:P3,P7:P8))", "E3"),
        ("ISNA((P2:P3,P7:P8))", "{FALSE}"),
        ("IFNA((P2:P3,P7:P8),\"x\")", "E3"),
        ("ISERROR((P2,P5))", "{TRUE}"),
        ("ISERR((P2,P5))", "{TRUE}"),
        ("ERROR.TYPE((P2,P5))", "{3}"),
        ("ISLOGICAL((P2,P5))", "{FALSE}"),
        ("ISNONTEXT((P2,P5))", "{TRUE}"),
        ("LEN((P2,P5))", "E3"),
        ("NOT((P2,P5))", "E3"),
        ("ISNA((P2,P5))", "{FALSE}"),
        ("IFNA((P2,P5),\"x\")", "E3"),
        // Probe 1205zzg: text functions and a union passed through IF.
        ("VALUE((P2,P5))", "E3"),
        ("SEARCH(\"1\",(P2,P5))", "E3"),
        ("TEXTSPLIT((P2,P5),\",\")", "E3"),
        ("IF(TRUE,(P2:P3,P7:P8))", "E3"),
    ]);
}

/// Rows that already agree with Excel and must keep agreeing (reference-taking functions read the
/// union as a reference: ROW/COLUMN/ROWS/COLUMNS/ISREF/N/T/SHEET, CELL row/col/contents/type, IFERROR,
/// `&""`, unary minus, ISEVEN).
#[test]
fn union_rows_that_already_agree_with_excel() {
    check(&[
        ("CELL(\"row\",(P2:P3,P7:P8))", "{2}"),
        ("CELL(\"col\",(P2:P3,P7:P8))", "{16}"),
        ("CELL(\"contents\",(P2:P3,P7:P8))", "{10}"),
        ("CELL(\"type\",(P2:P3,P7:P8))", "{\"v\"}"),
        ("ROW((P2:P3,P7:P8))", "E4"),
        ("COLUMN((P2:P3,P7:P8))", "E4"),
        ("ROWS((P2:P3,P7:P8))", "E4"),
        ("COLUMNS((P2:P3,P7:P8))", "E4"),
        ("ISREF((P2:P3,P7:P8))", "{TRUE}"),
        ("N((P2:P3,P7:P8))", "{10}"),
        ("T((P2:P3,P7:P8))", "{\"\"}"),
        ("SHEET((P2:P3,P7:P8))", "{1}"),
        ("CELL(\"row\",(P7:P8,P2:P3))", "{7}"),
        ("CELL(\"col\",(P7:P8,P2:P3))", "{16}"),
        ("CELL(\"contents\",(P7:P8,P2:P3))", "{60}"),
        ("CELL(\"type\",(P7:P8,P2:P3))", "{\"v\"}"),
        ("ROW((P7:P8,P2:P3))", "E4"),
        ("COLUMN((P7:P8,P2:P3))", "E4"),
        ("ROWS((P7:P8,P2:P3))", "E4"),
        ("COLUMNS((P7:P8,P2:P3))", "E4"),
        ("ISREF((P7:P8,P2:P3))", "{TRUE}"),
        ("N((P7:P8,P2:P3))", "{60}"),
        ("T((P7:P8,P2:P3))", "{\"\"}"),
        ("SHEET((P7:P8,P2:P3))", "{1}"),
        ("CELL(\"row\",(P2,P5))", "{2}"),
        ("CELL(\"col\",(P2,P5))", "{16}"),
        ("CELL(\"contents\",(P2,P5))", "{10}"),
        ("CELL(\"type\",(P2,P5))", "{\"v\"}"),
        ("ROW((P2,P5))", "E4"),
        ("COLUMN((P2,P5))", "E4"),
        ("ROWS((P2,P5))", "E4"),
        ("COLUMNS((P2,P5))", "E4"),
        ("ISREF((P2,P5))", "{TRUE}"),
        ("N((P2,P5))", "{10}"),
        ("T((P2,P5))", "{\"\"}"),
        ("ISFORMULA((P2,P5))", "{FALSE}"),
        ("SHEET((P2,P5))", "{1}"),
        ("CELL(\"row\",(P2:Q3,P7))", "{2}"),
        ("CELL(\"col\",(P2:Q3,P7))", "{16}"),
        ("CELL(\"contents\",(P2:Q3,P7))", "{10}"),
        ("CELL(\"type\",(P2:Q3,P7))", "{\"v\"}"),
        ("ROW((P2:Q3,P7))", "E4"),
        ("COLUMN((P2:Q3,P7))", "E4"),
        ("ROWS((P2:Q3,P7))", "E4"),
        ("COLUMNS((P2:Q3,P7))", "E4"),
        ("ISREF((P2:Q3,P7))", "{TRUE}"),
        ("N((P2:Q3,P7))", "{10}"),
        ("T((P2:Q3,P7))", "{\"\"}"),
        ("SHEET((P2:Q3,P7))", "{1}"),
        ("CELL(\"row\",(Q2,P2:P3))", "{2}"),
        ("CELL(\"col\",(Q2,P2:P3))", "{17}"),
        ("CELL(\"contents\",(Q2,P2:P3))", "{\"abc\"}"),
        ("CELL(\"type\",(Q2,P2:P3))", "{\"l\"}"),
        ("ROW((Q2,P2:P3))", "E4"),
        ("COLUMN((Q2,P2:P3))", "E4"),
        ("ROWS((Q2,P2:P3))", "E4"),
        ("COLUMNS((Q2,P2:P3))", "E4"),
        ("ISREF((Q2,P2:P3))", "{TRUE}"),
        ("N((Q2,P2:P3))", "{0}"),
        ("T((Q2,P2:P3))", "{\"abc\"}"),
        ("ISFORMULA((Q2,P2:P3))", "{FALSE}"),
        ("SHEET((Q2,P2:P3))", "{1}"),
        ("CELL(\"address\",(P2:P3 P3:P4))", "{\"$P$3\"}"),
        ("CELL(\"row\",(P2:P3 P3:P4))", "{3}"),
        ("CELL(\"col\",(P2:P3 P3:P4))", "{16}"),
        ("CELL(\"contents\",(P2:P3 P3:P4))", "{20}"),
        ("CELL(\"type\",(P2:P3 P3:P4))", "{\"v\"}"),
        ("ROW((P2:P3 P3:P4))", "{3}"),
        ("COLUMN((P2:P3 P3:P4))", "{16}"),
        ("ROWS((P2:P3 P3:P4))", "{1}"),
        ("COLUMNS((P2:P3 P3:P4))", "{1}"),
        ("ISREF((P2:P3 P3:P4))", "{TRUE}"),
        ("ISBLANK((P2:P3 P3:P4))", "{FALSE}"),
        ("ISTEXT((P2:P3 P3:P4))", "{FALSE}"),
        ("N((P2:P3 P3:P4))", "{20}"),
        ("T((P2:P3 P3:P4))", "{\"\"}"),
        ("TYPE((P2:P3 P3:P4))", "{1}"),
        ("ISFORMULA((P2:P3 P3:P4))", "{FALSE}"),
        ("SHEET((P2:P3 P3:P4))", "{1}"),
        ("IFERROR((P2:P3,P7:P8),\"x\")", "{\"x\"}"),
        ("(P2:P3,P7:P8)&\"\"", "E3"),
        ("-(P2:P3,P7:P8)", "E3"),
        ("ISEVEN((P2:P3,P7:P8))", "E3"),
        ("IFERROR((P2,P5),\"x\")", "{\"x\"}"),
        ("(P2,P5)&\"\"", "E3"),
        ("-(P2,P5)", "E3"),
        ("ISEVEN((P2,P5))", "E3"),
    ]);
}
