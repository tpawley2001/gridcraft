//! A chart sheet saved as the active tab stays the active tab on save, and a visible chart sheet
//! is enough to keep hidden worksheets hidden, as Excel (storytold/gridcraft issue #4672).
//! ECMA-376 Part 1 §18.2.30 `workbookView@activeTab` is a 0-based index into `<sheets>` counting
//! every sheet type; §18.3.1.87 `sheetView@tabSelected` marks the selected tab.

use std::io::{Read, Write};

use gridcraft_engine::Session;
use serde_json::json;

const NS_MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const NS_R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const NS_PKG_R: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const CT: &str = "application/vnd.openxmlformats-officedocument";

fn rels(items: &[(&str, &str, &str)]) -> String {
    let mut s = format!(r#"<?xml version="1.0"?><Relationships xmlns="{NS_PKG_R}">"#);
    for (id, kind, target) in items {
        s.push_str(&format!(r#"<Relationship Id="{id}" Type="{NS_R}/{kind}" Target="{target}"/>"#));
    }
    s + "</Relationships>"
}

fn chart() -> String {
    r#"<?xml version="1.0"?><c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:barDir val="col"/><c:grouping val="clustered"/><c:ser><c:idx val="0"/><c:order val="0"/><c:val><c:numRef><c:f>Data!$A$1:$A$3</c:f><c:numCache><c:ptCount val="3"/><c:pt idx="0"><c:v>1</c:v></c:pt><c:pt idx="1"><c:v>2</c:v></c:pt><c:pt idx="2"><c:v>3</c:v></c:pt></c:numCache></c:numRef></c:val></c:ser><c:axId val="1"/><c:axId val="2"/></c:barChart><c:catAx><c:axId val="1"/><c:crossAx val="2"/></c:catAx><c:valAx><c:axId val="2"/><c:crossAx val="1"/></c:valAx></c:plotArea></c:chart></c:chartSpace>"#
        .to_string()
}

fn drawing() -> String {
    r#"<?xml version="1.0"?><xdr:wsDr xmlns:xdr="http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><xdr:absoluteAnchor><xdr:pos x="0" y="0"/><xdr:ext cx="8670925" cy="6291263"/><xdr:graphicFrame macro=""><xdr:nvGraphicFramePr><xdr:cNvPr id="2" name="Chart 1"/><xdr:cNvGraphicFramePr><a:graphicFrameLocks noGrp="1"/></xdr:cNvGraphicFramePr></xdr:nvGraphicFramePr><xdr:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/></xdr:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" r:id="rId1"/></a:graphicData></a:graphic></xdr:graphicFrame><xdr:clientData/></xdr:absoluteAnchor></xdr:wsDr>"#
        .to_string()
}

/// One tab of the test workbook.
enum Tab {
    /// A worksheet with that name, hidden or not.
    Work(&'static str, bool),
    /// The chart sheet "Chart".
    Chart,
}

/// A package with `tabs` in order and `<workbookView activeTab="active">`; the active tab's own
/// `<sheetView>` carries `tabSelected="1"`, as Excel writes it.
fn package(tabs: &[Tab], active: usize) -> Vec<u8> {
    let mut types = format!(
        r#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/xl/workbook.xml" ContentType="{CT}.spreadsheetml.sheet.main+xml"/>"#
    );
    let mut sheets = String::new();
    let mut wb_rels: Vec<(String, &str, String)> = vec![];
    let mut parts: Vec<(String, String)> = vec![];
    let mut ws_n = 0;
    for (i, tab) in tabs.iter().enumerate() {
        let id = i + 1;
        let sel = if i == active { r#" tabSelected="1""# } else { "" };
        match tab {
            Tab::Work(name, hidden) => {
                ws_n += 1;
                let state = if *hidden { r#" state="hidden""# } else { "" };
                sheets.push_str(&format!(r#"<sheet name="{name}" sheetId="{id}"{state} r:id="rId{id}"/>"#));
                wb_rels.push((format!("rId{id}"), "worksheet", format!("worksheets/sheet{ws_n}.xml")));
                types.push_str(&format!(r#"<Override PartName="/xl/worksheets/sheet{ws_n}.xml" ContentType="{CT}.spreadsheetml.worksheet+xml"/>"#));
                parts.push((
                    format!("xl/worksheets/sheet{ws_n}.xml"),
                    format!(
                        r#"<?xml version="1.0"?><worksheet xmlns="{NS_MAIN}"><sheetViews><sheetView{sel} workbookViewId="0"/></sheetViews><sheetData><row r="1"><c r="A1"><v>1</v></c></row><row r="2"><c r="A2"><v>2</v></c></row><row r="3"><c r="A3"><v>3</v></c></row></sheetData></worksheet>"#
                    ),
                ));
            }
            Tab::Chart => {
                sheets.push_str(&format!(r#"<sheet name="Chart" sheetId="{id}" r:id="rId{id}"/>"#));
                wb_rels.push((format!("rId{id}"), "chartsheet", "chartsheets/sheet1.xml".to_string()));
                types.push_str(&format!(
                    r#"<Override PartName="/xl/chartsheets/sheet1.xml" ContentType="{CT}.spreadsheetml.chartsheet+xml"/><Override PartName="/xl/drawings/drawing1.xml" ContentType="{CT}.drawing+xml"/><Override PartName="/xl/charts/chart1.xml" ContentType="{CT}.drawingml.chart+xml"/>"#
                ));
                parts.push((
                    "xl/chartsheets/sheet1.xml".to_string(),
                    format!(
                        r#"<?xml version="1.0"?><chartsheet xmlns="{NS_MAIN}" xmlns:r="{NS_R}"><sheetPr/><sheetViews><sheetView{sel} zoomScale="90" workbookViewId="0"/></sheetViews><pageMargins left="0.7" right="0.7" top="0.75" bottom="0.75" header="0.3" footer="0.3"/><drawing r:id="rId1"/></chartsheet>"#
                    ),
                ));
                parts.push(("xl/chartsheets/_rels/sheet1.xml.rels".to_string(), rels(&[("rId1", "drawing", "../drawings/drawing1.xml")])));
                parts.push(("xl/drawings/drawing1.xml".to_string(), drawing()));
                parts.push(("xl/drawings/_rels/drawing1.xml.rels".to_string(), rels(&[("rId1", "chart", "../charts/chart1.xml")])));
                parts.push(("xl/charts/chart1.xml".to_string(), chart()));
            }
        }
    }
    types.push_str("</Types>");
    let workbook = format!(
        r#"<?xml version="1.0"?><workbook xmlns="{NS_MAIN}" xmlns:r="{NS_R}"><bookViews><workbookView activeTab="{active}"/></bookViews><sheets>{sheets}</sheets></workbook>"#
    );
    let wb_rels: Vec<(&str, &str, &str)> = wb_rels.iter().map(|(a, b, c)| (a.as_str(), *b, c.as_str())).collect();
    parts.splice(
        0..0,
        [
            ("[Content_Types].xml".to_string(), types),
            ("_rels/.rels".to_string(), rels(&[("rId1", "officeDocument", "xl/workbook.xml")])),
            ("xl/workbook.xml".to_string(), workbook),
            ("xl/_rels/workbook.xml.rels".to_string(), rels(&wb_rels)),
        ],
    );
    let mut out = std::io::Cursor::new(Vec::new());
    let mut zip = zip::ZipWriter::new(&mut out);
    for (name, body) in &parts {
        zip.start_file(name.as_str(), zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(body.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    out.into_inner()
}

fn open(bytes: &[u8]) -> Session {
    let mut s = Session::new();
    s.execute("file.open", json!({"name": "tabs.xlsx", "base64": gridcraft_engine::io::base64_encode(bytes)})).unwrap();
    s
}

fn save(s: &Session) -> Vec<u8> {
    gridcraft_engine::io::save_bytes(&s.doc().unwrap().wb, "tabs.xlsx").unwrap()
}

fn part(bytes: &[u8], name: &str) -> String {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    z.by_name(name).unwrap_or_else(|_| panic!("no part {name}")).read_to_string(&mut xml).unwrap();
    xml
}

/// The saved `activeTab` (0 when the attribute is left out, its default).
fn active_tab(bytes: &[u8]) -> u32 {
    let wb = part(bytes, "xl/workbook.xml");
    let view = &wb[wb.find("<workbookView").expect("workbookView")..];
    let view = &view[..view.find('>').unwrap()];
    match view.find("activeTab=\"") {
        Some(i) => view[i + 11..].split('"').next().unwrap().parse().unwrap(),
        None => 0,
    }
}

/// The `<sheet>` entry named `name` in the saved workbook.xml.
fn sheet_entry(bytes: &[u8], name: &str) -> String {
    let wb = part(bytes, "xl/workbook.xml");
    let at = wb.find(&format!("name=\"{name}\"")).unwrap_or_else(|| panic!("no sheet {name}: {wb}"));
    let start = wb[..at].rfind('<').unwrap();
    let end = at + wb[at..].find("/>").unwrap() + 2;
    wb[start..end].to_string()
}

/// The saved part of the worksheet named `name` (via workbook.xml and its rels).
fn worksheet_part(bytes: &[u8], name: &str) -> String {
    let entry = sheet_entry(bytes, name);
    let rid = entry.split("r:id=\"").nth(1).unwrap().split('"').next().unwrap().to_string();
    let rels = part(bytes, "xl/_rels/workbook.xml.rels");
    let at = rels.find(&format!("Id=\"{rid}\"")).unwrap();
    let rel_start = rels[..at].rfind('<').unwrap();
    let rel = &rels[rel_start..rel_start + rels[rel_start..].find("/>").unwrap()];
    let target = rel.split("Target=\"").nth(1).unwrap().split('"').next().unwrap();
    let target = target.trim_start_matches('/').trim_start_matches("xl/");
    part(bytes, &format!("xl/{target}"))
}

fn chart_sheet_part(bytes: &[u8]) -> String {
    let z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let name = z
        .file_names()
        .filter_map(Result::ok)
        .find(|n| n.starts_with("xl/chartsheets/") && n.ends_with(".xml"))
        .expect("chart sheet kept")
        .to_string();
    part(bytes, &name)
}

fn tab_selected(xml: &str) -> bool {
    xml.contains("tabSelected=\"1\"") || xml.contains("tabSelected=\"true\"")
}

#[test]
fn chart_sheet_saved_active_stays_active() {
    let src = package(&[Tab::Work("Data", false), Tab::Chart], 1);
    let saved = save(&open(&src));
    assert_eq!(active_tab(&saved), 1, "{}", part(&saved, "xl/workbook.xml"));
    assert!(!tab_selected(&worksheet_part(&saved, "Data")), "only the active tab is selected");
    let cs = chart_sheet_part(&saved);
    assert!(tab_selected(&cs), "{cs}");
    assert!(cs.contains("zoomScale=\"90\""), "the rest of the chart sheet is kept: {cs}");
    // A second open and save keeps it.
    let again = save(&open(&saved));
    assert_eq!(active_tab(&again), 1);
    assert!(!tab_selected(&worksheet_part(&again, "Data")));
}

#[test]
fn activating_a_worksheet_moves_the_active_tab_off_the_chart_sheet() {
    let src = package(&[Tab::Work("Data", false), Tab::Chart], 1);
    let mut s = open(&src);
    s.execute("sheet.activate", json!({"sheet": "Data"})).unwrap();
    let saved = save(&s);
    assert_eq!(active_tab(&saved), 0, "{}", part(&saved, "xl/workbook.xml"));
    assert!(tab_selected(&worksheet_part(&saved, "Data")));
    let cs = chart_sheet_part(&saved);
    assert!(!tab_selected(&cs), "a single tab is selected, not a group: {cs}");
    assert!(cs.contains("zoomScale=\"90\""), "{cs}");
}

#[test]
fn worksheet_after_a_chart_sheet_keeps_its_file_index() {
    let src = package(&[Tab::Work("Data", false), Tab::Chart, Tab::Work("Data2", false)], 2);
    let saved = save(&open(&src));
    assert_eq!(active_tab(&saved), 2);
    assert!(tab_selected(&worksheet_part(&saved, "Data2")));
    assert!(!tab_selected(&worksheet_part(&saved, "Data")));
    assert!(!tab_selected(&chart_sheet_part(&saved)));
}

#[test]
fn a_visible_chart_sheet_keeps_hidden_worksheets_hidden() {
    let src = package(&[Tab::Work("Data", true), Tab::Chart], 1);
    let saved = save(&open(&src));
    let data = sheet_entry(&saved, "Data");
    assert!(data.contains("state=\"hidden\""), "{data}");
    assert_eq!(active_tab(&saved), 1, "{}", part(&saved, "xl/workbook.xml"));
    assert!(tab_selected(&chart_sheet_part(&saved)));
}
