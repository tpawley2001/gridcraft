//! Row AutoFit makes room for rotated text (from storytold/gridcraft#3492 by Aaryan17290).

use serde_json::json;

fn sheet_mut(s: &mut gridcraft_engine::Session) -> &mut gridcraft_engine::model::Sheet {
    std::sync::Arc::make_mut(&mut s.active_mut().unwrap().wb).sheet_mut(0).unwrap()
}

#[test]
fn rotated_text_autofits_row_height_and_undoes() {
    for angle in ["up", "down", "counterclockwise", "clockwise"] {
        let mut s = gridcraft_engine::Session::new();
        s.new_workbook();
        s.execute(
            "range.setValues",
            json!({
                "range": "A5",
                "values": [["A long heading that needs substantially more room when rotated"]]
            }),
        )
        .unwrap();

        let before = s.doc().unwrap().wb.active().unwrap().row_height(4);
        s.execute("home.orientation", json!({"range": "A5", "angle": angle})).unwrap();

        let after = s.doc().unwrap().wb.active().unwrap().row_height(4);
        assert!(after > before + 20.0, "rotation `{angle}` should grow the row to fit the text: before={before}, after={after}");

        s.execute("edit.undo", json!({})).unwrap();
        assert_eq!(s.doc().unwrap().wb.active().unwrap().row_height(4), before, "undoing rotation `{angle}` should restore the original row height");
    }
}

#[test]
fn rotated_text_autofit_respects_custom_row_height() {
    let mut s = gridcraft_engine::Session::new();
    s.new_workbook();
    s.execute(
        "range.setValues",
        json!({
            "range": "A5",
            "values": [["A long heading that needs room when rotated"]]
        }),
    )
    .unwrap();
    {
        let sh = sheet_mut(&mut s);
        let e = sh.rows.entry(4).or_default();
        e.custom = true;
        e.size = Some(25.0);
    }

    s.execute("home.orientation", json!({"range": "A5", "angle": "up"})).unwrap();
    assert_eq!(s.doc().unwrap().wb.active().unwrap().row_height(4), 25.0, "rotating text must not resize a row with a user-set height");
}
