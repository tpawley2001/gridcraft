//! Snap to zero through the recalculation paths the engine tests don't reach: SUM over blocks of
//! constants (whose sums are remembered per pass), defined-name bodies and array roots.

use super::T;

fn name(t: &mut T, name: &str, formula: &str) {
    t.wb.names.push(gridcraft_model::DefinedName { name: name.into(), scope: None, formula: formula.into(), comment: String::new(), hidden: false });
}

#[test]
fn sum_over_a_block_snaps_only_its_last_addition() {
    let mut t = T::new();
    for (at, v) in [("A1", "0.1"), ("A2", "0.2"), ("A3", "-0.3"), ("A4", "0")] {
        t.set(at, v);
    }
    // A shorter block first, so the longer ones continue its remembered sum.
    t.set("B1", "=SUM(A1:A2)");
    t.set("B2", "=SUM(A1:A3)");
    t.set("B3", "=SUM(A1:A4)");
    t.set("B4", "=SUM(A1:A3,A4)");
    t.set("B5", "=SUM(A4,A1:A3)");
    assert!(t.num("B1") > 0.3);
    assert_eq!(t.num("B2"), 0.0);
    assert!(t.num("B3") > 0.0);
    assert!(t.num("B4") > 0.0);
    assert_eq!(t.num("B5"), 0.0);
}

#[test]
fn a_name_body_root_snaps_where_the_name_is_used() {
    let mut t = T::new();
    name(&mut t, "Net", "0.1+0.2-0.3");
    name(&mut t, "Scaled", "1*(0.1+0.2-0.3)");
    t.set("A1", "=Net");
    t.set("A2", "=2*Net");
    t.set("A3", "=Scaled");
    t.set("A4", "=IF(TRUE,0.1+0.2-0.3)");
    assert_eq!(t.num("A1"), 0.0);
    assert_eq!(t.num("A2"), 0.0);
    assert!(t.num("A3") > 0.0);
    assert!(t.num("A4") > 0.0);
}

#[test]
fn an_array_root_snaps_element_wise() {
    let mut t = T::new();
    t.set("A1", "={1;0.30000000000000004}-{1;0.3}");
    t.set("B1", "=1*({1;0.30000000000000004}-{1;0.3})");
    assert_eq!(t.num("A2"), 0.0);
    assert!(t.num("B2") > 0.0);
}

#[test]
fn a_name_that_adds_itself_stays_bounded() {
    let mut t = T::new();
    name(&mut t, "Loop", "Loop+1");
    t.set("A1", "=Loop");
    assert!(t.get("A1").is_error());
}
