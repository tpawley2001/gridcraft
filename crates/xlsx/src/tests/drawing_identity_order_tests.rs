//! Drawing objects keep their `xdr:cNvPr` id and name and their document order (the stacking
//! order, ECMA-376 Part 1 §20.5.2: later anchors draw on top) through open + save, as Excel does.
//! Only a missing, zero or duplicate id gets a fresh one. Packages are built in code.

use std::io::Read;

use gridcraft_model::Workbook;

use super::minimal;
use crate::{read_xlsx, write_xlsx};

const NS: &str = r#"xmlns:xdr="http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships""#;
const SHEET_RELS: &str = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing" Target="../drawings/drawing1.xml"/></Relationships>"#;
const DRAWING_RELS: &str = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/chart" Target="../charts/chart1.xml"/></Relationships>"#;
const CHART: &str = r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><c:chart><c:plotArea><c:barChart><c:barDir val="col"/><c:grouping val="clustered"/><c:ser><c:idx val="0"/><c:order val="0"/><c:cat><c:strRef><c:f>Sheet1!$A$2:$A$5</c:f></c:strRef></c:cat><c:val><c:numRef><c:f>Sheet1!$B$2:$B$5</c:f></c:numRef></c:val></c:ser><c:axId val="1"/><c:axId val="2"/></c:barChart><c:catAx><c:axId val="1"/><c:crossAx val="2"/></c:catAx><c:valAx><c:axId val="2"/><c:crossAx val="1"/></c:valAx></c:plotArea></c:chart></c:chartSpace>"#;

/// A two-cell anchor at `row` holding `object`.
fn anchor(row: u32, object: &str) -> String {
    format!(
        r#"<xdr:twoCellAnchor><xdr:from><xdr:col>1</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>{row}</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:from><xdr:to><xdr:col>5</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>{}</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:to>{object}<xdr:clientData/></xdr:twoCellAnchor>"#,
        row + 6
    )
}

/// A rectangle (`prst`) shape.
fn shape(id: u32, name: &str, prst: &str) -> String {
    format!(
        r#"<xdr:sp macro="" textlink=""><xdr:nvSpPr><xdr:cNvPr id="{id}" name="{name}"/><xdr:cNvSpPr/></xdr:nvSpPr><xdr:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="1828800" cy="571500"/></a:xfrm><a:prstGeom prst="{prst}"><a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val="4472C4"/></a:solidFill></xdr:spPr></xdr:sp>"#
    )
}

/// A chart frame pointing at chart1.xml.
fn chart_frame(id: u32, name: &str) -> String {
    format!(
        r#"<xdr:graphicFrame macro=""><xdr:nvGraphicFramePr><xdr:cNvPr id="{id}" name="{name}"/><xdr:cNvGraphicFramePr/></xdr:nvGraphicFramePr><xdr:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/></xdr:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" r:id="rId1"/></a:graphicData></a:graphic></xdr:graphicFrame>"#
    )
}

/// A group shape (§20.5.2.17) holding two child shapes.
fn group(id: u32, name: &str, a: (u32, &str), b: (u32, &str)) -> String {
    let child = |(id, name): (u32, &str), y: i64| {
        format!(
            r#"<xdr:sp macro="" textlink=""><xdr:nvSpPr><xdr:cNvPr id="{id}" name="{name}"/><xdr:cNvSpPr/></xdr:nvSpPr><xdr:spPr><a:xfrm><a:off x="0" y="{y}"/><a:ext cx="914400" cy="285750"/></a:xfrm><a:prstGeom prst="ellipse"><a:avLst/></a:prstGeom></xdr:spPr></xdr:sp>"#
        )
    };
    format!(
        r#"<xdr:grpSp><xdr:nvGrpSpPr><xdr:cNvPr id="{id}" name="{name}"/><xdr:cNvGrpSpPr/></xdr:nvGrpSpPr><xdr:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="914400" cy="571500"/><a:chOff x="0" y="0"/><a:chExt cx="914400" cy="571500"/></a:xfrm></xdr:grpSpPr>{}{}</xdr:grpSp>"#,
        child(a, 0),
        child(b, 285750)
    )
}

/// Opens a sheet whose drawing part holds `objects`, one anchor each, in this order.
fn open(objects: &[String]) -> Workbook {
    let body: String = objects.iter().enumerate().map(|(i, o)| anchor(i as u32 * 8, o)).collect();
    let drawing = format!("<xdr:wsDr {NS}>{body}</xdr:wsDr>");
    let bytes = minimal(
        r#"<sheetData/><drawing r:id="rId1"/>"#,
        &[
            ("xl/worksheets/_rels/sheet1.xml.rels", SHEET_RELS),
            ("xl/drawings/drawing1.xml", &drawing),
            ("xl/drawings/_rels/drawing1.xml.rels", DRAWING_RELS),
            ("xl/charts/chart1.xml", CHART),
        ],
        "",
        "",
    );
    read_xlsx(&bytes).unwrap().0
}

/// The drawing part of the workbook as saved.
fn written_drawing(wb: &Workbook) -> String {
    let bytes = write_xlsx(wb).unwrap();
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut drawing = String::new();
    archive.by_name("xl/drawings/drawing1.xml").unwrap().read_to_string(&mut drawing).unwrap();
    drawing
}

/// `(id, name)` of every `xdr:cNvPr` in document order (group children included, after their group).
fn cnvprs(xml: &str) -> Vec<(String, String)> {
    let attr = |tag: &str, key: &str| {
        let k = format!(" {key}=\"");
        tag.find(&k).map(|at| {
            let rest = &tag[at + k.len()..];
            rest[..rest.find('"').unwrap()].to_string()
        })
    };
    xml.match_indices("<xdr:cNvPr ")
        .map(|(at, _)| {
            let tag = &xml[at..at + xml[at..].find('>').unwrap()];
            (attr(tag, "id").unwrap_or_default(), attr(tag, "name").unwrap_or_default())
        })
        .collect()
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter().map(|(i, n)| (i.to_string(), n.to_string())).collect()
}

/// A chart between two shapes stays between them, and every id and name is kept as read.
#[test]
fn a_chart_between_two_shapes_keeps_its_place_ids_and_names() {
    let wb = open(&[shape(2, "Rectangle 1", "rect"), chart_frame(7, "Chart 2"), shape(4, "5-Point Star 4", "star5")]);
    let got = cnvprs(&written_drawing(&wb));
    assert_eq!(got, pairs(&[("2", "Rectangle 1"), ("7", "Chart 2"), ("4", "5-Point Star 4")]));
}

/// A chart drawn under a shape (written first) stays under it.
#[test]
fn a_chart_under_a_shape_stays_under_it() {
    let wb = open(&[chart_frame(3, "Chart 9"), shape(2, "TextBox 1", "rect")]);
    let got = cnvprs(&written_drawing(&wb));
    assert_eq!(got, pairs(&[("3", "Chart 9"), ("2", "TextBox 1")]));
}

/// A group shape keeps its own id and name and its children's, in its place in the stack.
#[test]
fn a_group_keeps_its_name_ids_and_place() {
    let wb = open(&[
        shape(5, "Snip Single Corner Rectangle 2", "snip1Rect"),
        group(2, "Group 1", (3, "Oval 3"), (4, "Oval 4")),
        shape(6, "Cross 3", "plus"),
    ]);
    let got = cnvprs(&written_drawing(&wb));
    assert_eq!(got, pairs(&[("5", "Snip Single Corner Rectangle 2"), ("2", "Group 1"), ("3", "Oval 3"), ("4", "Oval 4"), ("6", "Cross 3")]));
}

/// Non-ASCII and duplicate names are kept as read; only the duplicate id is replaced, by the
/// next free id of the part.
#[test]
fn duplicate_ids_get_a_fresh_id_and_names_are_kept() {
    let wb =
        open(&[shape(2, "正方形/長方形 3", "rect"), shape(4, "TextBox 3", "rect"), shape(4, "TextBox 3", "rect"), shape(0, "Oval 9", "ellipse")]);
    let got = cnvprs(&written_drawing(&wb));
    let names: Vec<&str> = got.iter().map(|(_, n)| n.as_str()).collect();
    assert_eq!(names, ["正方形/長方形 3", "TextBox 3", "TextBox 3", "Oval 9"]);
    assert_eq!(got[0].0, "2");
    assert_eq!(got[1].0, "4", "the first object with id 4 keeps it");
    let ids: Vec<u32> = got.iter().map(|(i, _)| i.parse().unwrap()).collect();
    let mut unique = ids.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), ids.len(), "ids are unique within the part: {ids:?}");
    assert!(ids[2] > 4 && ids[3] > 4 && ids.iter().all(|&i| i != 0), "fresh ids come after the largest read id: {ids:?}");
}

/// Ids, names and order are the same after a second open + save.
#[test]
fn identity_and_order_survive_a_second_save() {
    let wb = open(&[shape(9, "Arrow 8", "rightArrow"), chart_frame(3, "Chart 1"), group(12, "Group 11", (13, "Oval 1"), (14, "Oval 2"))]);
    let once = write_xlsx(&wb).unwrap();
    let got = cnvprs(&written_drawing(&read_xlsx(&once).unwrap().0));
    assert_eq!(got, pairs(&[("9", "Arrow 8"), ("3", "Chart 1"), ("12", "Group 11"), ("13", "Oval 1"), ("14", "Oval 2")]));
}
