//! FILTERXML as measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook: result types,
//! XPath expressions that are not node-sets, empty elements, typed conversion of values and namespaces.
//! Formulas and values only; no workbook bytes.

use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_engine::Session;
use serde_json::json;

const X1: &str = "<r><i n='1'>10</i><i n='2'>abc</i><i n='3'> 7.5 </i><g><i>x</i></g><e/></r>";

fn eval(formula: &str) -> Value {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "X1", "values": [[X1]], "parse": false})).unwrap();
    s.execute("cell.set", json!({"cell": "A1", "input": formula})).unwrap();
    s.doc().unwrap().wb.sheet(0).unwrap().value(CellRef::parse("A1").unwrap())
}

#[allow(dead_code)]
enum Want {
    Num(f64),
    Text(&'static str),
    Bool(bool),
    Err(CellError),
}

#[test]
fn filterxml_matches_excel() {
    use Want::*;
    let rows: &[(&str, Want)] = &[
        ("=INDEX(FILTERXML(X1,\"//i\"),1)", Num(10.0)),
        ("=IFERROR(ROWS(FILTERXML(X1,\"//i\")),\"err\")", Num(4.0)),
        ("=IFERROR(COLUMNS(FILTERXML(X1,\"//i\")),\"err\")", Num(1.0)),
        ("=INDEX(FILTERXML(X1,\"//i/@n\"),1)", Num(1.0)),
        ("=IFERROR(ROWS(FILTERXML(X1,\"//i/@n\")),\"err\")", Num(3.0)),
        ("=IFERROR(COLUMNS(FILTERXML(X1,\"//i/@n\")),\"err\")", Num(1.0)),
        ("=INDEX(FILTERXML(X1,\"//i/text()\"),1)", Err(CellError::Value)),
        ("=IFERROR(ROWS(FILTERXML(X1,\"//i/text()\")),\"err\")", Num(4.0)),
        ("=IFERROR(COLUMNS(FILTERXML(X1,\"//i/text()\")),\"err\")", Num(1.0)),
        ("=INDEX(FILTERXML(X1,\"//i[2]\"),1)", Text("abc")),
        ("=IFERROR(ROWS(FILTERXML(X1,\"//i[2]\")),\"err\")", Num(1.0)),
        ("=IFERROR(COLUMNS(FILTERXML(X1,\"//i[2]\")),\"err\")", Num(1.0)),
        ("=INDEX(FILTERXML(X1,\"//i[@n='3']\"),1)", Num(7.5)),
        ("=IFERROR(ROWS(FILTERXML(X1,\"//i[@n='3']\")),\"err\")", Num(1.0)),
        ("=IFERROR(COLUMNS(FILTERXML(X1,\"//i[@n='3']\")),\"err\")", Num(1.0)),
        ("=INDEX(FILTERXML(X1,\"count(//i)\"),1)", Err(CellError::Value)),
        ("=IFERROR(ROWS(FILTERXML(X1,\"count(//i)\")),\"err\")", Text("err")),
        ("=IFERROR(COLUMNS(FILTERXML(X1,\"count(//i)\")),\"err\")", Text("err")),
        ("=INDEX(FILTERXML(X1,\"sum(//i[@n!='2'])\"),1)", Err(CellError::Value)),
        ("=IFERROR(ROWS(FILTERXML(X1,\"sum(//i[@n!='2'])\")),\"err\")", Text("err")),
        ("=IFERROR(COLUMNS(FILTERXML(X1,\"sum(//i[@n!='2'])\")),\"err\")", Text("err")),
        ("=INDEX(FILTERXML(X1,\"count(//i)>3\"),1)", Err(CellError::Value)),
        ("=IFERROR(ROWS(FILTERXML(X1,\"count(//i)>3\")),\"err\")", Text("err")),
        ("=IFERROR(COLUMNS(FILTERXML(X1,\"count(//i)>3\")),\"err\")", Text("err")),
        ("=INDEX(FILTERXML(X1,\"string(//i[2])\"),1)", Err(CellError::Value)),
        ("=IFERROR(ROWS(FILTERXML(X1,\"string(//i[2])\")),\"err\")", Text("err")),
        ("=IFERROR(COLUMNS(FILTERXML(X1,\"string(//i[2])\")),\"err\")", Text("err")),
        ("=INDEX(FILTERXML(X1,\"concat(//i[1],'-',//i[2])\"),1)", Err(CellError::Value)),
        ("=IFERROR(ROWS(FILTERXML(X1,\"concat(//i[1],'-',//i[2])\")),\"err\")", Text("err")),
        ("=IFERROR(COLUMNS(FILTERXML(X1,\"concat(//i[1],'-',//i[2])\")),\"err\")", Text("err")),
        ("=INDEX(FILTERXML(X1,\"//e\"),1)", Err(CellError::Value)),
        ("=IFERROR(ROWS(FILTERXML(X1,\"//e\")),\"err\")", Text("err")),
        ("=IFERROR(COLUMNS(FILTERXML(X1,\"//e\")),\"err\")", Text("err")),
        ("=INDEX(FILTERXML(X1,\"//zz\"),1)", Err(CellError::Value)),
        ("=IFERROR(ROWS(FILTERXML(X1,\"//zz\")),\"err\")", Text("err")),
        ("=IFERROR(COLUMNS(FILTERXML(X1,\"//zz\")),\"err\")", Text("err")),
        ("=INDEX(FILTERXML(X1,\"/r/g/i\"),1)", Text("x")),
        ("=IFERROR(ROWS(FILTERXML(X1,\"/r/g/i\")),\"err\")", Num(1.0)),
        ("=IFERROR(COLUMNS(FILTERXML(X1,\"/r/g/i\")),\"err\")", Num(1.0)),
        ("=INDEX(FILTERXML(X1,\"//i[last()]\"),1)", Num(7.5)),
        ("=IFERROR(ROWS(FILTERXML(X1,\"//i[last()]\")),\"err\")", Num(2.0)),
        ("=IFERROR(COLUMNS(FILTERXML(X1,\"//i[last()]\")),\"err\")", Num(1.0)),
        ("=INDEX(FILTERXML(X1,\"//i[\"),1)", Err(CellError::Value)),
        ("=IFERROR(ROWS(FILTERXML(X1,\"//i[\")),\"err\")", Text("err")),
        ("=IFERROR(COLUMNS(FILTERXML(X1,\"//i[\")),\"err\")", Text("err")),
        ("=INDEX(FILTERXML(\"<a><b>1</a>\",\"//b\"),1)", Err(CellError::Value)),
        ("=IFERROR(TYPE(INDEX(FILTERXML(\"<a><b>1</a>\",\"//b\"),1)),\"err\")", Num(16.0)),
        ("=INDEX(FILTERXML(\"<a>1</a><b>2</b>\",\"//a\"),1)", Err(CellError::Value)),
        ("=IFERROR(TYPE(INDEX(FILTERXML(\"<a>1</a><b>2</b>\",\"//a\"),1)),\"err\")", Num(16.0)),
        ("=INDEX(FILTERXML(\"hello\",\"//a\"),1)", Err(CellError::Value)),
        ("=IFERROR(TYPE(INDEX(FILTERXML(\"hello\",\"//a\"),1)),\"err\")", Num(16.0)),
        ("=INDEX(FILTERXML(\"<?xml version='1.0'?><a>5</a>\",\"/a\"),1)", Num(5.0)),
        ("=IFERROR(TYPE(INDEX(FILTERXML(\"<?xml version='1.0'?><a>5</a>\",\"/a\"),1)),\"err\")", Num(1.0)),
        ("=INDEX(FILTERXML(\"<a>&amp;&lt;</a>\",\"/a\"),1)", Text("&<")),
        ("=IFERROR(TYPE(INDEX(FILTERXML(\"<a>&amp;&lt;</a>\",\"/a\"),1)),\"err\")", Num(2.0)),
        ("=INDEX(FILTERXML(\"<a><![CDATA[1<2]]></a>\",\"/a\"),1)", Text("1<2")),
        ("=IFERROR(TYPE(INDEX(FILTERXML(\"<a><![CDATA[1<2]]></a>\",\"/a\"),1)),\"err\")", Num(2.0)),
        ("=INDEX(FILTERXML(\"<a xmlns='urn:x'><b>3</b></a>\",\"//b\"),1)", Num(3.0)),
        ("=IFERROR(TYPE(INDEX(FILTERXML(\"<a xmlns='urn:x'><b>3</b></a>\",\"//b\"),1)),\"err\")", Num(1.0)),
        ("=INDEX(FILTERXML(\"<a xmlns='urn:x'><b>3</b></a>\",\"//*[local-name()='b']\"),1)", Num(3.0)),
        ("=IFERROR(TYPE(INDEX(FILTERXML(\"<a xmlns='urn:x'><b>3</b></a>\",\"//*[local-name()='b']\"),1)),\"err\")", Num(1.0)),
        ("=INDEX(FILTERXML(\"<p:a xmlns:p='urn:x'><p:b>4</p:b></p:a>\",\"//p:b\"),1)", Num(4.0)),
        ("=IFERROR(TYPE(INDEX(FILTERXML(\"<p:a xmlns:p='urn:x'><p:b>4</p:b></p:a>\",\"//p:b\"),1)),\"err\")", Num(1.0)),
        ("=INDEX(FILTERXML(\"<a>0012</a>\",\"/a\"),1)", Num(12.0)),
        ("=IFERROR(TYPE(INDEX(FILTERXML(\"<a>0012</a>\",\"/a\"),1)),\"err\")", Num(1.0)),
        ("=INDEX(FILTERXML(\"<a>2025-01-05</a>\",\"/a\"),1)", Num(45662.0)),
        ("=IFERROR(TYPE(INDEX(FILTERXML(\"<a>2025-01-05</a>\",\"/a\"),1)),\"err\")", Num(1.0)),
        ("=INDEX(FILTERXML(\"<a>TRUE</a>\",\"/a\"),1)", Bool(true)),
        ("=IFERROR(TYPE(INDEX(FILTERXML(\"<a>TRUE</a>\",\"/a\"),1)),\"err\")", Num(4.0)),
        ("=INDEX(FILTERXML(\"<a>-1.5e3</a>\",\"/a\"),1)", Num(-1500.0)),
        ("=IFERROR(TYPE(INDEX(FILTERXML(\"<a>-1.5e3</a>\",\"/a\"),1)),\"err\")", Num(1.0)),
        ("=INDEX(FILTERXML(\"<a>   </a>\",\"/a\"),1)", Err(CellError::Value)),
        ("=IFERROR(TYPE(INDEX(FILTERXML(\"<a>   </a>\",\"/a\"),1)),\"err\")", Num(16.0)),
        ("=INDEX(FILTERXML(\"\",\"/a\"),1)", Err(CellError::Value)),
        ("=IFERROR(TYPE(INDEX(FILTERXML(\"\",\"/a\"),1)),\"err\")", Num(16.0)),
        ("=INDEX(FILTERXML(\"<a>1</a>\",\"\"),1)", Err(CellError::Value)),
        ("=IFERROR(TYPE(INDEX(FILTERXML(\"<a>1</a>\",\"\"),1)),\"err\")", Num(16.0)),
        ("=INDEX(FILTERXML(\"<!DOCTYPE a [<!ENTITY e 'x'>]><a>&e;</a>\",\"/a\"),1)", Err(CellError::Value)),
        ("=IFERROR(TYPE(INDEX(FILTERXML(\"<!DOCTYPE a [<!ENTITY e 'x'>]><a>&e;</a>\",\"/a\"),1)),\"err\")", Num(16.0)),
        ("=INDEX(FILTERXML(\"<a>t<b>u</b>v</a>\",\"/a\"),1)", Text("tv")),
        ("=IFERROR(TYPE(INDEX(FILTERXML(\"<a>t<b>u</b>v</a>\",\"/a\"),1)),\"err\")", Num(2.0)),
        ("=FILTERXML(5,\"/a\")", Err(CellError::Value)),
        ("=LEN(INDEX(FILTERXML(\"<a>\"&REPT(\"z\",40000)&\"</a>\",\"/a\"),1))", Err(CellError::Value)),
    ];
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval(f);
        let ok = match (want, &got) {
            (Num(n), Value::Number(g)) => (n - g).abs() <= 1e-12 * n.abs().max(1.0),
            (Bool(b), Value::Bool(g)) => b == g,
            (Err(e), Value::Error(g)) => e == g,
            (Text(t), _) => got == Value::text(*t),
            _ => false,
        };
        if !ok {
            bad.push(format!("{f}: got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
