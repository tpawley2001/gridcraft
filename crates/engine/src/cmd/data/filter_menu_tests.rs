//! The filter menu's engine side: a column's kind and colours, Date Filters' periods, colour
//! filters and sorts that see conditional formats, and times that are not dates (#3859).

use super::*;

/// The filter menu's view of a column: its kind, header, filter state and colours.
#[test]
fn filter_column_describes_kind_colors_and_state() {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [["Name", "Qty", "When"], ["x", 1, 46082], ["y", 2, 46083]]})).unwrap();
    s.execute("home.numberFormat", json!({"range": "C2:C3", "code": "yyyy-mm-dd"})).unwrap();
    s.execute("home.fillColor", json!({"range": "B3", "color": "#FFFF00"})).unwrap();
    s.execute("data.filter", json!({"range": "A1:C3"})).unwrap();
    let wb = s.doc().unwrap().wb.clone();
    let a = filter_column(&wb, 0, 0).unwrap();
    assert_eq!((a.kind, a.header.as_str(), a.filtered), (FilterKind::Text, "Name", false));
    let b = filter_column(&wb, 0, 1).unwrap();
    assert_eq!(b.kind, FilterKind::Number);
    assert_eq!(b.fills.len(), 2, "no fill and yellow: {:?}", b.fills);
    assert_eq!(filter_column(&wb, 0, 2).unwrap().kind, FilterKind::Date);
    assert!(filter_column(&wb, 0, 3).is_none(), "outside the filter");
    s.execute("data.filterBy", json!({"column": "B", "custom": {"op": ">", "value": "1"}})).unwrap();
    assert!(filter_column(&s.doc().unwrap().wb, 0, 1).unwrap().filtered);
}

/// Date Filters' periods, as of Thursday 12 November 2026 (weeks start on Sunday).
#[test]
fn date_periods_cover_the_right_days() {
    use gridcraft_core::DateSystem::D1900;
    let d = |y, m, day| gridcraft_core::date::serial_from_ymd(D1900, y, m, day).unwrap();
    let today = d(2026, 11, 12) + 0.75; // the time of day doesn't matter
    let p = |name| date_period(name, D1900, today).unwrap();
    assert_eq!(p("today"), (d(2026, 11, 12), d(2026, 11, 13)));
    assert_eq!(p("yesterday"), (d(2026, 11, 11), d(2026, 11, 12)));
    assert_eq!(p("thisWeek"), (d(2026, 11, 8), d(2026, 11, 15)));
    assert_eq!(p("lastWeek"), (d(2026, 11, 1), d(2026, 11, 8)));
    assert_eq!(p("thisMonth"), (d(2026, 11, 1), d(2026, 12, 1)));
    assert_eq!(p("nextMonth"), (d(2026, 12, 1), d(2027, 1, 1)), "December rolls into the next year");
    assert_eq!(p("lastQuarter"), (d(2026, 7, 1), d(2026, 10, 1)));
    assert_eq!(p("nextQuarter"), (d(2027, 1, 1), d(2027, 4, 1)));
    assert_eq!(p("lastYear"), (d(2025, 1, 1), d(2026, 1, 1)));
    assert_eq!(p("yearToDate"), (d(2026, 1, 1), d(2026, 11, 13)));
    assert!(date_period("someday", D1900, today).is_none());
    for name in DATE_PERIODS {
        let (a, b) = p(name);
        assert!(a < b, "{name}");
    }
    // January's last month is December of the year before.
    assert_eq!(date_period("lastMonth", D1900, d(2026, 1, 20)).unwrap(), (d(2025, 12, 1), d(2026, 1, 1)));
}

/// Filter and Sort by Color go by the colour a cell shows, so a conditional format's fill or
/// font colour counts, as the grid paints it; cells the rule doesn't style keep their own.
#[test]
fn color_filter_and_sort_use_the_conditional_format_color() {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [["n"], [1], [5], [2], [7]]})).unwrap();
    s.execute(
        "home.conditionalFormat",
        json!({"range": "A2:A5", "rule": {"type": "cellIs", "operator": "greater", "value": "4", "preset": "greenFill"}}),
    )
    .unwrap();
    s.execute(
        "home.conditionalFormat",
        json!({"range": "A2:A5", "rule": {"type": "cellIs", "operator": "equal", "value": "2", "preset": "redText"}}),
    )
    .unwrap();
    s.execute("data.filter", json!({"range": "A1:A5"})).unwrap();
    let wb = s.doc().unwrap().wb.clone();
    let col = filter_column(&wb, 0, 0).unwrap();
    assert!(col.fills.contains(&gridcraft_model::Color::Rgb(0xC6EFCE)), "the menu offers the rule's fill: {:?}", col.fills);
    assert!(col.fonts.contains(&gridcraft_model::Color::rgb(0x9C, 0x00, 0x06)), "and its font colour: {:?}", col.fonts);
    let hidden = |s: &Session| -> Vec<u32> { (1..=4).filter(|r| s.doc().unwrap().wb.sheet(0).unwrap().is_row_hidden(*r)).collect() };
    s.execute("data.filterBy", json!({"column": "A", "fillColor": "#C6EFCE"})).unwrap();
    assert_eq!(hidden(&s), vec![1, 3], "5 and 7 show the rule's green");
    s.execute("data.filterBy", json!({"column": "A", "fillColor": "none"})).unwrap();
    assert_eq!(hidden(&s), vec![2, 4], "1 and 2 have no fill");
    s.execute("data.filterBy", json!({"column": "A", "fontColor": "#9C0006"})).unwrap();
    assert_eq!(hidden(&s), vec![1, 2, 4], "2 shows the rule's red text");
    s.execute("data.filterBy", json!({"column": "A", "clear": true})).unwrap();
    s.execute("data.sort", json!({"range": "A1:A5", "header": true, "keys": [{"column": "A", "by": "cellColor", "color": "#C6EFCE"}]})).unwrap();
    let vals: Vec<Json> = (2..=5).map(|r| s.execute("cell.get", json!({"cell": format!("A{r}")})).unwrap()["value"].clone()).collect();
    assert_eq!(vals, vec![json!(5.0), json!(7.0), json!(1.0), json!(2.0)], "the green cells go on top");
}

/// A time of day (`hh:mm`) or a duration (`[h]:mm`) is not a calendar date: its column is not a
/// date column, and a whole number does not match every time on "day 0".
#[test]
fn times_and_durations_are_not_filtered_by_day() {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [["At", "Took"], [0.5, 1.25], [0, 1], [0.75, 2]]})).unwrap();
    s.execute("home.numberFormat", json!({"range": "A2:A4", "code": "hh:mm"})).unwrap();
    s.execute("home.numberFormat", json!({"range": "B2:B4", "code": "[h]:mm"})).unwrap();
    s.execute("data.filter", json!({"range": "A1:B4"})).unwrap();
    let wb = s.doc().unwrap().wb.clone();
    assert_eq!(filter_column(&wb, 0, 0).unwrap().kind, FilterKind::Number, "hh:mm");
    assert_eq!(filter_column(&wb, 0, 1).unwrap().kind, FilterKind::Number, "[h]:mm");
    let hidden = |s: &Session| -> Vec<u32> { (1..=3).filter(|r| s.doc().unwrap().wb.sheet(0).unwrap().is_row_hidden(*r)).collect() };
    s.execute("data.filterBy", json!({"column": "A", "custom": {"op": "=", "value": "0"}})).unwrap();
    assert_eq!(hidden(&s), vec![1, 3], "only 00:00 is 0, not 12:00 or 18:00");
    s.execute("data.filterBy", json!({"column": "A", "clear": true})).unwrap();
    s.execute("data.filterBy", json!({"column": "B", "custom": {"op": "=", "value": "1"}})).unwrap();
    assert_eq!(hidden(&s), vec![1, 3], "only 24:00 is 1, not 30:00");
}

/// A period filter is saved as Excel's dynamic date filter, so the file shows the same "This
/// Month" filter, and it reads back as that period.
#[test]
fn a_period_filter_round_trips_as_a_dynamic_filter() {
    use std::io::Read;
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [["When"], ["=TODAY()"], ["=TODAY()-400"]]})).unwrap();
    s.execute("data.filter", json!({"range": "A1:A3"})).unwrap();
    s.execute("data.filterBy", json!({"column": "A", "period": "thisMonth"})).unwrap();
    let bytes = gridcraft_xlsx::write_xlsx(&s.doc().unwrap().wb).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
    let mut xml = String::new();
    zip.by_name("xl/worksheets/sheet1.xml").unwrap().read_to_string(&mut xml).unwrap();
    assert!(xml.contains(r#"<dynamicFilter type="thisMonth""#), "{xml}");
    let (wb, _) = gridcraft_xlsx::read_xlsx(&bytes).unwrap();
    let af = wb.sheet(0).unwrap().autofilter.clone().unwrap();
    assert!(matches!(af.criteria.as_slice(), [(0, FilterCriterion::DynamicDate { kind, .. })] if kind == "thisMonth"), "{:?}", af.criteria);
}

/// Reapply moves a period filter on with the date: a row that falls out of the period hides.
#[test]
fn reapply_evaluates_a_period_filter_as_of_today() {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [["When"], ["=TODAY()"], ["=TODAY()-400"]]})).unwrap();
    s.execute("data.filter", json!({"range": "A1:A3"})).unwrap();
    s.execute("data.filterBy", json!({"column": "A", "period": "today"})).unwrap();
    let hidden = |s: &Session, r: u32| s.doc().unwrap().wb.sheet(0).unwrap().is_row_hidden(r);
    assert!(!hidden(&s, 1) && hidden(&s, 2));
    s.execute("cell.set", json!({"cell": "A2", "input": "=TODAY()-1"})).unwrap();
    s.execute("cell.set", json!({"cell": "A3", "input": "=TODAY()"})).unwrap();
    s.execute("data.reapply", json!({})).unwrap();
    assert!(hidden(&s, 1) && !hidden(&s, 2), "yesterday hides, today shows");
}
