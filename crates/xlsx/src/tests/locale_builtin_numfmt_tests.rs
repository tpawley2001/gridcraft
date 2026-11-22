//! Locale-specific built-in number format ids (ECMA-376 Part 1 §18.8.30: 27-36 and 50-81) with no `<numFmt>` element read
//! as the en-US built-in Excel shows them as, not as General. Excel (en-US) shows 44105 under id 58 as `10/1/2020`.

use super::minimal;
use crate::tables::builtin_format;
use crate::{read_xlsx, write_xlsx};
use gridcraft_core::CellRef;

/// (stored id, en-US built-in id Excel shows it as)
const SHOWN_AS: [(u32, u32); 42] = [
    (27, 14),
    (28, 14),
    (29, 14),
    (30, 14),
    (31, 14),
    (32, 21),
    (33, 21),
    (34, 21),
    (35, 21),
    (36, 14),
    (50, 14),
    (51, 14),
    (52, 14),
    (53, 14),
    (54, 14),
    (55, 14),
    (56, 14),
    (57, 14),
    (58, 14),
    (59, 1),
    (60, 2),
    (61, 3),
    (62, 4),
    (63, 5),
    (64, 6),
    (65, 7),
    (66, 8),
    (67, 9),
    (68, 10),
    (69, 12),
    (70, 13),
    (71, 14),
    (72, 14),
    (73, 15),
    (74, 16),
    (75, 17),
    (76, 20),
    (77, 21),
    (78, 22),
    (79, 45),
    (80, 46),
    (81, 47),
];

const STYLES_REL: &str =
    r#"<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>"#;

/// One cell per id in column A (row k+1 uses cell format k+1 with `ids[k]`), plus optional `<numFmts>` markup.
fn workbook_with_ids(ids: &[u32], num_fmts: &str) -> gridcraft_model::Workbook {
    let xfs: String = ids.iter().map(|id| format!(r#"<xf numFmtId="{id}" applyNumberFormat="1"/>"#)).collect();
    let styles = format!(
        r#"<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">{num_fmts}<cellXfs count="{}"><xf numFmtId="0"/>{xfs}</cellXfs></styleSheet>"#,
        ids.len() + 1
    );
    let rows: String = (0..ids.len()).map(|k| format!(r#"<row r="{r}"><c r="A{r}" s="{s}"><v>44105</v></c></row>"#, r = k + 1, s = k + 1)).collect();
    let body = format!("<sheetData>{rows}</sheetData>");
    read_xlsx(&minimal(&body, &[("xl/styles.xml", &styles)], STYLES_REL, "")).unwrap().0
}

fn code_at(wb: &gridcraft_model::Workbook, a1: &str) -> String {
    let s = wb.sheet(0).unwrap();
    let cell = s.cell(CellRef::parse(a1).unwrap()).unwrap();
    wb.styles.get(cell.style).num_fmt.as_str().to_string()
}

#[test]
fn locale_builtin_ids_read_as_the_format_excel_shows() {
    let ids: Vec<u32> = SHOWN_AS.iter().map(|(id, _)| *id).collect();
    let wb = workbook_with_ids(&ids, "");
    for (k, (id, shown)) in SHOWN_AS.iter().enumerate() {
        assert_eq!(code_at(&wb, &format!("A{}", k + 1)), builtin_format(*shown).unwrap(), "id {id}");
    }
}

#[test]
fn a_date_stored_as_id_58_reads_as_the_short_date() {
    let wb = workbook_with_ids(&[58], "");
    assert_eq!(code_at(&wb, "A1"), "m/d/yyyy");
}

#[test]
fn ids_outside_the_locale_ranges_still_read_as_general() {
    let wb = workbook_with_ids(&[23, 24, 25, 26, 82, 100, 163], "");
    for r in 1..=7 {
        assert_eq!(code_at(&wb, &format!("A{r}")), "General", "row {r}");
    }
}

#[test]
fn a_numfmt_element_with_a_locale_id_wins() {
    let fmts = r#"<numFmts count="1"><numFmt numFmtId="58" formatCode="yyyy&quot;年&quot;m&quot;月&quot;d&quot;日&quot;"/></numFmts>"#;
    let wb = workbook_with_ids(&[58, 57], fmts);
    assert_eq!(code_at(&wb, "A1"), "yyyy\"年\"m\"月\"d\"日\"");
    assert_eq!(code_at(&wb, "A2"), "m/d/yyyy");
}

#[test]
fn saving_writes_the_shown_builtin_not_the_locale_id() {
    let wb = workbook_with_ids(&[58, 32], "");
    let bytes = write_xlsx(&wb).unwrap();
    let (back, _) = read_xlsx(&bytes).unwrap();
    assert_eq!(code_at(&back, "A1"), "m/d/yyyy");
    assert_eq!(code_at(&back, "A2"), "h:mm:ss");
    let mut zip = zip_styles(&bytes);
    zip.retain(|c| !c.is_whitespace());
    assert!(!zip.contains(r#"numFmtId="58""#) && !zip.contains(r#"numFmtId="32""#), "{zip}");
    assert!(zip.contains(r#"numFmtId="14""#) && zip.contains(r#"numFmtId="21""#), "{zip}");
}

fn zip_styles(bytes: &[u8]) -> String {
    use std::io::Read;
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut s = String::new();
    zip.by_name("xl/styles.xml").unwrap().read_to_string(&mut s).unwrap();
    s
}
