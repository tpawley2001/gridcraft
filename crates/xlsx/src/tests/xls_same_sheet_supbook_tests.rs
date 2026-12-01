//! A BIFF8 SupBook whose virtPath is a single NUL character is a "same-sheet" supporting link, not a
//! link to another workbook: reading it must not drop the file's real external links. Every
//! workbook is assembled here byte by byte; no Excel-produced file is used.
//!
//! Stub written with the task spec: replace each `unimplemented!` with the test described there
//! (keep the test names).

#[test]
fn nul_supbook_does_not_drop_other_external_links() {
    unimplemented!("see the task spec: no 'dropped' warning, A1 = `[1]Data!B2`, name Src = `[1]Data!$A$1:$A$3`, one external link");
}

#[test]
fn nul_supbook_survives_xlsx_save() {
    unimplemented!("see the task spec: after write_xlsx + read_xlsx the formula, the name and the external link are unchanged");
}
