//! Functions whose parameter needs one rectangular array refuse a multi-area reference (a union such as
//! `(P2:P3,P7:P8)`): CHOOSEROWS and LINEST/TREND/GROWTH with #REF!, SORTBY/FILTER/ARRAYTOTEXT/CORREL/
//! COVARIANCE.P/MAP/BYROW with #VALUE!. Functions that read every value of a union keep doing so.
//! Measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook (probe 1205zzc).
//! Each row is wrapped as IFERROR(ARRAYTOTEXT(f,1)&"","E"&ERROR.TYPE(f)); "E3" is #VALUE!, "E4" is
//! #REF!. Data: P2:P8 = 10..70, Q2:Q8 = 11..71. Formulas and values only; no workbook bytes.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(f: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    for (i, v) in [10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0].into_iter().enumerate() {
        let row = 1 + i as u32;
        sheet.cells.set(CellRef::new(row, 15), Cell::value(Value::Number(v)));
        sheet.cells.set(CellRef::new(row, 16), Cell::value(Value::Number(v + 1.0)));
    }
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

#[test]
fn array_parameters_refuse_a_union_like_excel() {
    check(&[
        ("CHOOSEROWS((P2:P3,P7:P8),1)", "E4"),
        ("LINEST((P2:P3,P7:P8))", "E4"),
        ("TREND((P2:P3,P7:P8))", "E4"),
        ("GROWTH((P2:P3,P7:P8))", "E4"),
        ("SORTBY((P2:P3,P7:P8),(P2:P3,P7:P8))", "E3"),
        ("FILTER((P2:P3,P7:P8),(P2:P3,P7:P8)>15)", "E3"),
        ("ARRAYTOTEXT((P2:P3,P7:P8))", "E3"),
        ("CORREL((P2:P3,P7:P8),P2:P5)", "E3"),
        ("COVARIANCE.P((P2:P3,P7:P8),P2:P5)", "E3"),
        ("MAP((P2:P3,P7:P8),LAMBDA(x,x+1))", "E3"),
        ("BYROW((P2:Q3,P7:Q8),LAMBDA(r,SUM(r)))", "E3"),
    ]);
}

/// Probe 1205zzc rows 41-43: TAKE/DROP/EXPAND refuse a union as their array with #VALUE! (ours
/// computed a flattened 1x4 row, and DROP gave #CALC!). Single-area controls keep working.
#[test]
fn take_drop_expand_refuse_a_union_like_excel() {
    check(&[
        ("TAKE((P2:P3,P7:P8),1)", "E3"),
        ("DROP((P2:P3,P7:P8),1)", "E3"),
        ("EXPAND((P2:P3,P7:P8),5)", "E3"),
        ("TAKE(P2:P3,1)", "{10}"),
        ("DROP(P2:P3,1)", "{20}"),
        ("EXPAND(P2:P3,3)", "{10;20;#N/A}"),
    ]);
}

/// Probe 1205zzd: Q2:Q5 = 10^2..40^2 mod 37 = 26, 30, 12, 9 (P2:P8 as above). Every paired-array
/// statistic refuses a union in either position.
#[test]
fn paired_array_statistics_refuse_a_union_like_excel() {
    check_with_q(&[
        ("PEARSON((P2:P3,P7:P8),Q2:Q5)", "E3"),
        ("PEARSON(Q2:Q5,(P2:P3,P7:P8))", "E3"),
        ("RSQ((P2:P3,P7:P8),Q2:Q5)", "E3"),
        ("SLOPE((P2:P3,P7:P8),Q2:Q5)", "E3"),
        ("SLOPE(Q2:Q5,(P2:P3,P7:P8))", "E3"),
        ("INTERCEPT((P2:P3,P7:P8),Q2:Q5)", "E3"),
        ("STEYX((P2:P3,P7:P8),Q2:Q5)", "E3"),
        ("FORECAST.LINEAR(5,(P2:P3,P7:P8),Q2:Q5)", "E3"),
        ("FORECAST(5,(P2:P3,P7:P8),Q2:Q5)", "E3"),
        ("COVARIANCE.S((P2:P3,P7:P8),Q2:Q5)", "E3"),
        ("COVAR((P2:P3,P7:P8),Q2:Q5)", "E3"),
        ("T.TEST((P2:P3,P7:P8),Q2:Q5,2,1)", "E3"),
        ("CHISQ.TEST((P2:P3,P7:P8),Q2:Q5)", "E3"),
        ("F.TEST((P2:P3,P7:P8),Q2:Q5)", "E3"),
        ("FORECAST.ETS(5,(P2:P3,P7:P8),Q2:Q5)", "E3"),
        ("XNPV(0.1,(P2:P3,P7:P8),{1,2,3,4})", "E3"),
        ("SERIESSUM(1,1,1,(P2:P3,P7:P8))", "E3"),
        ("LOGEST((P2:P3,P7:P8))", "E4"),
        // Already right; must stay.
        ("SUMXMY2((P2:P3,P7:P8),Q2:Q5)", "E3"),
        ("KURT((P2:P3,P7:P8))", "{-4.8905325443787}"),
        ("DEVSQ((P2:P3,P7:P8))", "{2600}"),
        ("TRIMMEAN((P2:P3,P7:P8),0.5)", "{40}"),
        ("VAR.P((P2:P3,P7:P8))", "{650}"),
        ("PERCENTILE.EXC((P2:P3,P7:P8),0.5)", "{40}"),
        ("AGGREGATE(14,6,(P2:P3,P7:P8),1)", "{70}"),
        ("SUBTOTAL(9,(P2:P3,P7:P8))", "{160}"),
    ]);
}

fn check_with_q(rows: &[(&str, &str)]) {
    let mut bad = Vec::new();
    for (f, want) in rows {
        let mut wb = Workbook::new();
        let sheet = wb.sheet_mut(0).unwrap();
        for (i, v) in [10.0_f64, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0].into_iter().enumerate() {
            let row = 1 + i as u32;
            sheet.cells.set(CellRef::new(row, 15), Cell::value(Value::Number(v)));
            sheet.cells.set(CellRef::new(row, 16), Cell::value(Value::Number((v * v) % 37.0)));
        }
        let at = CellRef::new(29, 0);
        sheet.cells.set(at, Cell::formula(Formula::new(&format!("=IFERROR(ARRAYTOTEXT({f},1)&\"\",\"E\"&ERROR.TYPE({f}))"))));
        Calc::new().recalc_all(&mut wb);
        let got = wb.sheet(0).unwrap().value(at);
        if got != Value::Text((*want).into()) {
            bad.push(format!("{f}: want {want}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}

#[test]
fn functions_that_read_a_union_keep_reading_it_like_excel() {
    check(&[
        ("LARGE((P2:P3,P7:P8),2)", "{60}"),
        ("SMALL((P2:P3,P7:P8),{1,2})", "{10,20}"),
        ("PERCENTILE((P2:P3,P7:P8),0.5)", "{40}"),
        ("QUARTILE((P2:P3,P7:P8),1)", "{17.5}"),
        ("MEDIAN((P2:P3,P7:P8))", "{40}"),
        ("SUMSQ((P2:P3,P7:P8))", "{9000}"),
        ("PRODUCT((P2:P3,P7:P8))", "{840000}"),
        ("MAX((P2:P3,P7:P8),5)", "{70}"),
        ("RANK.EQ(60,(P2:P3,P7:P8))", "{2}"),
        ("PERCENTRANK.INC((P2:P3,P7:P8),20)", "{0.333}"),
        ("FREQUENCY((P2:P3,P7:P8),25)", "{2;2}"),
        ("FREQUENCY(P2:P5,(P2:P3,P7:P8))", "{1;1;2;0;0}"),
        ("INDEX((P2:P3,P7:P8),1,1,2)", "{60}"),
        ("AREAS((P2:P3,P7:P8))", "{2}"),
        ("LET(u,(P2:P3,P7:P8),SUM(u))", "{160}"),
        ("TRANSPOSE((P2:P3,P7:P8))", "E3"),
        ("TEXTJOIN(\"-\",,(P2:P3,P7:P8))", "E3"),
        ("MMULT((P2:P3,P7:P8),1)", "E3"),
        ("MDETERM((P2:P3,P7:P8))", "E3"),
        ("REDUCE(0,(P2:P3,P7:P8),LAMBDA(a,x,a+x))", "E3"),
    ]);
}
