//! Synthetic DrawingML only: drop lines and high-low lines (`CT_ChartLines`, ECMA-376 Part 1
//! §21.2.2.53 / §21.2.2.80) on line, area and stock charts, and a stock chart's up/down bars,
//! survive an XLSX save and reopen in schema order.

use crate::{chart::read_chart, read_xlsx, write_xlsx, xml::parse};

const NS: &str =
    "xmlns:c=\"http://schemas.openxmlformats.org/drawingml/2006/chart\" xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\"";

fn ser(i: u32, v: &str) -> String {
    format!(
        "<c:ser><c:idx val=\"{i}\"/><c:order val=\"{i}\"/><c:val><c:numLit><c:formatCode>General</c:formatCode><c:ptCount val=\"1\"/><c:pt idx=\"0\"><c:v>{v}</c:v></c:pt></c:numLit></c:val></c:ser>"
    )
}

/// Reads one chart whose plot area holds `group`, then saves it in a workbook with `n` series.
fn chart(group: &str, n: usize) -> gridcraft_model::Chart {
    let xml = format!("<c:chartSpace {NS}><c:chart><c:plotArea>{group}<c:catAx/><c:valAx/></c:plotArea></c:chart></c:chartSpace>");
    let mut c = read_chart(&parse(xml.as_bytes()).unwrap()).unwrap();
    c.series = vec![gridcraft_model::Series { values: "Sheet1!$A$1:$A$2".into(), ..Default::default() }; n];
    c
}

fn save(c: gridcraft_model::Chart) -> Vec<u8> {
    let mut wb = gridcraft_model::Workbook::new();
    std::sync::Arc::make_mut(&mut wb.sheets[0]).charts.push(c);
    write_xlsx(&wb).unwrap()
}

fn chart_xml(bytes: &[u8]) -> String {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    std::io::Read::read_to_string(&mut zip.by_name("xl/charts/chart1.xml").unwrap(), &mut xml).unwrap();
    xml
}

/// Saves `bytes`' first chart again after a reopen.
fn resave(bytes: &[u8]) -> String {
    let (wb, _) = read_xlsx(bytes).unwrap();
    chart_xml(&write_xlsx(&wb).unwrap())
}

/// The whole `<c:name .../>` or `<c:name ...>...</c:name>` element, if written.
fn element<'a>(xml: &'a str, name: &str) -> Option<&'a str> {
    let open = format!("<c:{name}");
    let start = xml.match_indices(&open).map(|(i, _)| i).find(|&i| matches!(xml.as_bytes().get(i + open.len()), Some(b'>' | b'/' | b' ')))?;
    let rest = &xml[start..];
    let gt = rest.find('>')?;
    if rest[..gt].ends_with('/') {
        return Some(&rest[..=gt]);
    }
    let close = format!("</c:{name}>");
    rest.find(&close).map(|e| &rest[..e + close.len()])
}

fn pos(xml: &str, name: &str) -> usize {
    let e = element(xml, name).unwrap_or_else(|| panic!("no <c:{name}> in {xml}"));
    e.as_ptr() as usize - xml.as_ptr() as usize
}

const RED_DASH: &str = r#"<c:spPr><a:ln w="12700"><a:solidFill><a:srgbClr val="FF0000"/></a:solidFill><a:prstDash val="dash"/></a:ln></c:spPr>"#;

#[test]
fn line_chart_drop_lines_and_high_low_lines_are_saved_in_schema_order() {
    let group = format!(
        "<c:lineChart><c:grouping val=\"standard\"/><c:varyColors val=\"0\"/>{}{}<c:dropLines>{RED_DASH}</c:dropLines><c:hiLowLines/><c:marker val=\"1\"/><c:axId val=\"1\"/><c:axId val=\"2\"/></c:lineChart>",
        ser(0, "10"),
        ser(1, "30")
    );
    let bytes = save(chart(&group, 2));
    for xml in [chart_xml(&bytes), resave(&bytes)] {
        let drop = element(&xml, "dropLines").unwrap_or_else(|| panic!("dropLines lost: {xml}"));
        assert!(drop.contains("w=\"12700\"") && drop.contains("FF0000") && drop.contains("<a:prstDash val=\"dash\"/>"), "{drop}");
        let hilo = element(&xml, "hiLowLines").unwrap_or_else(|| panic!("hiLowLines lost: {xml}"));
        assert!(!hilo.contains("<a:ln"), "an empty hiLowLines stays the default line: {hilo}");
        // CT_LineChart: ser*, dLbls?, dropLines?, hiLowLines?, upDownBars?, marker?, smooth?, axId+.
        // Series may hold `<c:marker>` of their own: check the group's children after the last series.
        let line = element(&xml, "lineChart").unwrap_or_else(|| panic!("no lineChart: {xml}"));
        let tail = &line[line.rfind("</c:ser>").expect("series written")..];
        let (d, h, m, a) = (pos(tail, "dropLines"), pos(tail, "hiLowLines"), pos(tail, "marker"), pos(tail, "axId"));
        assert!(d < h && h < m && m < a, "order drop {d} hilo {h} marker {m} axId {a}: {line}");
    }
}

#[test]
fn line_and_area_charts_without_them_write_none() {
    let line = format!(
        "<c:lineChart><c:grouping val=\"standard\"/><c:varyColors val=\"0\"/>{}<c:marker val=\"1\"/><c:axId val=\"1\"/><c:axId val=\"2\"/></c:lineChart>",
        ser(0, "10")
    );
    let area = format!(
        "<c:areaChart><c:grouping val=\"standard\"/><c:varyColors val=\"0\"/>{}<c:axId val=\"1\"/><c:axId val=\"2\"/></c:areaChart>",
        ser(0, "10")
    );
    for g in [line, area] {
        let xml = chart_xml(&save(chart(&g, 1)));
        assert!(element(&xml, "dropLines").is_none() && element(&xml, "hiLowLines").is_none(), "{xml}");
    }
}

#[test]
fn area_chart_drop_lines_are_saved_before_the_axis_ids() {
    let group = format!(
        "<c:areaChart><c:grouping val=\"standard\"/><c:varyColors val=\"0\"/>{}{}<c:dropLines/><c:axId val=\"1\"/><c:axId val=\"2\"/></c:areaChart>",
        ser(0, "10"),
        ser(1, "30")
    );
    let bytes = save(chart(&group, 2));
    for xml in [chart_xml(&bytes), resave(&bytes)] {
        let area = element(&xml, "areaChart").unwrap_or_else(|| panic!("no areaChart: {xml}"));
        let drop = element(area, "dropLines").unwrap_or_else(|| panic!("dropLines lost: {xml}"));
        assert!(!drop.contains("<a:ln"), "{drop}");
        assert!(pos(area, "dropLines") < pos(area, "axId"), "{area}");
        assert!(element(area, "hiLowLines").is_none(), "CT_AreaChart has no hiLowLines: {area}");
    }
}

#[test]
fn stock_chart_keeps_its_high_low_line_format_and_up_down_bars() {
    let group = format!(
        "<c:stockChart>{}{}{}{}<c:hiLowLines><c:spPr><a:ln w=\"9525\"><a:solidFill><a:srgbClr val=\"00B050\"/></a:solidFill></a:ln></c:spPr></c:hiLowLines><c:upDownBars><c:gapWidth val=\"150\"/><c:upBars/><c:downBars/></c:upDownBars><c:axId val=\"1\"/><c:axId val=\"2\"/></c:stockChart>",
        ser(0, "20"),
        ser(1, "40"),
        ser(2, "10"),
        ser(3, "30")
    );
    let c = chart(&group, 4);
    assert!(c.up_down_bars.is_some(), "a stock chart's upDownBars are read");
    let bytes = save(c);
    for xml in [chart_xml(&bytes), resave(&bytes)] {
        let stock = element(&xml, "stockChart").unwrap_or_else(|| panic!("no stockChart: {xml}"));
        let hilo = element(stock, "hiLowLines").unwrap_or_else(|| panic!("hiLowLines lost: {xml}"));
        assert!(hilo.contains("w=\"9525\"") && hilo.contains("00B050"), "the line's own format is kept: {hilo}");
        assert!(element(stock, "upDownBars").is_some(), "upDownBars lost: {xml}");
        // CT_StockChart: ser{3,4}, dLbls?, dropLines?, hiLowLines?, upDownBars?, axId{2}.
        let (s, h, u, a) = (pos(stock, "ser"), pos(stock, "hiLowLines"), pos(stock, "upDownBars"), pos(stock, "axId"));
        assert!(s < h && h < u && u < a, "order ser {s} hilo {h} bars {u} axId {a}: {stock}");
    }
}

#[test]
fn stock_chart_without_high_low_lines_is_saved_without_them() {
    let group = format!("<c:stockChart>{}{}{}<c:axId val=\"1\"/><c:axId val=\"2\"/></c:stockChart>", ser(0, "20"), ser(1, "10"), ser(2, "15"));
    let bytes = save(chart(&group, 3));
    for xml in [chart_xml(&bytes), resave(&bytes)] {
        let stock = element(&xml, "stockChart").unwrap_or_else(|| panic!("no stockChart: {xml}"));
        assert!(element(stock, "hiLowLines").is_none() && element(stock, "upDownBars").is_none(), "{stock}");
    }
}
