//! "Generate GetPivotData": the GETPIVOTDATA formula text that points at one value cell of a
//! PivotTable report (what a click on that cell inserts while a formula is being typed).

use gridcraft_core::DateSystem;

use super::{PivotDataCell, Value, datetime_from_serial};

/// A string constant in formula text: quoted, with `"` doubled.
fn quoted(t: &str) -> String {
    format!("\"{}\"", t.replace('"', "\"\""))
}

/// A number constant in formula text, in the shortest form that reads back as the same number
/// (`10`, `2.5`, `1E+20`).
fn number(n: f64) -> String {
    if !n.is_finite() {
        return "0".into();
    }
    let a = n.abs();
    if a == 0.0 || (1e-9..1e15).contains(&a) {
        return format!("{n}");
    }
    let s = format!("{n:E}");
    match s.split_once('E') {
        Some((m, e)) if !e.starts_with('-') => format!("{m}E+{e}"),
        _ => s,
    }
}

/// An item in formula text. A date item is `DATE(y,m,d)` so the formula reads the same in every
/// locale; a date with a time of day stays a serial number.
fn item_text(value: &Value, label: &str, is_date: bool, sys: DateSystem) -> String {
    match value {
        Value::Number(n) => {
            if is_date
                && n.fract() == 0.0
                && let Some(dt) = datetime_from_serial(sys, *n)
            {
                return format!("DATE({},{},{})", dt.year, dt.month, dt.day);
            }
            number(*n)
        }
        Value::Bool(true) => "TRUE".into(),
        Value::Bool(false) => "FALSE".into(),
        Value::Text(t) => quoted(t),
        _ => quoted(label),
    }
}

/// `GETPIVOTDATA("<data field>",<table_ref>,"<field>",<item>,...)` (no leading `=`) for a value
/// cell: its row items, then its column items, outer to inner. `table_ref` is the reference text
/// of the report's top-left cell; `is_date` says whether a field's items are dates.
pub fn getpivotdata_formula(cell: &PivotDataCell, table_ref: &str, is_date: &dyn Fn(&str) -> bool, sys: DateSystem) -> String {
    let mut out = format!("GETPIVOTDATA({},{table_ref}", quoted(&cell.data_field));
    for it in &cell.items {
        out.push(',');
        out.push_str(&quoted(&it.field));
        out.push(',');
        out.push_str(&item_text(&it.value, &it.label, is_date(&it.field), sys));
    }
    out.push(')');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use gridcraft_model::PivotItemRef;

    fn cell(items: Vec<(&str, Value)>) -> PivotDataCell {
        PivotDataCell {
            data_field: "Sum of Sales".into(),
            source_col: "Sales".into(),
            items: items.into_iter().map(|(f, v)| PivotItemRef { field: f.into(), label: v.to_text().unwrap_or_default(), value: v }).collect(),
            row: 0,
            col: 0,
        }
    }

    fn no_dates(_: &str) -> bool {
        false
    }

    #[test]
    fn text_items_are_quoted_with_doubled_quotes() {
        let c = cell(vec![("Region", Value::text("East")), ("Product", Value::text("Say \"Hi\""))]);
        assert_eq!(
            getpivotdata_formula(&c, "$A$3", &no_dates, DateSystem::default()),
            "GETPIVOTDATA(\"Sum of Sales\",$A$3,\"Region\",\"East\",\"Product\",\"Say \"\"Hi\"\"\")"
        );
    }

    #[test]
    fn grand_total_has_no_pairs() {
        assert_eq!(
            getpivotdata_formula(&cell(vec![]), "Sheet2!$A$3", &no_dates, DateSystem::default()),
            "GETPIVOTDATA(\"Sum of Sales\",Sheet2!$A$3)"
        );
    }

    #[test]
    fn numbers_booleans_and_dates() {
        let c = cell(vec![("Units", Value::Number(10.0)), ("Rate", Value::Number(2.5)), ("Ok", Value::Bool(true)), ("Day", Value::Number(45292.0))]);
        let is_date = |f: &str| f == "Day";
        assert_eq!(
            getpivotdata_formula(&c, "$A$3", &is_date, DateSystem::default()),
            "GETPIVOTDATA(\"Sum of Sales\",$A$3,\"Units\",10,\"Rate\",2.5,\"Ok\",TRUE,\"Day\",DATE(2024,1,1))"
        );
    }

    #[test]
    fn number_text_round_trips() {
        assert_eq!(number(0.1 + 0.2), "0.30000000000000004");
        assert_eq!(number(-3.0), "-3");
        assert_eq!(number(1e20), "1E+20");
        assert_eq!(number(1.5e-12), "1.5E-12");
        for n in [0.1 + 0.2, 1e20, 1.5e-12, 123456789.125, -7.0] {
            assert_eq!(number(n).parse::<f64>().ok(), Some(n));
        }
    }
}
