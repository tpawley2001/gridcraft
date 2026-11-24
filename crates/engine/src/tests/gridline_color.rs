//! `view.gridlineColor`: a sheet's gridline colour (from storytold/gridcraft#3548 by iluebbe).

use super::s;
use serde_json::json;

fn colour(s: &crate::Session) -> Option<u8> {
    s.doc().unwrap().wb.active().unwrap().gridline_color
}

#[test]
fn the_gridline_colour_is_set_undone_and_reset_to_automatic() {
    let mut s = s();
    s.execute("view.gridlineColor", json!({"index": 3})).unwrap();
    assert_eq!(colour(&s), Some(3));
    s.execute("edit.undo", json!({})).unwrap();
    assert_eq!(colour(&s), None);
    // A picked colour snaps to the palette.
    s.execute("view.gridlineColor", json!({"color": "#0000FE"})).unwrap();
    assert_eq!(colour(&s), Some(5));
    s.execute("view.gridlineColor", json!({"index": null})).unwrap();
    assert_eq!(colour(&s), None);
    // Out of the palette: refused, the sheet unchanged.
    s.execute("view.gridlineColor", json!({"index": 9})).unwrap();
    assert!(s.execute("view.gridlineColor", json!({"index": 57})).is_err());
    assert!(s.execute("view.gridlineColor", json!({"color": "red"})).is_err());
    assert_eq!(colour(&s), Some(9));
}
