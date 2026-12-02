//! A sparkline's data range is one row or one column ([MS-XLSX] 2.6.9): Excel refuses a file whose
//! sparkline reads a two-dimensional block, so the command refuses one and the writer never saves one.

use gridcraft_engine::Session;
use gridcraft_engine::core::CellRef;
use gridcraft_engine::model::{Color, Sparkline, SparklineKind};
use serde_json::json;
use std::sync::Arc;

fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "C2", "values": [[1, 2, 3], [4, 5, 6], [7, 8, 9]]})).unwrap();
    s
}

fn sparkline_count(s: &Session) -> usize {
    s.doc().unwrap().wb.sheet(0).unwrap().sparklines.len()
}

#[test]
fn a_two_dimensional_data_range_is_refused_for_one_location() {
    let mut s = session();
    let err = s.execute("insert.sparkline", json!({"range": "C2:D4", "location": "K2", "type": "column"})).unwrap_err();
    assert!(err.to_string().contains("Data reference is not valid"), "{err}");
    assert_eq!(sparkline_count(&s), 0);
}

#[test]
fn one_row_one_column_and_one_cell_ranges_are_accepted() {
    for range in ["C2:E2", "C2:C4", "Sheet1!C3:E3", "'Sheet1'!$C$2:$C$4", "C2"] {
        let mut s = session();
        s.execute("insert.sparkline", json!({"range": range, "location": "K2"})).unwrap_or_else(|e| panic!("{range}: {e}"));
        let sh = s.doc().unwrap().wb.sheet(0).unwrap();
        assert_eq!(sh.sparklines.len(), 1, "{range}");
        assert_eq!(sh.sparklines[0].source, range, "source kept as typed");
    }
}

#[test]
fn text_that_is_not_a_range_is_refused() {
    for range in ["not a range", "", "C2:", "Sheet1!"] {
        let mut s = session();
        assert!(s.execute("insert.sparkline", json!({"range": range, "location": "K2"})).is_err(), "{range:?}");
        assert_eq!(sparkline_count(&s), 0, "{range:?}");
    }
}

#[test]
fn the_writer_leaves_out_a_two_dimensional_sparkline_and_keeps_the_others() {
    let mut s = session();
    s.execute("insert.sparkline", json!({"range": "C2:E2", "location": "K2"})).unwrap();
    {
        let sh = Arc::make_mut(&mut s.doc_mut().unwrap().wb).sheet_mut(0).unwrap();
        let mut bad = sh.sparklines[0].clone();
        bad.cell = CellRef::parse("K3").unwrap();
        bad.source = "Sheet1!C2:E4".into();
        sh.sparklines.push(bad);
        sh.sparklines.push(Sparkline {
            cell: CellRef::parse("K4").unwrap(),
            source: "Sheet1!C4:E4".into(),
            kind: SparklineKind::Column,
            color: Color::Theme(4, 0),
            markers: false,
            group: Default::default(),
        });
    }
    let bytes = gridcraft_xlsx::write_xlsx(&s.doc().unwrap().wb).unwrap();
    let (wb, _) = gridcraft_xlsx::read_xlsx(&bytes).unwrap();
    let mut cells: Vec<String> = wb.sheet(0).unwrap().sparklines.iter().map(|x| x.cell.a1()).collect();
    cells.sort();
    assert_eq!(cells, ["K2", "K4"]);
}
