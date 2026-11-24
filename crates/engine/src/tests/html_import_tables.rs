//! HTML table import: line breaks, Excel row runs and zero row spans (from storytold/gridcraft#4345, #4346, #4419 by Hamza0101).

use crate::clip_html::{HtmlCell, normalized, table_cells};

#[test]
fn a_br_is_a_line_break_in_the_cell() {
    // #4329: Excel's Web Page export writes an in-cell line break as `<br>`, and Excel reads
    // it back as a line feed. The page's own layout whitespace around it goes.
    let html = "<table><tr><td>alpha<br />\n    beta</td><td>alpha beta</td></tr>\
        <tr><td>a<br><br>b</td><td>  x <br> </td><td><br>y</td><td>a &amp;<BR style='mso-data-placement:same-cell'>b</td></tr></table>";
    let rows = table_cells(html, 2, 4);
    let text: Vec<Vec<&str>> = rows.iter().map(|r| r.iter().map(|c| c.text.as_str()).collect()).collect();
    assert_eq!(text, [vec!["alpha\nbeta", "alpha beta"], vec!["a\n\nb", "x", "y", "a &\nb"]]);
    // Paste matches the HTML with the tab-separated text, where the break reads as a space.
    assert_eq!(normalized(text[0][0]), normalized("alpha beta"));
}

#[test]
fn an_excel_row_span_of_blank_rows_keeps_later_rows_in_place() {
    // #4327: Excel writes blank rows 3 and 4 as one `<tr>` styled `mso-xlrowspan:2`, and reads
    // the value after them back at row 5.
    let html = "<table><tr><td>one</td></tr><tr><td>two</td></tr>\
        <tr height=40 style='height:30.0pt;mso-xlrowspan:2'><td colspan=2 style='mso-ignore:colspan'></td></tr>\
        <tr><td>five</td><td x:num=\"5\">5</td></tr><tr style='MSO-XLROWSPAN: 3'><td></td></tr><tr><td>nine</td></tr></table>";
    let rows = table_cells(html, 20, 3);
    let first: Vec<&str> = rows.iter().map(|r| r.first().map_or("", |c| c.text.as_str())).collect();
    assert_eq!(first, ["one", "two", "", "", "five", "", "", "", "nine"]);
    assert_eq!(rows[4][1].num, Some(5.0));
    // Without the style, or with a value that isn't a count, a row is one row.
    for style in [
        "",
        " style='height:15pt'",
        " style='mso-xlrowspan:x'",
        " style='mso-xlrowspan:0'",
        " style='mso-xlrowspan:2x'",
        " style='mso-xlrowspan:2.5'",
        " style='mso-xlrowspan:-2'",
        " style='mso-xlrowspan:'",
    ] {
        let html = format!("<table><tr{style}><td></td></tr><tr><td>b</td></tr></table>");
        assert_eq!(table_cells(&html, 5, 1).len(), 2, "{style}");
    }
    // The count ends at the declaration's `;`, with spaces around it.
    let html = "<table><tr style='mso-xlrowspan: 2 ;height:30pt'><td></td></tr><tr><td>b</td></tr></table>";
    assert_eq!(table_cells(html, 5, 1).len(), 3);
    // A hostile span, even one past `usize`, stops at the row limit.
    for n in ["99999999999999", "999999999999999999999999999999"] {
        let html = format!("<table><tr style='mso-xlrowspan:{n}'><td>a</td></tr><tr><td>b</td></tr></table>");
        assert_eq!(table_cells(&html, 10, 1).len(), 10, "{n}");
    }
}

/// The texts of `rows`, row by row.
fn texts(rows: &[Vec<HtmlCell>]) -> Vec<Vec<&str>> {
    rows.iter().map(|r| r.iter().map(|c| c.text.as_str()).collect()).collect()
}

/// #4330: `rowspan="0"` spans the rest of its row group, as the HTML table model reads it, and
/// no span reaches past its group.
#[test]
fn a_zero_rowspan_covers_the_rest_of_its_row_group() {
    // The issue's table: `22` sits in B2 under the span, and the next group starts at A3.
    let group = |span: &str| {
        format!(
            "<table><tbody><tr><td rowspan=\"{span}\">Group</td><td>11</td></tr><tr><td>22</td></tr></tbody>\
             <tbody><tr><td>Reset</td><td>33</td></tr></tbody></table>"
        )
    };
    for span in ["0", "2", " 0 "] {
        assert_eq!(texts(&table_cells(&group(span), 3, 2)), [vec!["Group", "11"], vec!["", "22"], vec!["Reset", "33"]], "rowspan={span}");
    }
    assert_eq!(texts(&table_cells(&group("1"), 3, 2)), [vec!["Group", "11"], vec!["22"], vec!["Reset", "33"]], "the rowspan=1 control");

    // Without row groups the whole table is one: a zero span reaches its last row.
    let html = "<table><tr><td rowspan=0>A</td><td>1</td></tr><tr><td>2</td></tr><tr><td>3</td></tr></table>";
    assert_eq!(texts(&table_cells(html, 3, 2)), [vec!["A", "1"], vec!["", "2"], vec!["", "3"]]);

    // A span longer than its group stops at the group's end, with or without the closing tag,
    // and a group's header and footer rows are groups of their own.
    for html in [
        // A closing tag for the implicit `tbody` rows outside a group are in ends it too.
        "<table><tr><td rowspan=5>A</td><td>1</td></tr></tbody><tr><td>2</td><td>3</td></tr></table>",
        "<table><tbody><tr><td rowspan=5>A</td><td>1</td></tr></tbody><tbody><tr><td>2</td><td>3</td></tr></tbody></table>",
        "<table><tbody><tr><td rowspan=5>A</td><td>1</td><tbody><tr><td>2</td><td>3</td></table>",
        "<table><thead><tr><th rowspan=0>A</th><th>1</th></tr></thead><tfoot><tr><td>2</td><td>3</td></tr></tfoot></table>",
    ] {
        assert_eq!(texts(&table_cells(html, 2, 2)), [vec!["A", "1"], vec!["2", "3"]], "{html}");
    }

    // A closing tag for a group that isn't open is ignored, and the span goes on (after
    // CodeRabbit's review): `</thead>` inside a `tbody`, and `</tfoot>` with no group at all.
    for html in [
        "<table><tbody><tr><td rowspan=2>A</td><td>1</td></tr></thead><tr><td>2</td></tr></tbody></table>",
        "<table><thead><tr><td rowspan=2>A</td><td>1</td></tr></tfoot><tr><td>2</td></tr></thead></table>",
        "<table></tfoot><tr><td rowspan=2>A</td><td>1</td></tr></thead><tr><td>2</td></tr></table>",
    ] {
        assert_eq!(texts(&table_cells(html, 2, 2)), [vec!["A", "1"], vec!["", "2"]], "{html}");
    }
    // A table that starts with a cell, no `tr`: the implicit `tbody` it opens ends at `</tbody>`.
    let html = "<table><td rowspan=0>A</td><td>1</td></tbody><tr><td>2</td><td>3</td></tr></table>";
    assert_eq!(texts(&table_cells(html, 2, 2)), [vec!["A", "1"], vec!["2", "3"]], "{html}");
}
