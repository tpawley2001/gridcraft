//! LINEST/LOGEST with collinear or constant x columns, measured on Microsoft 365 Excel.
//! Data: y, X1 = 1..10, X2 = 2*X1, X3, K = 5 (constant), N = X1 + X3. Row 1 of LINEST is
//! [m_k, ..., m_1, b]; row 2 the standard errors; row 3 [r2, se_y]; row 4 [F, df]; row 5 [ssreg, ssresid].

use crate::Arg;
use crate::util::testutil::*;
use gridcraft_core::{CellError, Value};

const Y: [f64; 10] = [3.1, 4.9, 7.2, 8.8, 11.3, 12.9, 15.2, 16.8, 19.1, 21.2];
const X3: [f64; 10] = [2.5, 1.0, 4.2, 3.3, 5.1, 2.2, 6.6, 4.4, 7.0, 5.5];

fn x1(i: usize) -> f64 {
    (i + 1) as f64
}

/// An x block whose columns are produced by `cols` for each row index.
fn xs(cols: &[fn(usize) -> f64]) -> Arg {
    av(arr((0..10).map(|i| cols.iter().map(|f| nv(f(i))).collect()).collect()))
}

fn y() -> Arg {
    av(col(&Y))
}

fn f_x1(i: usize) -> f64 {
    x1(i)
}
fn f_x2(i: usize) -> f64 {
    2.0 * x1(i)
}
fn f_x3(i: usize) -> f64 {
    X3[i]
}
fn f_k(_: usize) -> f64 {
    5.0
}
fn f_n(i: usize) -> f64 {
    x1(i) + X3[i]
}

fn stats(f: &str, y: Arg, x: Arg, constant: bool) -> Vec<Vec<Value>> {
    rows_of(&ev(f, vec![y, x, b(constant), b(true)]))
}

#[track_caller]
fn row_close(row: &[Value], expected: &[f64]) {
    for (v, e) in row.iter().zip(expected) {
        close(v.clone(), *e);
    }
}

#[test]
fn collinear_column_dropped_is_the_one_excel_drops() {
    // X1, X2 = 2*X1, X3 with a constant: Excel keeps X2 and zeroes X1.
    let s = stats("LINEST", y(), xs(&[f_x1, f_x2, f_x3]), true);
    row_close(&s[0], &[0.09518291673563978, 0.9811239860950176, 0.0, 0.8597715609998308]);
    row_close(&s[1], &[0.037120892642614332, 0.011928497557204532, 0.0, 0.11809190022466726]);
    close(s[3][1].clone(), 7.0);

    // Same without a constant.
    let s = stats("LINEST", y(), xs(&[f_x1, f_x2, f_x3]), false);
    row_close(&s[0], &[0.23224072512647578, 0.9947618043844855, 0.0, 0.0]);
    row_close(&s[1][..3], &[0.0876216904175985, 0.03226387409091605, 0.0]);
    close(s[3][1].clone(), 8.0);

    // Two identical columns: the second is kept.
    let s = stats("LINEST", y(), xs(&[f_x1, f_x1]), true);
    row_close(&s[0], &[2.0066666666666673, 0.0, 1.0133333333333283]);
    row_close(&s[1], &[0.021367397047035368, 0.0, 0.13258121200900883]);

    // X1, X3, N = X1 + X3: Excel keeps X1 and N, zeroes X3.
    let s = stats("LINEST", y(), xs(&[f_x1, f_x3, f_n]), true);
    close(s[0][2].clone(), 1.8670650554543951);
    close(s[1][2].clone(), 0.056861353416466517);
    close(s[3][1].clone(), 7.0);

    // LOGEST goes through the same fit: dropped column's factor is 1.
    let s = stats("LOGEST", y(), xs(&[f_x1, f_x2, f_x3]), true);
    row_close(&s[0], &[1.0145562157670531, 1.1009003676237699, 1.0, 3.3938603689698992]);
    row_close(&s[1], &[0.044975388674956443, 0.014452476105805164, 0.0, 0.14307924012234988]);
}

#[test]
fn constant_x_column_with_intercept_counts_in_df() {
    let s = stats("LINEST", y(), xs(&[f_x3, f_k]), true);
    row_close(&s[0], &[0.0, 2.312184528700552, 2.3850686700316928]);
    close(s[1][0].clone(), 0.0);
    close(s[3][1].clone(), 7.0);

    let s = stats("LINEST", y(), xs(&[f_x3, f_k]), false);
    close(s[3][1].clone(), 8.0);

    let s = stats("LINEST", y(), xs(&[f_x1, f_x2, f_x3, f_k]), true);
    assert_eq!(s[0].len(), 5);
    close(s[0][4].clone(), 0.85977156099983076);
    close(s[3][1].clone(), 6.0);
}

#[test]
fn constant_y_has_r2_one() {
    let s = stats("LINEST", av(col(&[5.0; 10])), xs(&[f_x1]), true);
    close(s[2][0].clone(), 1.0);
    is_err(s[3][0].clone(), CellError::Num);
    close(s[4][1].clone(), 0.0);
}

#[test]
fn independent_columns_are_unchanged() {
    let s = stats("LINEST", y(), xs(&[f_x1, f_x3]), true);
    row_close(&s[0], &[0.09518291673564, 1.9622479721900352, 0.85977156099983076]);
    row_close(&s[1], &[0.037120892642614332, 0.023856995114409064, 0.11809190022466726]);
    row_close(&s[2][..2], &[0.99953268012709973, 0.14899002571537873]);
    row_close(&s[3][..2], &[7486.0167164170143, 7.0]);
    row_close(&s[4][..2], &[332.34961380566136, 0.15538619433868447]);
}
