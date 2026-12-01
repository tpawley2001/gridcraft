//! Tilde handling in lookup, SEARCH and criteria patterns.
//! Expected values measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

#[allow(dead_code)]
enum Want {
    Num(f64),
    Text(&'static str),
    Bool(bool),
    Err(&'static str),
}

fn set(wb: &mut Workbook, a1: &str, c: Cell) {
    wb.sheet_mut(0).unwrap().cells.set(CellRef::parse(a1).unwrap(), c);
}

fn book() -> Workbook {
    #[allow(unused_mut)]
    let mut wb = Workbook::new();
    set(&mut wb, "K1", Cell::value(Value::Text(r#"apple"#.into())));
    set(&mut wb, "L1", Cell::value(Value::Number(1.0)));
    set(&mut wb, "K2", Cell::value(Value::Text(r#"a~b"#.into())));
    set(&mut wb, "L2", Cell::value(Value::Number(2.0)));
    set(&mut wb, "K3", Cell::value(Value::Text(r#"a~~b"#.into())));
    set(&mut wb, "L3", Cell::value(Value::Number(3.0)));
    set(&mut wb, "K4", Cell::value(Value::Text(r#"a~"#.into())));
    set(&mut wb, "L4", Cell::value(Value::Number(4.0)));
    set(&mut wb, "K5", Cell::value(Value::Text(r#"~"#.into())));
    set(&mut wb, "L5", Cell::value(Value::Number(5.0)));
    set(&mut wb, "K6", Cell::value(Value::Text(r#"ap*le"#.into())));
    set(&mut wb, "L6", Cell::value(Value::Number(6.0)));
    set(&mut wb, "K7", Cell::value(Value::Text(r#"a?b"#.into())));
    set(&mut wb, "L7", Cell::value(Value::Number(7.0)));
    set(&mut wb, "K8", Cell::value(Value::Text(r#"x~*"#.into())));
    set(&mut wb, "L8", Cell::value(Value::Number(8.0)));
    set(&mut wb, "K9", Cell::value(Value::Text(r#"a~x"#.into())));
    set(&mut wb, "L9", Cell::value(Value::Number(9.0)));
    set(&mut wb, "K10", Cell::value(Value::Text(r#"end"#.into())));
    set(&mut wb, "L10", Cell::value(Value::Number(10.0)));
    wb
}

#[test]
fn tilde_in_lookup_and_search_patterns_match_excel() {
    let rows: &[(&str, &str, Want)] = &[
        ("B1", r#"=MATCH("a~b",K1:K10,0)"#, Want::Err(r#"#N/A"#)),
        ("B2", r#"=XMATCH("a~b",K1:K10,2)"#, Want::Err(r#"#N/A"#)),
        ("B3", r#"=XLOOKUP("a~b",K1:K10,L1:L10,"nf",2)"#, Want::Text(r#"nf"#)),
        ("B4", r#"=VLOOKUP("a~b",K1:L10,2,FALSE)"#, Want::Err(r#"#N/A"#)),
        ("B5", r#"=COUNTIF(K1:K10,"a~b")"#, Want::Num(1.0)),
        ("B6", r#"=SEARCH("a~b","za~~b a~b ~ a~x")"#, Want::Err(r#"#VALUE!"#)),
        ("B7", r#"=MATCH("a~~b",K1:K10,0)"#, Want::Num(2.0)),
        ("B8", r#"=XMATCH("a~~b",K1:K10,2)"#, Want::Num(2.0)),
        ("B9", r#"=XLOOKUP("a~~b",K1:K10,L1:L10,"nf",2)"#, Want::Num(2.0)),
        ("B10", r#"=VLOOKUP("a~~b",K1:L10,2,FALSE)"#, Want::Num(2.0)),
        ("B11", r#"=COUNTIF(K1:K10,"a~~b")"#, Want::Num(1.0)),
        ("B12", r#"=SEARCH("a~~b","za~~b a~b ~ a~x")"#, Want::Num(7.0)),
        ("B13", r#"=MATCH("a~",K1:K10,0)"#, Want::Err(r#"#N/A"#)),
        ("B14", r#"=XMATCH("a~",K1:K10,2)"#, Want::Err(r#"#N/A"#)),
        ("B15", r#"=XLOOKUP("a~",K1:K10,L1:L10,"nf",2)"#, Want::Text(r#"nf"#)),
        ("B16", r#"=VLOOKUP("a~",K1:L10,2,FALSE)"#, Want::Err(r#"#N/A"#)),
        ("B17", r#"=COUNTIF(K1:K10,"a~")"#, Want::Num(1.0)),
        ("B18", r#"=SEARCH("a~","za~~b a~b ~ a~x")"#, Want::Num(2.0)),
        ("B19", r#"=MATCH("a~~",K1:K10,0)"#, Want::Num(4.0)),
        ("B20", r#"=XMATCH("a~~",K1:K10,2)"#, Want::Num(4.0)),
        ("B21", r#"=XLOOKUP("a~~",K1:K10,L1:L10,"nf",2)"#, Want::Num(4.0)),
        ("B22", r#"=VLOOKUP("a~~",K1:L10,2,FALSE)"#, Want::Num(4.0)),
        ("B23", r#"=COUNTIF(K1:K10,"a~~")"#, Want::Num(0.0)),
        ("B24", r#"=SEARCH("a~~","za~~b a~b ~ a~x")"#, Want::Num(2.0)),
        ("B25", r#"=MATCH("~",K1:K10,0)"#, Want::Err(r#"#N/A"#)),
        ("B26", r#"=XMATCH("~",K1:K10,2)"#, Want::Err(r#"#N/A"#)),
        ("B27", r#"=XLOOKUP("~",K1:K10,L1:L10,"nf",2)"#, Want::Text(r#"nf"#)),
        ("B28", r#"=VLOOKUP("~",K1:L10,2,FALSE)"#, Want::Err(r#"#N/A"#)),
        ("B29", r#"=COUNTIF(K1:K10,"~")"#, Want::Num(1.0)),
        ("B30", r#"=SEARCH("~","za~~b a~b ~ a~x")"#, Want::Num(1.0)),
        ("B31", r#"=MATCH("~~",K1:K10,0)"#, Want::Num(5.0)),
        ("B32", r#"=XMATCH("~~",K1:K10,2)"#, Want::Num(5.0)),
        ("B33", r#"=XLOOKUP("~~",K1:K10,L1:L10,"nf",2)"#, Want::Num(5.0)),
        ("B34", r#"=VLOOKUP("~~",K1:L10,2,FALSE)"#, Want::Num(5.0)),
        ("B35", r#"=COUNTIF(K1:K10,"~~")"#, Want::Num(0.0)),
        ("B36", r#"=SEARCH("~~","za~~b a~b ~ a~x")"#, Want::Num(3.0)),
        ("B37", r#"=MATCH("ap~*le",K1:K10,0)"#, Want::Num(6.0)),
        ("B38", r#"=XMATCH("ap~*le",K1:K10,2)"#, Want::Num(6.0)),
        ("B39", r#"=XLOOKUP("ap~*le",K1:K10,L1:L10,"nf",2)"#, Want::Num(6.0)),
        ("B40", r#"=VLOOKUP("ap~*le",K1:L10,2,FALSE)"#, Want::Num(6.0)),
        ("B41", r#"=COUNTIF(K1:K10,"ap~*le")"#, Want::Num(1.0)),
        ("B42", r#"=SEARCH("ap~*le","za~~b a~b ~ a~x")"#, Want::Err(r#"#VALUE!"#)),
        ("B43", r#"=MATCH("a~?b",K1:K10,0)"#, Want::Num(7.0)),
        ("B44", r#"=XMATCH("a~?b",K1:K10,2)"#, Want::Num(7.0)),
        ("B45", r#"=XLOOKUP("a~?b",K1:K10,L1:L10,"nf",2)"#, Want::Num(7.0)),
        ("B46", r#"=VLOOKUP("a~?b",K1:L10,2,FALSE)"#, Want::Num(7.0)),
        ("B47", r#"=COUNTIF(K1:K10,"a~?b")"#, Want::Num(1.0)),
        ("B48", r#"=SEARCH("a~?b","za~~b a~b ~ a~x")"#, Want::Err(r#"#VALUE!"#)),
        ("B49", r#"=MATCH("x~~*",K1:K10,0)"#, Want::Num(8.0)),
        ("B50", r#"=XMATCH("x~~*",K1:K10,2)"#, Want::Num(8.0)),
        ("B51", r#"=XLOOKUP("x~~*",K1:K10,L1:L10,"nf",2)"#, Want::Num(8.0)),
        ("B52", r#"=VLOOKUP("x~~*",K1:L10,2,FALSE)"#, Want::Num(8.0)),
        ("B53", r#"=COUNTIF(K1:K10,"x~~*")"#, Want::Num(1.0)),
        ("B54", r#"=SEARCH("x~~*","za~~b a~b ~ a~x")"#, Want::Err(r#"#VALUE!"#)),
        ("B55", r#"=MATCH("x~*",K1:K10,0)"#, Want::Err(r#"#N/A"#)),
        ("B56", r#"=XMATCH("x~*",K1:K10,2)"#, Want::Err(r#"#N/A"#)),
        ("B57", r#"=XLOOKUP("x~*",K1:K10,L1:L10,"nf",2)"#, Want::Text(r#"nf"#)),
        ("B58", r#"=VLOOKUP("x~*",K1:L10,2,FALSE)"#, Want::Err(r#"#N/A"#)),
        ("B59", r#"=COUNTIF(K1:K10,"x~*")"#, Want::Num(0.0)),
        ("B60", r#"=SEARCH("x~*","za~~b a~b ~ a~x")"#, Want::Err(r#"#VALUE!"#)),
        ("B61", r#"=MATCH("a~x",K1:K10,0)"#, Want::Err(r#"#N/A"#)),
        ("B62", r#"=XMATCH("a~x",K1:K10,2)"#, Want::Err(r#"#N/A"#)),
        ("B63", r#"=XLOOKUP("a~x",K1:K10,L1:L10,"nf",2)"#, Want::Text(r#"nf"#)),
        ("B64", r#"=VLOOKUP("a~x",K1:L10,2,FALSE)"#, Want::Err(r#"#N/A"#)),
        ("B65", r#"=COUNTIF(K1:K10,"a~x")"#, Want::Num(1.0)),
        ("B66", r#"=SEARCH("a~x","za~~b a~b ~ a~x")"#, Want::Err(r#"#VALUE!"#)),
        ("B67", r#"=MATCH("a~~x",K1:K10,0)"#, Want::Num(9.0)),
        ("B68", r#"=XMATCH("a~~x",K1:K10,2)"#, Want::Num(9.0)),
        ("B69", r#"=XLOOKUP("a~~x",K1:K10,L1:L10,"nf",2)"#, Want::Num(9.0)),
        ("B70", r#"=VLOOKUP("a~~x",K1:L10,2,FALSE)"#, Want::Num(9.0)),
        ("B71", r#"=COUNTIF(K1:K10,"a~~x")"#, Want::Num(0.0)),
        ("B72", r#"=SEARCH("a~~x","za~~b a~b ~ a~x")"#, Want::Num(13.0)),
        ("B73", r#"=MATCH("a*~",K1:K10,0)"#, Want::Num(1.0)),
        ("B74", r#"=XMATCH("a*~",K1:K10,2)"#, Want::Num(1.0)),
        ("B75", r#"=XLOOKUP("a*~",K1:K10,L1:L10,"nf",2)"#, Want::Num(1.0)),
        ("B76", r#"=VLOOKUP("a*~",K1:L10,2,FALSE)"#, Want::Num(1.0)),
        ("B77", r#"=COUNTIF(K1:K10,"a*~")"#, Want::Num(7.0)),
        ("B78", r#"=SEARCH("a*~","za~~b a~b ~ a~x")"#, Want::Num(2.0)),
        ("B79", r#"=MATCH("*~~*",K1:K10,0)"#, Want::Num(2.0)),
        ("B80", r#"=XMATCH("*~~*",K1:K10,2)"#, Want::Num(2.0)),
        ("B81", r#"=XLOOKUP("*~~*",K1:K10,L1:L10,"nf",2)"#, Want::Num(2.0)),
        ("B82", r#"=VLOOKUP("*~~*",K1:L10,2,FALSE)"#, Want::Num(2.0)),
        ("B83", r#"=COUNTIF(K1:K10,"*~~*")"#, Want::Num(6.0)),
        ("B84", r#"=SEARCH("*~~*","za~~b a~b ~ a~x")"#, Want::Num(1.0)),
        ("B85", r#"=HLOOKUP("a~~b",TRANSPOSE(K1:L10),2,FALSE)"#, Want::Num(2.0)),
        ("B86", r#"=MATCH("a~~b",{"a~b","a~~b"},0)"#, Want::Num(1.0)),
        ("B87", r#"=MATCH("a~b",{"a~~b","a~b"},0)"#, Want::Err(r#"#N/A"#)),
        ("B88", r#"=COUNTIF(K1:K10,"<>a~~b")"#, Want::Num(9.0)),
        ("B89", r#"=COUNTIF(K1:K10,"=~")"#, Want::Num(1.0)),
        ("B90", r#"=SUMIF(K1:K10,"a~*",L1:L10)"#, Want::Num(0.0)),
        ("B91", r#"=COUNTIF(K1:K10,"*~")"#, Want::Num(10.0)),
        ("B92", r#"=XLOOKUP("a~~b",K1:K10,L1:L10,"nf",0)"#, Want::Num(3.0)),
        ("B93", r#"=XMATCH("a~~b",K1:K10,0)"#, Want::Num(3.0)),
        ("B94", r#"=SEARCH("~?","a?b")"#, Want::Num(2.0)),
        ("B95", r#"=SEARCH("~~?","a~?b")"#, Want::Num(2.0)),
        ("B96", r#"=FIND("~~","a~~b")"#, Want::Num(2.0)),
        ("B97", r#"=SUBSTITUTE("a~~b","~~","x")"#, Want::Text(r#"axb"#)),
    ];
    let mut wb = book();
    for (cell, f, _) in rows {
        set(&mut wb, cell, Cell::formula(Formula::new(f)));
    }
    Calc::new().recalc_all(&mut wb);
    let mut bad = Vec::new();
    for (cell, f, want) in rows {
        let got = wb.sheet(0).unwrap().value(CellRef::parse(cell).unwrap());
        let ok = match (want, &got) {
            (Want::Num(w), Value::Number(g)) => (w - g).abs() <= 1e-9 * w.abs().max(1e-300) || w == g,
            (Want::Text(w), Value::Text(g)) => &**g == *w,
            (Want::Bool(w), Value::Bool(g)) => w == g,
            (Want::Err(w), Value::Error(e)) => CellError::parse(w) == Some(*e),
            _ => false,
        };
        if !ok {
            bad.push(format!("{cell} {f}: got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
