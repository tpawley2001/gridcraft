//! IM* complex functions at large arguments, overflow, empty / mixed-suffix inputs and result text formatting, plus
//! BITRSHIFT with a negative shift, as measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe
//! workbook. Formulas only; expected values are Excel's cached results.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 0);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn check(rows: &[(&str, &str, &str)]) {
    let mut bad = Vec::new();
    for &(formula, kind, expected) in rows {
        let got = eval(formula);
        let ok = match (kind, &got) {
            ("text", Value::Text(s)) => s.as_ref() == expected,
            ("err", Value::Error(e)) => e.to_string() == expected,
            ("num", Value::Number(n)) => *n == expected.parse::<f64>().unwrap(),
            _ => false,
        };
        if !ok {
            bad.push(format!("{formula}: expected {kind} {expected}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}

#[test]
fn im_trig_and_hyperbolic_large_arguments() {
    check(&[
        ("=IMCSC(\"1E+10\")", "err", "#NUM!"),
        ("=IMSECH(\"1E+10\")", "text", "0"),
        ("=IMSEC(\"1E+10\")", "err", "#NUM!"),
        ("=IMCSCH(\"1E+10\")", "text", "0"),
        ("=IMCOT(\"1E+10\")", "text", "0"),
        ("=IMSIN(\"1E+10\")", "err", "#NUM!"),
        ("=IMCOSH(\"1E+10\")", "err", "#NUM!"),
        ("=IMCSC(\"1E+15\")", "err", "#NUM!"),
        ("=IMSECH(\"1E+15\")", "text", "0"),
        ("=IMSEC(\"1E+15\")", "err", "#NUM!"),
        ("=IMCSCH(\"1E+15\")", "text", "0"),
        ("=IMCOT(\"1E+15\")", "text", "0"),
        ("=IMSIN(\"1E+15\")", "err", "#NUM!"),
        ("=IMCOSH(\"1E+15\")", "err", "#NUM!"),
        ("=IMCSC(\"1E+16\")", "err", "#NUM!"),
        ("=IMSECH(\"1E+16\")", "text", "0"),
        ("=IMSEC(\"1E+16\")", "err", "#NUM!"),
        ("=IMCSCH(\"1E+16\")", "text", "0"),
        ("=IMCOT(\"1E+16\")", "text", "0"),
        ("=IMSIN(\"1E+16\")", "err", "#NUM!"),
        ("=IMCOSH(\"1E+16\")", "err", "#NUM!"),
        ("=IMCSC(\"1E+17\")", "err", "#NUM!"),
        ("=IMSECH(\"1E+17\")", "text", "0"),
        ("=IMSEC(\"1E+17\")", "err", "#NUM!"),
        ("=IMCSCH(\"1E+17\")", "text", "0"),
        ("=IMCOT(\"1E+17\")", "text", "0"),
        ("=IMSIN(\"1E+17\")", "err", "#NUM!"),
        ("=IMCOSH(\"1E+17\")", "err", "#NUM!"),
        ("=IMCSC(\"1E+20\")", "err", "#NUM!"),
        ("=IMSECH(\"1E+20\")", "text", "0"),
        ("=IMSEC(\"1E+20\")", "err", "#NUM!"),
        ("=IMCSCH(\"1E+20\")", "text", "0"),
        ("=IMCOT(\"1E+20\")", "text", "0"),
        ("=IMSIN(\"1E+20\")", "err", "#NUM!"),
        ("=IMCOSH(\"1E+20\")", "err", "#NUM!"),
        ("=IMCSC(\"1E+100\")", "err", "#NUM!"),
        ("=IMSECH(\"1E+100\")", "text", "0"),
        ("=IMSEC(\"1E+100\")", "err", "#NUM!"),
        ("=IMCSCH(\"1E+100\")", "text", "0"),
        ("=IMCOT(\"1E+100\")", "text", "0"),
        ("=IMSIN(\"1E+100\")", "err", "#NUM!"),
        ("=IMCOSH(\"1E+100\")", "err", "#NUM!"),
        ("=IMCSC(\"0+700i\")", "text", "-1.97193530875195E-304i"),
        ("=IMSECH(\"0+700i\")", "text", "-1.19174692485392"),
        ("=IMSEC(\"0+700i\")", "text", "1.97193530875195E-304"),
        ("=IMCSCH(\"0+700i\")", "text", "-1.83833490428303i"),
        ("=IMCOT(\"0+700i\")", "text", "-i"),
        ("=IMSIN(\"0+700i\")", "text", "5.07116027367502E+303i"),
        ("=IMCOSH(\"0+700i\")", "text", "-0.839104325880742"),
        ("=IMCSC(\"0+710i\")", "text", "0"),
        ("=IMSECH(\"0+710i\")", "text", "1.00000000181736"),
        ("=IMSEC(\"0+710i\")", "text", "0"),
        ("=IMCSCH(\"0+710i\")", "text", "-16586.8544023646i"),
        ("=IMCOT(\"0+710i\")", "text", "-i"),
        ("=IMSIN(\"0+710i\")", "err", "#NUM!"),
        ("=IMCOSH(\"0+710i\")", "text", "0.999999998182636"),
        ("=IMCSC(\"0+720i\")", "text", "0"),
        ("=IMSECH(\"0+720i\")", "text", "-1.19184009649568"),
        ("=IMSEC(\"0+720i\")", "text", "0"),
        ("=IMCSCH(\"0+720i\")", "text", "1.83799305596476i"),
        ("=IMCOT(\"0+720i\")", "text", "-i"),
        ("=IMSIN(\"0+720i\")", "err", "#NUM!"),
        ("=IMCOSH(\"0+720i\")", "text", "-0.839038729222366"),
        ("=IMCSC(\"0+1E+10i\")", "text", "0"),
        ("=IMSECH(\"0+1E+10i\")", "err", "#NUM!"),
        ("=IMSEC(\"0+1E+10i\")", "text", "0"),
        ("=IMCSCH(\"0+1E+10i\")", "err", "#NUM!"),
        ("=IMCOT(\"0+1E+10i\")", "text", "-i"),
        ("=IMSIN(\"0+1E+10i\")", "err", "#NUM!"),
        ("=IMCOSH(\"0+1E+10i\")", "err", "#NUM!"),
        ("=IMCSC(\"1+1E+10i\")", "text", "0"),
        ("=IMSECH(\"1+1E+10i\")", "err", "#NUM!"),
        ("=IMSEC(\"1+1E+10i\")", "text", "0"),
        ("=IMCSCH(\"1+1E+10i\")", "err", "#NUM!"),
        ("=IMCOT(\"1+1E+10i\")", "text", "-i"),
        ("=IMSIN(\"1+1E+10i\")", "err", "#NUM!"),
        ("=IMCOSH(\"1+1E+10i\")", "err", "#NUM!"),
        ("=IMCSC(\"800\")", "text", "1.11860620997237"),
        ("=IMSECH(\"800\")", "text", "0"),
        ("=IMSEC(\"800\")", "text", "-2.23150770819703"),
        ("=IMCSCH(\"800\")", "text", "0"),
        ("=IMCOT(\"800\")", "text", "-0.501278219144561"),
        ("=IMSIN(\"800\")", "text", "0.893969648197021"),
        ("=IMCOSH(\"800\")", "err", "#NUM!"),
        ("=IMCSC(\"-800\")", "text", "-1.11860620997237"),
        ("=IMSECH(\"-800\")", "text", "0"),
        ("=IMSEC(\"-800\")", "text", "-2.23150770819703"),
        ("=IMCSCH(\"-800\")", "text", "0"),
        ("=IMCOT(\"-800\")", "text", "0.501278219144561"),
        ("=IMSIN(\"-800\")", "text", "-0.893969648197021"),
        ("=IMCOSH(\"-800\")", "err", "#NUM!"),
        ("=IMSECH(\"710\")", "text", "0"),
        ("=IMSEC(\"710\")", "text", "1.00000000181736"),
        ("=IMCSCH(\"710\")", "text", "0"),
        ("=IMCOSH(\"710\")", "err", "#NUM!"),
        ("=IMSECH(\"-710\")", "text", "0"),
        ("=IMSEC(\"-710\")", "text", "1.00000000181736"),
        ("=IMCSCH(\"-710\")", "text", "0"),
        ("=IMCOSH(\"-710\")", "err", "#NUM!"),
    ]);
}

#[test]
fn im_inputs_formatting_and_bitrshift() {
    check(&[
        ("=IMABS(\"1E+308+1E+308i\")", "err", "#NUM!"),
        ("=IMABS(\"\")", "err", "#NUM!"),
        ("=IMCONJUGATE(\"1E+15+1E-15i\")", "text", "1000000000000000-0.000000000000001i"),
        ("=IMCONJUGATE(\"1.23456789012345678+2i\")", "text", "1.23456789012345-2i"),
        ("=IMSUB(\"1+i\",\"1+j\")", "err", "#NUM!"),
        ("=IMSUB(\"1E+20\",\"0\")", "text", "100000000000000000000"),
        ("=IMSUB(\"i\",\"\")", "err", "#NUM!"),
        ("=IMEXP(\"1E+10i\")", "err", "#NUM!"),
        ("=IMCOS(\"1E+10\")", "err", "#NUM!"),
        ("=IMSINH(\"710\")", "err", "#NUM!"),
        ("=IMTAN(\"1E+10\")", "err", "#NUM!"),
        ("=BITRSHIFT(8,-53)", "num", "0"),
        ("=BITRSHIFT(8,-2)", "num", "32"),
        ("=BITRSHIFT(8,53)", "num", "0"),
        ("=BITRSHIFT(1,-47)", "num", "140737488355328"),
        ("=BITRSHIFT(1,-48)", "err", "#NUM!"),
        ("=BITRSHIFT(2^47,-1)", "err", "#NUM!"),
        ("=BITRSHIFT(2^48-1,-1)", "err", "#NUM!"),
        ("=BITRSHIFT(8,54)", "err", "#NUM!"),
        ("=BITRSHIFT(8,-54)", "err", "#NUM!"),
        ("=BITRSHIFT(0,100)", "num", "0"),
        ("=BITLSHIFT(4,-1)", "num", "2"),
    ]);
}
