//! Format Data Point overrides (`c:dPt`, ECMA-376 Part 1 §21.2.2.52), Invert if Negative
//! (`c:invertIfNegative`, §21.2.2.81) and Vary colors by point (`c:varyColors`, §21.2.2.227) are
//! kept when a chart is opened and saved. Port of storytold/gridcraft#1952.

use gridcraft_model::{Chart, Sheet, Workbook};
use std::sync::Arc;

use crate::chart::{read_chart, write_chart};
use crate::xml::parse;

const NS: &str =
    "xmlns:c=\"http://schemas.openxmlformats.org/drawingml/2006/chart\" xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\"";

fn fill(rgb: &str) -> String {
    format!("<c:spPr><a:solidFill><a:srgbClr val=\"{rgb}\"/></a:solidFill></c:spPr>")
}

fn column_chart() -> String {
    format!(
        "<c:chartSpace {NS}><c:chart><c:plotArea>\
         <c:barChart><c:barDir val=\"col\"/><c:grouping val=\"clustered\"/><c:varyColors val=\"1\"/>\
         <c:ser><c:idx val=\"0\"/><c:order val=\"0\"/><c:tx><c:strRef><c:f>Sheet1!$B$1</c:f></c:strRef></c:tx>{series_fill}\
         <c:invertIfNegative val=\"1\"/>\
         <c:dPt><c:idx val=\"1\"/><c:invertIfNegative val=\"1\"/><c:bubble3D val=\"0\"/>{red}</c:dPt>\
         <c:cat><c:strRef><c:f>Sheet1!$A$2:$A$5</c:f></c:strRef></c:cat>\
         <c:val><c:numRef><c:f>Sheet1!$B$2:$B$5</c:f></c:numRef></c:val></c:ser>\
         <c:gapWidth val=\"150\"/><c:axId val=\"10\"/><c:axId val=\"20\"/></c:barChart>\
         <c:catAx><c:axId val=\"10\"/><c:scaling><c:orientation val=\"minMax\"/></c:scaling><c:delete val=\"0\"/>\
         <c:axPos val=\"b\"/><c:numFmt formatCode=\"General\" sourceLinked=\"1\"/><c:tickLblPos val=\"nextTo\"/>\
         <c:crossAx val=\"20\"/><c:crosses val=\"autoZero\"/><c:auto val=\"1\"/><c:lblAlgn val=\"ctr\"/><c:lblOffset val=\"100\"/></c:catAx>\
         <c:valAx><c:axId val=\"20\"/><c:scaling><c:orientation val=\"minMax\"/></c:scaling><c:delete val=\"0\"/>\
         <c:axPos val=\"l\"/><c:numFmt formatCode=\"General\" sourceLinked=\"1\"/>\
         <c:tickLblPos val=\"nextTo\"/><c:crossAx val=\"10\"/><c:crosses val=\"autoZero\"/><c:crossBetween val=\"between\"/></c:valAx>\
         </c:plotArea></c:chart></c:chartSpace>",
        series_fill = fill("4472C4"),
        red = fill("FF0000"),
    )
}

fn pie_chart() -> String {
    format!(
        "<c:chartSpace {NS}><c:chart><c:plotArea>\
         <c:pieChart><c:varyColors val=\"1\"/>\
         <c:ser><c:idx val=\"0\"/><c:order val=\"0\"/><c:tx><c:strRef><c:f>Sheet1!$B$1</c:f></c:strRef></c:tx>\
         <c:dPt><c:idx val=\"0\"/><c:bubble3D val=\"0\"/>{green}</c:dPt>\
         <c:dPt><c:idx val=\"2\"/><c:bubble3D val=\"0\"/><c:explosion val=\"20\"/>{orange}</c:dPt>\
         <c:cat><c:strRef><c:f>Sheet1!$A$2:$A$5</c:f></c:strRef></c:cat>\
         <c:val><c:numRef><c:f>Sheet1!$B$2:$B$5</c:f></c:numRef></c:val></c:ser>\
         <c:firstSliceAng val=\"0\"/></c:pieChart>\
         </c:plotArea></c:chart></c:chartSpace>",
        green = fill("00B050"),
        orange = fill("FFC000"),
    )
}

fn read(xml: &str) -> Chart {
    read_chart(&parse(xml.as_bytes()).unwrap()).expect("chart must be read")
}

fn save(ch: &Chart) -> String {
    let wb = Workbook { sheets: vec![Arc::new(Sheet::new("Sheet1"))], ..Workbook::default() };
    write_chart(&wb, 0, ch, "Book1")
}

fn round_trip(xml: &str) -> String {
    let once = save(&read(xml));
    let twice = save(&read(&once));
    assert_eq!(once, twice, "second save differs from the first");
    once
}

/// Every `<c:dPt>...</c:dPt>` element, in order.
fn points(xml: &str) -> Vec<&str> {
    xml.split("<c:dPt>").skip(1).map(|p| &p[..p.find("</c:dPt>").expect("closed dPt")]).collect()
}

fn pos(hay: &str, needle: &str) -> usize {
    hay.find(needle).unwrap_or_else(|| panic!("no {needle} in {hay}"))
}

#[test]
fn a_column_point_fill_is_kept_in_schema_order() {
    let out = round_trip(&column_chart());
    let pts = points(&out);
    assert_eq!(pts.len(), 1, "{out}");
    assert!(pts[0].contains("<c:idx val=\"1\"/>"), "{}", pts[0]);
    assert!(pts[0].contains("<a:srgbClr val=\"FF0000\"/>"), "{}", pts[0]);
    assert!(pos(pts[0], "<c:idx") < pos(pts[0], "<c:spPr>"), "idx comes first in CT_DPt: {}", pts[0]);
    assert!(pos(&out, "<c:dPt>") < pos(&out, "<c:cat>"), "dPt comes before c:cat: {out}");
}

#[test]
fn invert_if_negative_and_vary_colors_are_kept() {
    let out = round_trip(&column_chart());
    let ser = &out[pos(&out, "<c:ser>")..];
    let inv = pos(ser, "<c:invertIfNegative val=\"1\"/>");
    assert!(inv < pos(ser, "<c:dPt>"), "the series' invertIfNegative comes before its dPt: {ser}");
    assert!(out.contains("<c:varyColors val=\"1\"/>"), "varyColors as read: {out}");
}

#[test]
fn pie_slice_colours_and_explosion_are_kept() {
    let out = round_trip(&pie_chart());
    let pts = points(&out);
    assert_eq!(pts.len(), 2, "{out}");
    assert!(pts[0].contains("<c:idx val=\"0\"/>") && pts[0].contains("<a:srgbClr val=\"00B050\"/>"), "{}", pts[0]);
    assert!(pts[1].contains("<c:idx val=\"2\"/>") && pts[1].contains("<a:srgbClr val=\"FFC000\"/>"), "{}", pts[1]);
    assert!(pts[1].contains("<c:explosion val=\"20\"/>"), "{}", pts[1]);
    assert!(pos(pts[1], "<c:explosion") < pos(pts[1], "<c:spPr>"), "explosion before spPr in CT_DPt: {}", pts[1]);
}
