//! A literal list in a BIFF8 DV record ([MS-XLS] 2.4.117, fStrLookup) is one string whose choices
//! are separated by NUL characters. A choice that contains a comma must survive: the reader keeps
//! the choices in the quoted-item form (`Validation::list_quoted`, as `x12ac:list` in .xlsx) and
//! the plain comma-joined `f1` as the fallback.
use super::*;

/// A DV payload: flags, four empty strings, the first formula, no second formula, one range C6:D8.
fn payload(flags: u32, first: &[u8]) -> Vec<u8> {
    let mut bytes = flags.to_le_bytes().to_vec();
    for _ in 0..4 {
        bytes.extend_from_slice(&[1, 0, 0, 0]);
    }
    for formula in [first, &[][..]] {
        bytes.extend_from_slice(&(formula.len() as u16).to_le_bytes());
        bytes.extend_from_slice(&[0, 0]);
        bytes.extend_from_slice(formula);
    }
    for n in [1u16, 5, 7, 2, 3] {
        bytes.extend_from_slice(&n.to_le_bytes());
    }
    bytes
}

/// PtgStr with 8-bit characters: 0x17, cch, fHighByte = 0, the characters.
fn str_token(text: &str) -> Vec<u8> {
    let mut out = vec![0x17, text.len() as u8, 0];
    out.extend_from_slice(text.as_bytes());
    out
}

/// A list rule (type 3) with fStrLookup and the given choices.
fn list(items: &[&str]) -> Validation {
    let bytes = payload(3 | 1 << 7, &str_token(&items.join("\0")));
    parse(&mut Cursor::new(&[&bytes[..]]), &Links::default()).unwrap()
}

#[test]
fn a_choice_with_a_comma_keeps_the_quoted_list_and_the_plain_fallback() {
    let v = list(&["1", "2,3", "4"]);
    assert_eq!(v.kind, ValidationKind::List);
    assert_eq!(v.list_quoted.as_deref(), Some(r#"1,"2,3",4"#));
    assert_eq!(v.f1, r#""1,2,3,4""#);
}

#[test]
fn a_list_without_commas_reads_as_before() {
    let v = list(&["Yes", "No"]);
    assert_eq!(v.list_quoted, None);
    assert_eq!(v.f1, r#""Yes,No""#);
}

#[test]
fn quotes_and_edge_spaces_are_kept_exactly_once_the_quoted_form_is_used() {
    assert_eq!(list(&[r#"say "hi", then"#, "x"]).list_quoted.as_deref(), Some(r#""say ""hi"", then",x"#));
    assert_eq!(list(&[" a", "b,c"]).list_quoted.as_deref(), Some(r#"" a","b,c""#));
}

#[test]
fn a_reference_list_has_no_quoted_form() {
    // PtgArea3d-free plain PtgArea $A$1:$A$3 (absolute rows and columns).
    let mut area = vec![0x25];
    for n in [0u16, 2, 0, 0] {
        area.extend_from_slice(&n.to_le_bytes());
    }
    let bytes = payload(3, &area);
    let v = parse(&mut Cursor::new(&[&bytes[..]]), &Links::default()).unwrap();
    assert_eq!(v.list_quoted, None);
    assert_eq!(v.f1, "=$A$1:$A$3");
}
