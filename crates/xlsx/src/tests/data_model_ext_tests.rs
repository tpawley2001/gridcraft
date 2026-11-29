//! The workbook's Data Model description (`<extLst>` entry `{FCE2AD5D-F65C-4FA6-A056-5C36A1767C68}`,
//! `x15:dataModel`: the model's tables, the connections that load them and their relationships) is
//! kept with the Data Model part itself: written back whenever `xl/model/item.data` is, dropped
//! whenever the model is.

use std::io::Read;

use super::{ROOT_RELS, make_zip};
use crate::{read_xlsx, write_xlsx};

const URI: &str = "{FCE2AD5D-F65C-4FA6-A056-5C36A1767C68}";
const NS_X15: &str = "http://schemas.microsoft.com/office/spreadsheetml/2010/11/main";
const MODEL_DATA: &[u8] = b"\x00\x01model bytes, not really a model\xFE\xFF";
const CONNECTIONS: &str = r#"<?xml version="1.0"?><connections xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><connection id="1" keepAlive="1" name="ThisWorkbookDataModel" description="Data Model" type="5" refreshedVersion="8" minRefreshableVersion="5"><dbPr connection="Data Model Connection" command="Model" commandType="1"/><olapPr sendLocale="1" rowDrillCount="1000"/><extLst><ext uri="{DE250136-89BD-433C-8126-D09CA5730AF9}" xmlns:x15="http://schemas.microsoft.com/office/spreadsheetml/2010/11/main"><x15:connection id="" model="1"/></ext></extLst></connection><connection id="2" name="WorksheetConnection_Sales" type="102" refreshedVersion="8" minRefreshableVersion="5"><extLst><ext uri="{DE250136-89BD-433C-8126-D09CA5730AF9}" xmlns:x15="http://schemas.microsoft.com/office/spreadsheetml/2010/11/main"><x15:connection id="Sales"><x15:rangePr sourceName="_xlcn.WorksheetConnection_Sales"/></x15:connection></ext></extLst></connection><connection id="3" name="WorksheetConnection_Regions" type="102" refreshedVersion="8" minRefreshableVersion="5"><extLst><ext uri="{DE250136-89BD-433C-8126-D09CA5730AF9}" xmlns:x15="http://schemas.microsoft.com/office/spreadsheetml/2010/11/main"><x15:connection id="Regions"><x15:rangePr sourceName="_xlcn.WorksheetConnection_Regions"/></x15:connection></ext></extLst></connection></connections>"#;

/// The model's tables, with an id that isn't the name, and one relationship.
const TABLES: [(&str, &str, &str); 2] =
    [("Sales_30b312f4", "Sales", "WorksheetConnection_Sales"), ("Regions_e863e1d7", "Regions", "WorksheetConnection_Regions")];
const RELATIONSHIP: (&str, &str, &str, &str) = ("Sales", "Region", "Regions", "Region");

/// The entry's children, without the `<ext>` wrapper; `p` is the prefix used.
fn data_model(p: &str) -> String {
    let tables: String = TABLES.iter().map(|(id, name, conn)| format!(r#"<{p}:modelTable id="{id}" name="{name}" connection="{conn}"/>"#)).collect();
    let (ft, fc, tt, tc) = RELATIONSHIP;
    format!(
        r#"<{p}:dataModel minVersionLoad="5"><{p}:modelTables>{tables}</{p}:modelTables><{p}:modelRelationships><{p}:modelRelationship fromTable="{ft}" fromColumn="{fc}" toTable="{tt}" toColumn="{tc}"/></{p}:modelRelationships></{p}:dataModel>"#
    )
}

#[derive(Clone, Copy)]
struct Pkg {
    /// `xl/model/item.data` and its workbook relationship.
    model: bool,
    /// `xl/connections.xml` has a relationship to a worksheet, so it (and the model) can't be kept.
    connections_blocked: bool,
    /// x15 declared on the root `<workbook>` instead of on the `<ext>`.
    prefix_on_root: bool,
}

fn package(o: Pkg) -> Vec<u8> {
    let root_ns = if o.prefix_on_root { format!(r#" xmlns:x15="{NS_X15}""#) } else { String::new() };
    let ext_ns = if o.prefix_on_root { String::new() } else { format!(r#" xmlns:x15="{NS_X15}""#) };
    let workbook = format!(
        r#"<?xml version="1.0"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"{root_ns}><sheets><sheet name="Data" sheetId="1" r:id="rId1"/></sheets><definedNames><definedName name="_xlcn.WorksheetConnection_Regions" hidden="1">Data!$D$1:$D$3</definedName><definedName name="_xlcn.WorksheetConnection_Sales" hidden="1">Data!$A$1:$B$3</definedName></definedNames><extLst><ext uri="{URI}"{ext_ns}>{}</ext></extLst></workbook>"#,
        data_model("x15")
    );
    let rel = |id: &str, ty: &str, target: &str| {
        format!(r#"<Relationship Id="{id}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/{ty}" Target="{target}"/>"#)
    };
    let mut wb_rels = rel("rId1", "worksheet", "worksheets/sheet1.xml") + &rel("rId2", "connections", "connections.xml");
    if o.model {
        wb_rels += &rel("rId3", "powerPivotData", "model/item.data");
    }
    let wb_rels = format!(
        r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{wb_rels}</Relationships>"#
    );
    let conn_rels = format!(
        r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{}</Relationships>"#,
        rel("rId1", "worksheet", "worksheets/sheet1.xml")
    );
    let content_types = r#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="data" ContentType="application/vnd.openxmlformats-officedocument.model+data"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/connections.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.connections+xml"/></Types>"#;
    let sheet = r#"<?xml version="1.0"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>Region</t></is></c><c r="B1"><v>5</v></c></row></sheetData></worksheet>"#;
    let mut parts: Vec<(&str, &[u8])> = vec![
        ("[Content_Types].xml", content_types.as_bytes()),
        ("_rels/.rels", ROOT_RELS.as_bytes()),
        ("xl/workbook.xml", workbook.as_bytes()),
        ("xl/_rels/workbook.xml.rels", wb_rels.as_bytes()),
        ("xl/worksheets/sheet1.xml", sheet.as_bytes()),
        ("xl/connections.xml", CONNECTIONS.as_bytes()),
    ];
    if o.model {
        parts.push(("xl/model/item.data", MODEL_DATA));
    }
    if o.connections_blocked {
        parts.push(("xl/_rels/connections.xml.rels", conn_rels.as_bytes()));
    }
    make_zip(&parts)
}

fn part(zip_bytes: &[u8], name: &str) -> Option<Vec<u8>> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(zip_bytes)).unwrap();
    let mut f = z.by_name(name).ok()?;
    let mut out = Vec::new();
    f.read_to_end(&mut out).unwrap();
    Some(out)
}

/// The written `<ext uri="{FCE2AD5D-...}">` element's text, start tag to end tag (the first one).
fn written_entry(workbook_xml: &str) -> Option<String> {
    let start = workbook_xml
        .find(&format!(r#"<ext uri="{URI}""#))
        .or_else(|| workbook_xml.find(&format!(r#"uri="{URI}""#)).and_then(|i| workbook_xml[..i].rfind('<')))?;
    let end = start + workbook_xml[start..].find("</ext>")? + "</ext>".len();
    Some(workbook_xml[start..end].to_string())
}

/// The entry's content, compared as data: (tables, relationships, minVersionLoad).
type Model = (Vec<(String, String, String)>, Vec<(String, String, String, String)>, Option<String>);

fn model_of(entry: &str) -> Model {
    let el = crate::xml::parse(entry.as_bytes()).unwrap_or_else(|e| panic!("written entry is not well-formed XML on its own: {e:?}\n{entry}"));
    assert_eq!(el.attr("uri"), Some(URI));
    let dm = el.child("dataModel").unwrap_or_else(|| panic!("no dataModel in {entry}"));
    let tables = dm
        .path(&["modelTables"])
        .map(|t| {
            t.kids("modelTable")
                .map(|m| (m.attr("id").unwrap().to_string(), m.attr("name").unwrap().to_string(), m.attr("connection").unwrap().to_string()))
                .collect()
        })
        .unwrap_or_default();
    let rels = dm
        .path(&["modelRelationships"])
        .map(|t| {
            t.kids("modelRelationship")
                .map(|m| {
                    let a = |k: &str| m.attr(k).unwrap().to_string();
                    (a("fromTable"), a("fromColumn"), a("toTable"), a("toColumn"))
                })
                .collect()
        })
        .unwrap_or_default();
    (tables, rels, dm.attr("minVersionLoad").map(str::to_string))
}

fn expected() -> Model {
    let (ft, fc, tt, tc) = RELATIONSHIP;
    (
        TABLES.iter().map(|(a, b, c)| (a.to_string(), b.to_string(), c.to_string())).collect(),
        vec![(ft.to_string(), fc.to_string(), tt.to_string(), tc.to_string())],
        Some("5".to_string()),
    )
}

const KEPT: Pkg = Pkg { model: true, connections_blocked: false, prefix_on_root: false };

#[test]
fn data_model_entry_is_kept_with_the_model() {
    for o in [KEPT, Pkg { prefix_on_root: true, ..KEPT }] {
        let (wb, rep) = read_xlsx(&package(o)).unwrap();
        assert!(!rep.warnings.iter().any(|w| w.contains("FCE2AD5D")), "kept, so not reported as dropped: {:?}", rep.warnings);
        let first = write_xlsx(&wb).unwrap();
        let (again, _) = read_xlsx(&first).unwrap();
        let second = write_xlsx(&again).unwrap();
        for saved in [&first, &second] {
            assert_eq!(part(saved, "xl/model/item.data").as_deref(), Some(MODEL_DATA), "the model itself is kept (existing behaviour)");
            let xml = String::from_utf8(part(saved, "xl/workbook.xml").unwrap()).unwrap();
            let entry = written_entry(&xml).unwrap_or_else(|| panic!("dataModel entry missing from saved workbook.xml:\n{xml}"));
            assert_eq!(xml.matches(URI).count(), 1, "written once:\n{xml}");
            assert!(entry.contains(&format!(r#"="{NS_X15}""#)), "the <ext> declares its own prefix: {entry}");
            assert_eq!(model_of(&entry), expected(), "{entry}");
            // Inside the workbook's extLst, which is the workbook's last child.
            let ext_lst = xml.rfind("<extLst>").unwrap_or_else(|| panic!("{xml}"));
            assert!(xml.find(&entry).unwrap() > ext_lst, "{xml}");
            assert!(xml.trim_end().ends_with("</extLst></workbook>"), "{xml}");
        }
    }
}

#[test]
fn data_model_entry_is_dropped_when_the_model_is_not_kept() {
    for o in [Pkg { model: false, ..KEPT }, Pkg { connections_blocked: true, ..KEPT }] {
        let (wb, rep) = read_xlsx(&package(o)).unwrap();
        let saved = write_xlsx(&wb).unwrap();
        assert!(part(&saved, "xl/model/item.data").is_none(), "no model in the saved file (existing behaviour)");
        let xml = String::from_utf8(part(&saved, "xl/workbook.xml").unwrap()).unwrap();
        assert!(!xml.contains(URI), "a table list for a model that isn't in the file:\n{xml}");
        assert!(rep.warnings.iter().any(|w| w.contains("FCE2AD5D") && w.contains("dropped")), "{:?}", rep.warnings);
    }
}
