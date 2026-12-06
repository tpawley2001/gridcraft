//! Special items in one structured reference: Excel opens a file only when the distinct items are one item,
//! {#Headers, #Data} or {#Data, #Totals} ([MS-XLSX] 2.2.2 keyword-list). Measured one formula per file
//! (`=ROWS(T[...])`, table T with a totals row) on Microsoft 365 Excel (probes 1205dy, 1205dz); Excel saves
//! reversed or repeated items in canonical order.

use gridcraft_formula::{grammar_violation, parse, print};

/// Excel refused to open a file holding each of these.
#[test]
fn invalid_special_item_sets_are_refused() {
    for body in [
        "[#Headers],[#Totals]",
        "[#Headers],[#Totals],[a]",
        "[#Headers],[#Data],[#Totals]",
        "[#Headers],[#Data],[#Totals],[a]",
        "[#All],[#Data]",
        "[#All],[#Totals]",
        "[#This Row],[#Data]",
    ] {
        let f = format!("ROWS(T[{body}])");
        let refused = match parse(&f) {
            Err(_) => true,
            Ok(e) => grammar_violation(&e).is_some(),
        };
        assert!(refused, "{f} must be refused (Excel cannot open a file holding it)");
    }
}

/// Excel opened each of these and saved the right-hand form.
#[test]
fn valid_sets_are_kept_in_excels_saved_form() {
    for (typed, saved) in [
        ("ROWS(T[[#Headers],[#Data]])", "ROWS(T[[#Headers],[#Data]])"),
        ("ROWS(T[[#Data],[#Totals]])", "ROWS(T[[#Data],[#Totals]])"),
        ("ROWS(T[[#Data],[#Headers]])", "ROWS(T[[#Headers],[#Data]])"),
        ("ROWS(T[[#Totals],[#Data]])", "ROWS(T[[#Data],[#Totals]])"),
        ("ROWS(T[[#Headers],[#Headers]])", "ROWS(T[#Headers])"),
        ("ROWS(T[[#Data],[#Data],[a]])", "ROWS(T[[#Data],[a]])"),
        // Display form: the file form keeps `[#This Row]` (file printer), the formula bar shows `@`.
        ("SUM(T[[#This Row],[a]:[b]])", "SUM(T[@[a]:[b]])"),
        ("ROWS(T[#All])", "ROWS(T[#All])"),
    ] {
        let e = parse(typed).unwrap_or_else(|err| panic!("{typed} must parse: {err:?}"));
        assert_eq!(grammar_violation(&e), None, "{typed}");
        assert_eq!(print(&e), saved, "{typed}");
    }
}
