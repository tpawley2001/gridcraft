//! Spill ranges are outlined as Excel does: a selected cell of a spill (anchor or not) outlines
//! the whole spill, and `A1#` in a formula being edited is coloured with its `#` and outlines the
//! anchor's live spill range.

use gridcraft_engine::core::{CellRef, RangeRef};
use gridcraft_engine::model::Sheet;
use gridcraft_ui_egui::editor::{formula_refs, resolved_formula_range, selected_spill_range};

/// A sheet whose A1 (row 0, col 0) spills into A1:B3.
fn spilled() -> (Sheet, CellRef, RangeRef) {
    let mut sheet = Sheet::new("Sheet1");
    let anchor = CellRef::new(0, 0);
    let spill = RangeRef::new(anchor, CellRef::new(2, 1));
    sheet.spill_ranges.insert(anchor, spill);
    (sheet, anchor, spill)
}

#[test]
fn a_spill_reference_is_coloured_with_its_hash_and_shares_the_anchors_colour() {
    let text = "=A1#+A1";
    let refs = formula_refs(text);
    assert_eq!(refs.len(), 2);
    assert_eq!(&text[refs[0].0..refs[0].1], "A1#");
    assert_eq!(&text[refs[1].0..refs[1].1], "A1");
    assert_eq!(refs[0].4, refs[1].4, "A1# and A1 share a colour");
}

#[test]
fn a_hash_after_a_range_or_inside_text_is_not_a_spill_span() {
    let text = "=SUM(A1:B2)+\"C3#\"";
    let refs = formula_refs(text);
    assert_eq!(refs.len(), 1, "{refs:?}");
    assert_eq!(&text[refs[0].0..refs[0].1], "A1:B2");
}

#[test]
fn a_spill_reference_resolves_to_the_live_spill_range() {
    let (sheet, anchor, spill) = spilled();
    assert_eq!(resolved_formula_range(&sheet, RangeRef::cell(anchor), true), spill);
    assert_eq!(resolved_formula_range(&sheet, RangeRef::cell(anchor), false), RangeRef::cell(anchor));
    // An anchor without a successful spill outlines just itself.
    let other = CellRef::new(5, 5);
    assert_eq!(resolved_formula_range(&sheet, RangeRef::cell(other), true), RangeRef::cell(other));
}

#[test]
fn selecting_any_cell_of_a_spill_outlines_the_whole_spill() {
    let (sheet, anchor, spill) = spilled();
    assert_eq!(selected_spill_range(&sheet, anchor), Some(spill), "the anchor");
    assert_eq!(selected_spill_range(&sheet, CellRef::new(2, 1)), Some(spill), "the last spilled cell");
    assert_eq!(selected_spill_range(&sheet, CellRef::new(1, 0)), Some(spill), "a middle spilled cell");
    assert_eq!(selected_spill_range(&sheet, CellRef::new(3, 0)), None, "the cell below the spill");
    assert_eq!(selected_spill_range(&sheet, CellRef::new(0, 2)), None, "the cell right of the spill");
}
