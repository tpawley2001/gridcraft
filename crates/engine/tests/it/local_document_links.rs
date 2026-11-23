//! Hyperlinks to documents on this computer open, as Excel; programs and network paths stay refused.
//! Table from upstream storytold/gridcraft#3093 by bisegnafrancesco-star.

use gridcraft_engine::links::{LinkKind, classify, classify_in, is_local_document};

#[test]
fn documents_next_to_the_workbook_open() {
    let base = Some("/home/me/Finance/book.xlsx");
    assert_eq!(classify_in("Receipts/a b.pdf", base), LinkKind::LocalFile("/home/me/Finance/Receipts/a b.pdf".into()));
    assert_eq!(classify_in("Receipts%20x/a%20b.pdf", base), LinkKind::LocalFile("/home/me/Finance/Receipts x/a b.pdf".into()));
    assert_eq!(classify_in("C:\\Docs\\a.PDF", None), LinkKind::LocalFile("C:\\Docs\\a.PDF".into()));
    assert_eq!(classify_in("file:///C:/Docs/a.pdf", None), LinkKind::LocalFile("C:/Docs/a.pdf".into()));
    assert!(matches!(classify_in("a.pdf", None), LinkKind::Refused(_)));
    assert!(matches!(classify_in("Receipts/a.pdf", Some("\\\\host\\share\\book.xlsx")), LinkKind::Refused(_)));
    assert!(matches!(classify_in("Receipts/a.pdf", Some("//host/share/book.xlsx")), LinkKind::Refused(_)));
}

#[test]
fn programs_network_paths_and_control_characters_stay_refused() {
    let base = Some("/home/me/Finance/book.xlsx");
    for bad in [
        "calc.exe",
        "C:\\Windows\\calc.exe",
        "x.bat",
        "x.lnk",
        "\\\\host\\share\\a.pdf",
        "//host/a.pdf",
        "file://host/share/a.pdf",
        "run.ps1",
        "a.pdf\u{1}",
        "Receipts/a%0Ab.pdf",
        "/\\host\\share\\a.pdf",
        "file:///\\\\host\\share\\a.pdf",
        "%5C%5Chost%5Cshare%5Ca.pdf",
    ] {
        assert!(matches!(classify_in(bad, base), LinkKind::Refused(_)), "{bad:?} -> {:?}", classify_in(bad, base));
    }
}

#[test]
fn web_and_workbook_links_are_unchanged() {
    let base = Some("/home/me/Finance/book.xlsx");
    assert!(matches!(classify_in("https://a.example/x.pdf", base), LinkKind::External(_)));
    assert!(matches!(classify_in("Sheet2!A1", base), LinkKind::Internal(_)));
    assert!(matches!(classify_in("Total", base), LinkKind::Internal(_)));
    // `classify` (print/PDF export) never opens local files.
    assert!(matches!(classify("C:\\Docs\\a.pdf"), LinkKind::Refused(_)));
}

#[test]
fn local_documents_are_absolute_non_network_document_types() {
    assert!(is_local_document("C:\\x\\a.pdf"));
    assert!(is_local_document("/home/me/a.XLSX"));
    assert!(!is_local_document("C:\\x\\a.exe"));
    assert!(!is_local_document("a.pdf"));
    assert!(!is_local_document("/\\host\\share\\a.pdf"));
    assert!(!is_local_document("\\\\host\\share\\a.pdf"));
}
