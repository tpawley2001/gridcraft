//! Text order and equality follow Excel's collation (hyphens/apostrophes only break ties, ß = ss, æ = ae,
//! accents after the base letter). Every expected value was measured in Microsoft 365 Excel.

use gridcraft_core::{CellRef, Value};
use gridcraft_engine::Session;
use serde_json::json;

#[allow(dead_code)]
enum E {
    T(&'static str),
    B(bool),
    N(f64),
    Err(&'static str),
}

fn eval(s: &mut Session, formula: &str) -> Value {
    s.execute("cell.set", json!({"cell": "C1", "input": formula})).unwrap();
    s.doc().unwrap().wb.active().unwrap().value(CellRef::parse("C1").unwrap())
}

fn check(s: &mut Session, rows: &[(&str, E)]) {
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval(s, f);
        let ok = match (want, &got) {
            (E::T(t), Value::Text(g)) => **g == **t,
            (E::B(b), Value::Bool(g)) => g == b,
            (E::N(n), Value::Number(g)) => (g - n).abs() <= 1e-12 * n.abs().max(1.0),
            (E::Err(e), Value::Error(g)) => g.to_string() == *e,
            _ => false,
        };
        if !ok {
            bad.push(format!("{f} -> {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}

#[test]
fn sort_sortby_compare_and_match_follow_excel_collation() {
    let mut s = Session::new();
    s.new_workbook();
    check(
        &mut s,
        &[
            (r##"=TEXTJOIN("|",FALSE,SORT({"b";"a-c";"ab";"ac"}))"##, E::T(r##"ab|ac|a-c|b"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"b";"a-c";"ab";"ac"},1,-1))"##, E::T(r##"b|a-c|ac|ab"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"é";"e";"Z";"f";"E"}))"##, E::T(r##"e|E|é|f|Z"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"é";"e";"Z";"f";"E"},1,-1))"##, E::T(r##"Z|f|é|e|E"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"!x";"1";"a";"_x";"-x";" x";"'x";"~x";"#x";"x"}))"##, E::T(r##" x|!x|#x|_x|~x|1|a|x|'x|-x"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"!x";"1";"a";"_x";"-x";" x";"'x";"~x";"#x";"x"},1,-1))"##, E::T(r##"-x|'x|x|a|1|~x|_x|#x|!x| x"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"co-op";"coop";"co op";"cop";"co'op";"Coop"}))"##, E::T(r##"co op|coop|Coop|co'op|co-op|cop"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"co-op";"coop";"co op";"cop";"co'op";"Coop"},1,-1))"##, E::T(r##"cop|co-op|co'op|coop|Coop|co op"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"ß";"ss";"st";"sr"}))"##, E::T(r##"sr|ß|ss|st"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"ß";"ss";"st";"sr"},1,-1))"##, E::T(r##"st|ß|ss|sr"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"æ";"ae";"af";"ad"}))"##, E::T(r##"ad|æ|ae|af"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"æ";"ae";"af";"ad"},1,-1))"##, E::T(r##"af|æ|ae|ad"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"10";"9";"1a";"a1";"-1";"1-"}))"##, E::T(r##"1-|-1|10|1a|9|a1"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"10";"9";"1a";"a1";"-1";"1-"},1,-1))"##, E::T(r##"a1|9|1a|10|-1|1-"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"résumé";"resume";"Resume";"rèsume"}))"##, E::T(r##"resume|Resume|résumé|rèsume"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"résumé";"resume";"Resume";"rèsume"},1,-1))"##, E::T(r##"rèsume|résumé|resume|Resume"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"Ä";"A";"B";"Á";"Å";"a"}))"##, E::T(r##"A|a|Á|Ä|Å|B"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"Ä";"A";"B";"Á";"Å";"a"},1,-1))"##, E::T(r##"B|Å|Ä|Á|A|a"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"a–b";"ab";"a—b";"ac";"a-b"}))"##, E::T(r##"ab|a-b|a–b|a—b|ac"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"a–b";"ab";"a—b";"ac";"a-b"},1,-1))"##, E::T(r##"ac|a—b|a–b|a-b|ab"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"-";"!";"a";"";"'"}))"##, E::T(r##"|'|-|!|a"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"-";"!";"a";"";"'"},1,-1))"##, E::T(r##"a|!|-|'|"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"x-1";"x1";"x-2";"x2";"x10"}))"##, E::T(r##"x1|x-1|x10|x2|x-2"##)),
            (r##"=TEXTJOIN("|",FALSE,SORT({"x-1";"x1";"x-2";"x2";"x10"},1,-1))"##, E::T(r##"x-2|x2|x10|x-1|x1"##)),
            (r##"=TEXTJOIN("|",FALSE,SORTBY({1;2;3;4},{"b";"a-c";"ab";"ac"},1))"##, E::T(r##"3|4|2|1"##)),
            (r##"="a-c"<"ab""##, E::B(false)),
            (r##"="a-c"="ab""##, E::B(false)),
            (r##"="a-c"<"ac""##, E::B(false)),
            (r##"="a-c"="ac""##, E::B(false)),
            (r##"="é"<"e""##, E::B(false)),
            (r##"="é"="e""##, E::B(false)),
            (r##"="é"<"f""##, E::B(true)),
            (r##"="é"="f""##, E::B(false)),
            (r##"="-x"<"!x""##, E::B(false)),
            (r##"="-x"="!x""##, E::B(false)),
            (r##"="1"<"!x""##, E::B(false)),
            (r##"="1"="!x""##, E::B(false)),
            (r##"="co-op"<"coop""##, E::B(false)),
            (r##"="co-op"="coop""##, E::B(false)),
            (r##"="ß"<"ss""##, E::B(false)),
            (r##"="ß"="ss""##, E::B(true)),
            (r##"="æ"<"ae""##, E::B(false)),
            (r##"="æ"="ae""##, E::B(true)),
            (r##"="a"<"A""##, E::B(false)),
            (r##"="a"="A""##, E::B(true)),
            (r##"="_x"<"a""##, E::B(true)),
            (r##"="_x"="a""##, E::B(false)),
            (r##"="x10"<"x2""##, E::B(true)),
            (r##"="x10"="x2""##, E::B(false)),
            (r##"=MATCH("ac",{"ab";"a-c";"b"},1)"##, E::N(1.0)),
            (r##"=MATCH("ac",{"ab";"a-c";"b"},0)"##, E::Err(r##"#N/A"##)),
            (r##"=XMATCH("ac",{"ab";"a-c";"b"},0)"##, E::Err(r##"#N/A"##)),
            (r##"=TEXTJOIN("|",FALSE,MAX(IF({"a-c";"ab"}>"ab",1,0)))"##, E::T(r##"1"##)),
        ],
    );
}
