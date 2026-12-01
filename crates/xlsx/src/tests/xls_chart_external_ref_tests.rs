//! BIFF8 .xls chart series whose BRAI references point into another workbook (an external SupBook):
//! they keep their `[n]Sheet!$A$1` reference, as cell formulas do, instead of being dropped with a
//! warning. Every workbook is assembled here byte by byte; no Excel-produced file is used.
//!
//! Stub written with the task spec: replace each `unimplemented!` with the test described there
//! (keep the test names).

#[test]
fn xls_chart_series_into_other_workbook_keeps_reference() {
    unimplemented!("see the task spec: chart values `[1]Data!$B$2:$B$5`, categories `[1]Data!$A$2:$A$5`, no \"can't be imported\" warning");
}

#[test]
fn xls_chart_external_series_survives_xlsx_save() {
    unimplemented!("see the task spec: after write_xlsx + read_xlsx the values are still `[1]Data!$B$2:$B$5` and the external link is kept");
}
