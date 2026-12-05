//! Element-wise functions over a 1x1 array whose element is an error return a 1x1 array (not a plain error). Measured in Microsoft 365 Excel (en-US, CalculateFull) on synthetic probe
//! workbooks (probes 1205zj/1205zk). Each row is wrapped as IFERROR(ARRAYTOTEXT(f,1)&"","E"&ERROR.TYPE(f));
//! "E2" #DIV/0!, "E3" #VALUE!, "E6" #NUM!, "E7" #N/A. N1 =1/0, N2:N4 -100/60/70, N5 =NA(), P1:P4 1..4.
//! Formulas and values only; no workbook bytes.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(f: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    sheet.cells.set(CellRef::new(0, 13), Cell::formula(Formula::new("=1/0")));
    for (r, v) in [(1, -100.0), (2, 60.0), (3, 70.0)] {
        sheet.cells.set(CellRef::new(r, 13), Cell::value(Value::Number(v)));
    }
    sheet.cells.set(CellRef::new(4, 13), Cell::formula(Formula::new("=NA()")));
    for r in 0..4 {
        sheet.cells.set(CellRef::new(r, 15), Cell::value(Value::Number(f64::from(r + 1))));
    }
    let at = CellRef::new(29, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(&format!("=IFERROR(ARRAYTOTEXT({f},1)&\"\",\"E\"&ERROR.TYPE({f}))"))));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn lifted_functions_keep_a_one_by_one_error_array_like_excel() {
    let rows: &[(&str, &str)] = &[
        ("FISHER(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("FISHERINV(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("ABS(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("SQRT(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("LEN(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("UPPER(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("ISNUMBER(SEQUENCE(1)/0)", "{FALSE}"),
        ("NOT(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("EVEN(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("FACT(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("GAMMALN(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("ERF(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("ROMAN(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("DEC2BIN(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("CHAR(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("CODE(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("VALUE(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("YEAR(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("PHI(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("GAUSS(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("SIGN(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("INT(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("LN(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("EXP(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("BIN2DEC(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("IMABS(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("CLEAN(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("TRIM(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("ENCODEURL(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("UNICHAR(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("ISTEXT(SEQUENCE(1)/0)", "{FALSE}"),
        ("ISEVEN(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("FIXED(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("DOLLAR(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("ARABIC(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("DECIMAL(SEQUENCE(1)/0,2)", "{#DIV/0!}"),
        ("SECH(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("ACOT(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("NORM.S.INV(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("GAMMA(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("COT(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("DAY(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("WEEKDAY(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("HOUR(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("DATEVALUE(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("TIMEVALUE(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("LOWER(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("PROPER(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("REPT(SEQUENCE(1)/0,1)", "{#DIV/0!}"),
        ("LEFT(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("RIGHT(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("NUMBERVALUE(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("VALUETOTEXT(SEQUENCE(1)/0)", "{\"#DIV/0!\"}"),
        ("ISOWEEKNUM(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("EOMONTH(SEQUENCE(1)/0,0)", "{#DIV/0!}"),
        ("EDATE(SEQUENCE(1)/0,0)", "{#DIV/0!}"),
        ("BITNOT(SEQUENCE(1)/0)", "E5"),
        ("ODD(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("INTERCEPT(N1,{1})", "E2"),
        ("FISHER(1/0)", "E2"),
        ("FISHER(SEQUENCE(1)/0)", "{#DIV/0!}"),
    ];
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval(f);
        if got != Value::Text((*want).into()) {
            bad.push(format!("{f}: want {want}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
