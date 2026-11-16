//! A sparkline with no data range ([MS-XLSX] `CT_Sparkline` has an optional `xm:f`) is saved
//! without `xm:f`, never as a bare `Sheet!` reference: Excel refuses to open a workbook with one.

use crate::package::Package;
use crate::tests::minimal;
use crate::{read_xlsx, write_xlsx};

const X14: &str = "http://schemas.microsoft.com/office/spreadsheetml/2009/9/main";
const XM: &str = "http://schemas.microsoft.com/office/excel/2006/main";

/// One group: A1:D1 drawn in F1, and F2 with no data range.
fn package(group_extra: &str) -> Vec<u8> {
    let body = format!(
        r#"<sheetData><row r="1"><c r="A1"><v>1</v></c><c r="B1"><v>2</v></c><c r="C1"><v>3</v></c><c r="D1"><v>4</v></c></row></sheetData><extLst><ext uri="{{05C60535-1F16-4fd2-B633-F4F36F0B64E0}}" xmlns:x14="{X14}"><x14:sparklineGroups xmlns:xm="{XM}"><x14:sparklineGroup type="column"{group_extra}><x14:colorSeries rgb="FF00B050"/><x14:sparklines><x14:sparkline><xm:f>Data!A1:D1</xm:f><xm:sqref>F1</xm:sqref></x14:sparkline><x14:sparkline><xm:sqref>F2</xm:sqref></x14:sparkline></x14:sparklines></x14:sparklineGroup></x14:sparklineGroups></ext></extLst>"#
    );
    minimal(&body, &[], "", "")
}

fn saved_sheet_xml(bytes: &[u8]) -> (Vec<u8>, String) {
    let (wb, _) = read_xlsx(bytes).unwrap();
    let saved = write_xlsx(&wb).unwrap();
    let mut pkg = Package::open(&saved).unwrap();
    let xml = String::from_utf8(pkg.read("xl/worksheets/sheet1.xml").unwrap().unwrap()).unwrap();
    (saved, xml)
}

/// The `<x14:sparkline>` elements of a saved sheet, in order.
fn sparkline_elements(xml: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(at) = rest.find("<x14:sparkline>") {
        let tail = &rest[at..];
        let end = tail.find("</x14:sparkline>").expect("sparkline end tag") + "</x14:sparkline>".len();
        out.push(tail[..end].to_string());
        rest = &tail[end..];
    }
    out
}

#[test]
fn sparkline_without_range_saves_without_xm_f() {
    let (_, xml) = saved_sheet_xml(&package(""));
    let sparklines = sparkline_elements(&xml);
    assert_eq!(sparklines.len(), 2, "both sparklines are kept: {xml}");
    assert_eq!(sparklines[0], "<x14:sparkline><xm:f>Data!A1:D1</xm:f><xm:sqref>F1</xm:sqref></x14:sparkline>");
    assert_eq!(sparklines[1], "<x14:sparkline><xm:sqref>F2</xm:sqref></x14:sparkline>");
}

#[test]
fn no_reference_ends_in_a_bare_sheet_name() {
    let (_, xml) = saved_sheet_xml(&package(""));
    assert!(!xml.contains("!</xm:f>"), "an xm:f ends at the sheet name: {xml}");
    assert!(!xml.contains("<xm:f></xm:f>"), "an empty xm:f was written: {xml}");
}

#[test]
fn empty_sparkline_reads_back_at_its_cell() {
    let (wb, _) = read_xlsx(&package("")).unwrap();
    let (saved, _) = saved_sheet_xml(&package(""));
    let (again, _) = read_xlsx(&saved).unwrap();
    assert_eq!(again.sheets[0].sparklines, wb.sheets[0].sparklines, "sparklines differ after save + reopen");
    let cells: Vec<String> = again.sheets[0].sparklines.iter().map(|s| s.cell.a1()).collect();
    assert_eq!(cells, ["F1", "F2"]);
    assert!(again.sheets[0].sparklines[1].source.trim().is_empty());
}

#[test]
fn empty_date_axis_range_writes_no_group_xm_f() {
    // A group marked dateAxis whose date range is missing: the group itself gets no xm:f either.
    let (_, xml) = saved_sheet_xml(&package(r#" dateAxis="1""#));
    let group = &xml[xml.find("<x14:sparklineGroup ").unwrap()..xml.find("<x14:sparklines>").unwrap()];
    assert!(!group.contains("<xm:f>"), "group wrote an xm:f with no date range: {group}");
}
