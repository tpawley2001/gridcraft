//! Opening a web page: named Greek character references decode to their letters, and only ASCII
//! whitespace folds, so narrow no-break, thin and figure spaces stay cell content (ports of
//! storytold/gridcraft#4622 and #4621).

use gridcraft_engine::core::{CellRef, Value};
use gridcraft_engine::io;

/// The values of row 1, one per `<td>` in `cells`.
fn row_of(cells: &[&str]) -> Vec<Value> {
    let tds: String = cells.iter().map(|c| format!("<td>{c}</td>")).collect();
    let page = format!("<html><head><meta charset=\"utf-8\"></head><body><table><tr>{tds}</tr></table></body></html>");
    let (wb, _) = io::open_bytes("page.htm", page.as_bytes()).unwrap();
    let sh = wb.sheet(0).unwrap();
    (0..cells.len() as u32).map(|c| sh.value(CellRef::new(0, c))).collect()
}

#[test]
fn named_greek_references_decode_to_their_letters() {
    let got = row_of(&[
        "X&alpha;Y",
        "&beta;&gamma;",
        "&Delta;&Theta;&Sigma;&Omega;",
        "&pi;&lambda;&sigmaf;&sigma;&upsilon;&omicron;&epsilon;",
        "&Alpha;&Upsilon;&Omicron;&Epsilon;",
        "X&#x3B1;Y",
        "X&alphay;Y",
    ]);
    let want = [
        "X\u{3b1}Y",
        "\u{3b2}\u{3b3}",
        "\u{394}\u{398}\u{3a3}\u{3a9}",
        "\u{3c0}\u{3bb}\u{3c2}\u{3c3}\u{3c5}\u{3bf}\u{3b5}",
        "\u{391}\u{3a5}\u{39f}\u{395}",
        "X\u{3b1}Y",
        "X&alphay;Y",
    ];
    for (i, w) in want.iter().enumerate() {
        assert_eq!(got[i], Value::text(*w), "cell {i}");
    }
}

#[test]
fn only_ascii_whitespace_folds() {
    let got = row_of(&["Alpha&#8239;Beta", "Alpha&#8201;Beta", "Alpha&#8199;Beta", "Alpha\u{202f}\u{2009}Beta", "a \t\n b", "a&#160;b"]);
    let want = ["Alpha\u{202f}Beta", "Alpha\u{2009}Beta", "Alpha\u{2007}Beta", "Alpha\u{202f}\u{2009}Beta", "a b", "a\u{a0}b"];
    for (i, w) in want.iter().enumerate() {
        assert_eq!(got[i], Value::text(*w), "cell {i}");
    }
}
