//! XML Spreadsheet 2003 save: what the reader takes from a file is written back and reads the same.
use crate::{is_spreadsheetml, read_spreadsheetml, write_spreadsheetml};
use gridcraft_core::{CellRef, DateSystem, Value};
use gridcraft_model::Workbook;

const HEAD: &str = r##"<?xml version="1.0"?>
<?mso-application progid="Excel.Sheet"?>
<Workbook xmlns="urn:schemas-microsoft-com:office:spreadsheet" xmlns:o="urn:schemas-microsoft-com:office:office"
 xmlns:x="urn:schemas-microsoft-com:office:excel" xmlns:ss="urn:schemas-microsoft-com:office:spreadsheet"
 xmlns:html="http://www.w3.org/TR/REC-html40">
"##;

const VALUES: &str = r##"<Worksheet ss:Name="Data &amp; more"><Table>
  <Row><Cell><Data ss:Type="Number">1.5</Data></Cell><Cell><Data ss:Type="String">a&lt;b &amp; "c" &gt; d</Data></Cell>
   <Cell ss:Index="5"><Data ss:Type="Boolean">1</Data></Cell><Cell><Data ss:Type="Error">#DIV/0!</Data></Cell>
   <Cell><Data ss:Type="Boolean">0</Data></Cell><Cell><Data ss:Type="Error">#N/A</Data></Cell></Row>
  <Row><Cell><Data ss:Type="Number">-0.1</Data></Cell><Cell><Data ss:Type="Number">0.0000001</Data></Cell>
   <Cell><Data ss:Type="Number">123456789012</Data></Cell><Cell><Data ss:Type="Number">1E+300</Data></Cell>
   <Cell><Data ss:Type="String">two&#10;lines</Data></Cell></Row>
  <Row ss:Index="4"><Cell ss:MergeAcross="2"><Data ss:Type="String">wide</Data></Cell><Cell><Data ss:Type="Number">7</Data></Cell></Row>
  <Row><Cell ss:MergeDown="1"><Data ss:Type="String">tall</Data></Cell><Cell><Data ss:Type="Number">8</Data></Cell></Row>
  <Row><Cell ss:Index="2"><Data ss:Type="Number">9</Data></Cell></Row>
  <Row ss:Index="9"><Cell ss:Index="3" ss:MergeAcross="1" ss:MergeDown="1"/><Cell><Data ss:Type="Number">10</Data></Cell></Row>
 </Table></Worksheet>
 <Worksheet ss:Name="Second"><Table><Row ss:Index="2"><Cell ss:Index="3"><Data ss:Type="String">far</Data></Cell></Row></Table></Worksheet>
 <Worksheet ss:Name="Empty"/>"##;

const FORMULAS: &str = r##"<Worksheet ss:Name="F"><Table>
  <Row><Cell><Data ss:Type="Number">21</Data></Cell><Cell ss:Formula="=RC[-1]*2"><Data ss:Type="Number">42</Data></Cell>
   <Cell ss:Formula="=SUM(R1C1:R2C1)"><Data ss:Type="Number">21</Data></Cell>
   <Cell ss:Formula="=IF(RC[-3]&gt;1,&quot;big&quot;,&quot;small&quot;)"><Data ss:Type="String">big</Data></Cell>
   <Cell ss:Formula="=1/0"><Data ss:Type="Error">#DIV/0!</Data></Cell></Row>
  <Row ss:Index="3"><Cell ss:Index="2" ss:Formula="=R[-2]C[-1]+R1C"><Data ss:Type="Number">63</Data></Cell></Row>
 </Table></Worksheet>"##;

const STYLES: &str = r##"<Styles>
  <Style ss:ID="Default" ss:Name="Normal"><Font ss:FontName="Arial" ss:Size="10"/></Style>
  <Style ss:ID="s1"><Font ss:Bold="1" ss:Color="#FF0000" ss:Underline="Single"/><Interior ss:Color="#FFFF00" ss:Pattern="Solid"/>
   <Borders><Border ss:Position="Bottom" ss:LineStyle="Continuous" ss:Weight="2" ss:Color="#0000FF"/>
    <Border ss:Position="Top" ss:LineStyle="Dot"/></Borders>
   <Alignment ss:Horizontal="Center" ss:Vertical="Top" ss:WrapText="1" ss:Rotate="45"/></Style>
  <Style ss:ID="s2" ss:Parent="s1"><NumberFormat ss:Format="Percent"/><Protection ss:Protected="0" ss:HideFormula="1"/></Style>
  <Style ss:ID="s3"><NumberFormat ss:Format="0.000"/><Interior ss:Color="#00FF00" ss:Pattern="Solid"/></Style>
  <Style ss:ID="s4"><Font ss:Italic="1" ss:Size="14"/><NumberFormat ss:Format="yyyy\-mm\-dd"/></Style>
 </Styles>
 <Worksheet ss:Name="S"><Table><Row>
  <Cell><Data ss:Type="Number">1</Data></Cell><Cell ss:StyleID="s1"><Data ss:Type="Number">2</Data></Cell>
  <Cell ss:StyleID="s2"><Data ss:Type="Number">0.5</Data></Cell><Cell ss:StyleID="s3"/>
  <Cell ss:StyleID="s4"><Data ss:Type="Number">46037</Data></Cell><Cell ss:StyleID="s1"><Data ss:Type="String">again</Data></Cell>
 </Row></Table></Worksheet>"##;

const LAYOUT: &str = r##"<Names><NamedRange ss:Name="Sales" ss:RefersTo="=Sheet1!R1C1:R5C2"/></Names>
 <Worksheet ss:Name="Sheet1"><Names><NamedRange ss:Name="Local" ss:RefersTo="=Sheet1!R2C3"/></Names>
  <Table ss:DefaultColumnWidth="60" ss:DefaultRowHeight="15">
  <Column ss:Width="30"/><Column ss:Index="3" ss:Span="2" ss:Width="75" ss:Hidden="1"/><Column ss:Width="15"/>
  <Row ss:Height="30"><Cell ss:HRef="https://example.com/?a=1&amp;b=2" ss:HRefScreenTip="tip"><Data ss:Type="String">link</Data>
   <Comment ss:Author="Ann"><ss:Data xmlns="http://www.w3.org/TR/REC-html40">Note &lt;text&gt;</ss:Data></Comment></Cell>
   <Cell ss:HRef="#Sheet1!A1"><Data ss:Type="String">here</Data></Cell></Row>
  <Row ss:Hidden="1"/>
 </Table>
 <x:WorksheetOptions><x:FreezePanes/><x:FrozenNoSplit/><x:SplitHorizontal>1</x:SplitHorizontal><x:SplitVertical>2</x:SplitVertical></x:WorksheetOptions>
 </Worksheet>
 <Worksheet ss:Name="Hidden"><x:WorksheetOptions><x:Visible>SheetHidden</x:Visible><x:Selected/></x:WorksheetOptions></Worksheet>
 <Worksheet ss:Name="Secret"><x:WorksheetOptions><x:Visible>SheetVeryHidden</x:Visible></x:WorksheetOptions></Worksheet>"##;

fn at(a1: &str) -> CellRef {
    CellRef::parse(a1).unwrap()
}

fn value(wb: &Workbook, sheet: usize, a1: &str) -> Value {
    wb.sheets[sheet].cell(at(a1)).map(|c| c.value.clone()).unwrap_or(Value::Empty)
}

fn formula(wb: &Workbook, a1: &str) -> Option<String> {
    wb.sheets[0].cell(at(a1)).and_then(|c| c.formula.as_ref()).map(|f| f.text.to_string())
}

/// The workbook read from `body`, the text saved from it, and the workbook read from that text.
fn round_trip(body: &str) -> (Workbook, String, Workbook) {
    let (wb, _) = read_spreadsheetml(format!("{HEAD}{body}</Workbook>").as_bytes()).unwrap();
    let bytes = write_spreadsheetml(&wb).unwrap();
    assert!(is_spreadsheetml(&bytes), "the saved file is recognised as XML Spreadsheet 2003");
    let text = String::from_utf8(bytes).unwrap();
    let (back, report) = read_spreadsheetml(text.as_bytes()).unwrap();
    assert!(report.warnings.is_empty(), "{:?}\n{text}", report.warnings);
    (wb, text, back)
}

#[test]
fn save_writes_the_excel_prolog_and_no_extent_counts() {
    let (_, text, _) = round_trip(VALUES);
    assert!(text.starts_with("<?xml"), "{text}");
    assert!(text.contains(r#"<?mso-application progid="Excel.Sheet"?>"#), "{text}");
    assert!(text.contains(r#"urn:schemas-microsoft-com:office:spreadsheet"#), "{text}");
    // Optional, and a count below the real extent makes the file unreadable: left out.
    assert!(!text.contains("ExpandedRowCount") && !text.contains("ExpandedColumnCount"), "{text}");
    assert!(!text.contains("Date1904"), "a 1900 workbook names no date system: {text}");
}

#[test]
fn save_round_trips_values_and_positions() {
    let (wb, text, back) = round_trip(VALUES);
    let names = |w: &Workbook| w.sheets.iter().map(|s| s.name.clone()).collect::<Vec<_>>();
    assert_eq!(names(&back), names(&wb));
    assert_eq!(names(&back)[0], "Data & more");
    for a1 in ["A1", "B1", "C1", "D1", "E1", "F1", "G1", "H1", "A2", "B2", "C2", "D2", "E2", "A4", "B4", "D4", "A5", "B5", "A6", "B6", "C9", "E9"] {
        assert_eq!(value(&back, 0, a1), value(&wb, 0, a1), "{a1}\n{text}");
    }
    assert_eq!(value(&back, 0, "B1"), Value::from("a<b & \"c\" > d"));
    assert_eq!(value(&back, 0, "E2"), value(&wb, 0, "E2"), "a line break inside text survives\n{text}");
    assert_eq!(value(&back, 0, "D4"), Value::Number(7.0), "the cell after a merge stays in its column\n{text}");
    assert_eq!(value(&back, 0, "B6"), Value::Number(9.0), "the cell beside a merged-down cell stays in its column\n{text}");
    assert_eq!(value(&back, 0, "E9"), Value::Number(10.0));
    assert_eq!(value(&back, 1, "C2"), Value::from("far"));
    assert_eq!(back.sheets[2].name, "Empty");
}

#[test]
fn save_round_trips_merges() {
    let (wb, text, back) = round_trip(VALUES);
    assert_eq!(wb.sheets[0].merges.len(), 3);
    assert_eq!(back.sheets[0].merges, wb.sheets[0].merges, "{text}");
}

#[test]
fn save_round_trips_formulas_with_their_values() {
    let (wb, text, back) = round_trip(FORMULAS);
    assert_eq!(formula(&wb, "B1").as_deref(), Some("A1*2"));
    for a1 in ["A1", "B1", "C1", "D1", "E1", "B3"] {
        assert_eq!(formula(&back, a1), formula(&wb, a1), "{a1}\n{text}");
        assert_eq!(value(&back, 0, a1), value(&wb, 0, a1), "{a1}\n{text}");
    }
    assert!(formula(&back, "B3").is_some(), "{text}");
    assert!(text.contains(r#"ss:Formula="=RC[-1]*2""#), "formulas are saved in R1C1 form: {text}");
}

#[test]
fn save_round_trips_cell_styles() {
    let (wb, text, back) = round_trip(STYLES);
    let style = |w: &Workbook, a1: &str| w.styles.get(w.sheets[0].style_id(at(a1))).clone();
    for a1 in ["A1", "B1", "C1", "D1", "E1", "F1", "G1"] {
        assert_eq!(style(&back, a1), style(&wb, a1), "{a1}\n{text}");
    }
    // Guards on the fixture itself: the styles differ from each other and from the default.
    assert!(style(&back, "B1").font.bold && !style(&back, "A1").font.bold);
    assert_eq!(style(&back, "A1").font.name, "Arial");
    assert_ne!(style(&back, "C1"), style(&back, "B1"));
    assert_eq!(style(&back, "F1"), style(&back, "B1"), "one style used by two cells");
    assert_eq!(value(&back, 0, "E1"), Value::Number(46037.0), "a date stays a number with its date format");
    assert_eq!(style(&back, "E1").num_fmt, style(&wb, "E1").num_fmt);
}

#[test]
fn save_round_trips_sizes_panes_links_notes_names_and_sheet_state() {
    let (wb, text, back) = round_trip(LAYOUT);
    let (s, b) = (&wb.sheets[0], &back.sheets[0]);
    assert_eq!(b.default_col_width, s.default_col_width, "{text}");
    assert_eq!(b.default_row_height, s.default_row_height, "{text}");
    assert_eq!(b.cols.len(), s.cols.len(), "{text}");
    for (k, c) in &s.cols {
        let got = b.cols.get(k).unwrap_or_else(|| panic!("column {k} is missing\n{text}"));
        assert_eq!((got.size, got.hidden), (c.size, c.hidden), "column {k}\n{text}");
    }
    assert_eq!(b.rows[&0].size, s.rows[&0].size, "{text}");
    assert!(b.rows[&1].hidden, "{text}");
    assert_eq!(s.freeze, Some((1, 2)));
    assert_eq!(b.freeze, s.freeze, "{text}");
    for a1 in ["A1", "B1"] {
        let (want, got) = (&s.hyperlinks[&at(a1)], &b.hyperlinks[&at(a1)]);
        assert_eq!(
            (got.target.as_str(), got.tooltip.as_deref(), got.external),
            (want.target.as_str(), want.tooltip.as_deref(), want.external),
            "{a1}\n{text}"
        );
    }
    assert_eq!(b.hyperlinks[&at("A1")].target, "https://example.com/?a=1&b=2");
    let (want, got) = (&s.comments[&at("A1")], &b.comments[&at("A1")]);
    assert_eq!((got.author.as_str(), got.text.as_str()), (want.author.as_str(), want.text.as_str()), "{text}");
    assert_eq!(got.text, "Note <text>");
    let state = |w: &Workbook| w.sheets.iter().map(|s| s.visibility).collect::<Vec<_>>();
    assert_eq!(state(&back), state(&wb), "{text}");
    assert_eq!(back.active_sheet.get(), wb.active_sheet.get(), "{text}");
    let names = |w: &Workbook| w.names.iter().map(|n| (n.name.clone(), n.scope, n.formula.clone())).collect::<Vec<_>>();
    assert_eq!(names(&wb).len(), 2);
    assert_eq!(names(&back), names(&wb), "{text}");
}

#[test]
fn save_keeps_the_1904_date_system() {
    let body = format!("<x:ExcelWorkbook><x:Date1904/></x:ExcelWorkbook>{STYLES}");
    let (wb, text, back) = round_trip(&body);
    assert_eq!(wb.date_system, DateSystem::D1904);
    assert_eq!(back.date_system, DateSystem::D1904, "{text}");
    assert_eq!(value(&back, 0, "E1"), value(&wb, 0, "E1"));
}

#[test]
fn saving_what_was_just_read_back_gives_the_same_file() {
    for body in [VALUES, FORMULAS, STYLES, LAYOUT] {
        let (_, text, back) = round_trip(body);
        let again = String::from_utf8(write_spreadsheetml(&back).unwrap()).unwrap();
        assert_eq!(again, text);
    }
}
