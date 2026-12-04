//! REGEXTEST, REGEXEXTRACT and REGEXREPLACE measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic
//! probe workbook: pattern syntax (PCRE2), case-insensitive mode, arrays, replacements and long texts.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn t(s: &str) -> Value {
    Value::Text(s.into())
}

fn num(x: f64) -> Value {
    Value::Number(x)
}

/// Evaluates `formula` in B1 of a sheet holding E1:E10 = 1, 2, "3", TRUE, (blank), 4.5, -2, 0, "abc", 10
/// and G1:G10 = 2, 4, 4, 5, 7, 9, 10, 12, 15, 20.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    let e = [
        Some(num(1.0)),
        Some(num(2.0)),
        Some(t("3")),
        Some(Value::Bool(true)),
        None,
        Some(num(4.5)),
        Some(num(-2.0)),
        Some(num(0.0)),
        Some(t("abc")),
        Some(num(10.0)),
    ];
    let g = [2.0, 4.0, 4.0, 5.0, 7.0, 9.0, 10.0, 12.0, 15.0, 20.0];
    for (row, v) in e.into_iter().enumerate() {
        if let Some(v) = v {
            s.cells.set(CellRef::new(row as u32, 4), Cell::value(v));
        }
    }
    for (row, v) in g.into_iter().enumerate() {
        s.cells.set(CellRef::new(row as u32, 6), Cell::value(num(v)));
    }
    let at = CellRef::new(0, 1);
    s.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn same(got: &Value, want: &Value) -> bool {
    match (got, want) {
        (Value::Number(a), Value::Number(b)) => a == b || (a - b).abs() <= 1e-12 * b.abs().max(1e-300),
        _ => got == want,
    }
}

fn check(rows: &[(&str, Value)]) {
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval(f);
        if !same(&got, want) {
            bad.push(format!("{f}: got {got:?}, Excel {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}

#[test]
#[rustfmt::skip]
fn regex_functions_match_excel() {
    check(&[
        (r##"=REGEXTEST("abc","b")"##, Value::Bool(true)), // 1201rx B1
        (r##"=REGEXTEST("abc","^b")"##, Value::Bool(false)), // 1201rx B3
        (r##"=REGEXTEST("ABC","b")"##, Value::Bool(false)), // 1201rx B5
        (r##"=REGEXTEST("ABC","b",1)"##, Value::Bool(true)), // 1201rx B7
        (r##"=REGEXTEST("ABC","b",0)"##, Value::Bool(false)), // 1201rx B9
        (r##"=REGEXTEST("ABC","b",2)"##, Value::Error(CellError::Value)), // 1201rx B11
        (r##"=REGEXTEST("ABC","b",-1)"##, Value::Error(CellError::Value)), // 1201rx B13
        (r##"=REGEXTEST("ABC","b",TRUE)"##, Value::Bool(true)), // 1201rx B15
        (r##"=REGEXTEST("ABC","b","1")"##, Value::Bool(true)), // 1201rx B17
        (r##"=REGEXTEST("ABC","b",0.5)"##, Value::Bool(false)), // 1201rx B19
        (r##"=REGEXTEST(123,"^\d+$")"##, Value::Bool(true)), // 1201rx B21
        (r##"=REGEXTEST(1.5,"\.")"##, Value::Bool(true)), // 1201rx B23
        (r##"=REGEXTEST(TRUE,"TRUE")"##, Value::Bool(true)), // 1201rx B25
        (r##"=REGEXTEST(100000000000000000000,"E")"##, Value::Bool(true)), // 1201rx B27
        (r##"=REGEXTEST(0.1+0.2,"0000")"##, Value::Bool(false)), // 1201rx B29
        (r##"=REGEXTEST("","")"##, Value::Bool(true)), // 1201rx B31
        (r##"=REGEXTEST("","^$")"##, Value::Bool(true)), // 1201rx B33
        (r##"=REGEXTEST("a","")"##, Value::Bool(true)), // 1201rx B35
        (r##"=REGEXTEST(#N/A,"a")"##, Value::Error(CellError::NA)), // 1201rx B37
        (r##"=REGEXTEST("a",#DIV/0!)"##, Value::Error(CellError::Div0)), // 1201rx B39
        (r##"=REGEXTEST("a","(")"##, Value::Error(CellError::Value)), // 1201rx B41
        (r##"=REGEXTEST("a","[")"##, Value::Error(CellError::Value)), // 1201rx B43
        (r##"=REGEXTEST("a","a{2,1}")"##, Value::Error(CellError::Value)), // 1201rx B45
        (r##"=REGEXTEST("a","\")"##, Value::Error(CellError::Value)), // 1201rx B47
        (r##"=REGEXTEST("a","(?<n>a)\k<n>")"##, Value::Bool(false)), // 1201rx B49
        (r##"=REGEXTEST("aa","(?<n>a)\k<n>")"##, Value::Bool(true)), // 1201rx B51
        (r##"=REGEXTEST("aa","(a)\1")"##, Value::Bool(true)), // 1201rx B53
        (r##"=REGEXTEST("ab","a(?=b)")"##, Value::Bool(true)), // 1201rx B55
        (r##"=REGEXTEST("ab","(?<=a)b")"##, Value::Bool(true)), // 1201rx B57
        (r##"=REGEXTEST("ab","(?<!a)b")"##, Value::Bool(false)), // 1201rx B59
        (r##"=REGEXTEST("a+b","a\+b")"##, Value::Bool(true)), // 1201rx B61
        (r##"=REGEXTEST("Abc","(?i)abc")"##, Value::Bool(true)), // 1201rx B63
        (r##"=REGEXTEST("é","^\w$")"##, Value::Bool(true)), // 1201rx B65
        (r##"=REGEXTEST("é","^\p{L}$")"##, Value::Bool(true)), // 1201rx B67
        (r##"=REGEXTEST("日本","^\p{Han}+$")"##, Value::Bool(true)), // 1201rx B69
        (r##"=REGEXTEST("😀","^.$")"##, Value::Bool(true)), // 1201rx B71
        (r##"=REGEXTEST("a"&CHAR(10)&"b","^b")"##, Value::Bool(false)), // 1201rx B73
        (r##"=REGEXTEST("a"&CHAR(10)&"b","a.b")"##, Value::Bool(false)), // 1201rx B75
        (r##"=REGEXTEST("a"&CHAR(10)&"b","(?s)a.b")"##, Value::Bool(true)), // 1201rx B77
        (r##"=REGEXTEST("a"&CHAR(10)&"b","(?m)^b$")"##, Value::Bool(true)), // 1201rx B79
        (r##"=REGEXTEST("a b","\bb\b")"##, Value::Bool(true)), // 1201rx B81
        (r##"=REGEXTEST("aaa","^(a+)+$")"##, Value::Bool(true)), // 1201rx B83
        (r##"=REGEXTEST("abc","[[:alpha:]]+")"##, Value::Bool(true)), // 1201rx B85
        (r##"=REGEXTEST("x","\X")"##, Value::Bool(true)), // 1201rx B87
        (r##"=REGEXTEST("ab","a++b")"##, Value::Bool(true)), // 1201rx B89
        (r##"=REGEXTEST("ab","(?>a)b")"##, Value::Bool(true)), // 1201rx B91
        (r##"=REGEXTEST("ab","\Qa\E")"##, Value::Bool(true)), // 1201rx B93
        (r##"=REGEXTEST("1","\d",1)"##, Value::Bool(true)), // 1201rx B95
        (r##"=ARRAYTOTEXT(REGEXTEST({"a","B","c"},"b",1))"##, Value::Text(r##"FALSE, TRUE, FALSE"##.into())), // 1201rx B97
        (r##"=ARRAYTOTEXT(REGEXTEST("abc",{"a","x"}))"##, Value::Text(r##"TRUE, FALSE"##.into())), // 1201rx B99
        (r##"=ARRAYTOTEXT(REGEXTEST("ABC","b",{0,1}))"##, Value::Text(r##"FALSE, TRUE"##.into())), // 1201rx B101
        (r##"=REGEXTEST(REPT("a",40000),"a$")"##, Value::Error(CellError::Value)), // 1201rx B103
        (r##"=REGEXTEST("ab","a\Kb")"##, Value::Bool(true)), // 1201rx B105
        (r##"=REGEXTEST("ac","a\Cc")"##, Value::Error(CellError::Value)), // 1201rx B107
        (r##"=REGEXTEST("abc","(?R)?")"##, Value::Error(CellError::Value)), // 1201rx B109
        (r##"=REGEXEXTRACT("abc123def456","\d+")"##, Value::Text(r##"123"##.into())), // 1201rx B111
        (r##"=ARRAYTOTEXT(REGEXEXTRACT("abc123def456","\d+",1))"##, Value::Text(r##"123, 456"##.into())), // 1201rx B113
        (r##"=REGEXEXTRACT("abc123def456","\d+",0)"##, Value::Text(r##"123"##.into())), // 1201rx B115
        (r##"=ARRAYTOTEXT(REGEXEXTRACT("a1b2","([a-z])(\d)",2))"##, Value::Text(r##"a, 1"##.into())), // 1201rx B117
        (r##"=ARRAYTOTEXT(REGEXEXTRACT("a1b2","([a-z])(\d)",1))"##, Value::Text(r##"a1, b2"##.into())), // 1201rx B119
        (r##"=REGEXEXTRACT("abc","\d")"##, Value::Error(CellError::NA)), // 1201rx B121
        (r##"=ARRAYTOTEXT(REGEXEXTRACT("abc","\d",1))"##, Value::Error(CellError::NA)), // 1201rx B123
        (r##"=ARRAYTOTEXT(REGEXEXTRACT("abc","\d",2))"##, Value::Error(CellError::Value)), // 1201rx B125
        (r##"=ARRAYTOTEXT(REGEXEXTRACT("abc","(x)?b",2))"##, Value::Text(r##"#N/A"##.into())), // 1201rx B127
        (r##"=ARRAYTOTEXT(REGEXEXTRACT("abc","(b)(x)?",2))"##, Value::Text(r##"b, #N/A"##.into())), // 1201rx B129
        (r##"=REGEXEXTRACT("abc","b",3)"##, Value::Error(CellError::Value)), // 1201rx B131
        (r##"=REGEXEXTRACT("abc","b",-1)"##, Value::Error(CellError::Value)), // 1201rx B133
        (r##"=REGEXEXTRACT("abc","b",1.9)"##, Value::Text(r##"b"##.into())), // 1201rx B135
        (r##"=REGEXEXTRACT("abc","b",TRUE)"##, Value::Text(r##"b"##.into())), // 1201rx B137
        (r##"=REGEXEXTRACT("abc","b","2")"##, Value::Error(CellError::Value)), // 1201rx B139
        (r##"=REGEXEXTRACT("ABC","b",0,1)"##, Value::Text(r##"B"##.into())), // 1201rx B141
        (r##"=REGEXEXTRACT("ABC","b",0,0)"##, Value::Error(CellError::NA)), // 1201rx B143
        (r##"=REGEXEXTRACT("ABC","b",0,2)"##, Value::Error(CellError::Value)), // 1201rx B145
        (r##"=ROWS(REGEXEXTRACT("a1b2c3","\d",1))"##, Value::Number(1.0)), // 1201rx B151
        (r##"=COLUMNS(REGEXEXTRACT("a1b2c3","\d",1))"##, Value::Number(3.0)), // 1201rx B153
        (r##"=ROWS(REGEXEXTRACT("a1b2","([a-z])(\d)",2))"##, Value::Number(1.0)), // 1201rx B155
        (r##"=COLUMNS(REGEXEXTRACT("a1b2","([a-z])(\d)",2))"##, Value::Number(2.0)), // 1201rx B157
        (r##"=REGEXEXTRACT(12345,"3.")"##, Value::Text(r##"34"##.into())), // 1201rx B159
        (r##"=ISTEXT(REGEXEXTRACT(12345,"3."))"##, Value::Bool(true)), // 1201rx B161
        (r##"=REGEXEXTRACT("x","(")"##, Value::Error(CellError::Value)), // 1201rx B163
        (r##"=REGEXEXTRACT("😀x","^.")"##, Value::Text(r##"😀"##.into())), // 1201rx B167
        (r##"=LEN(REGEXEXTRACT("😀x","^."))"##, Value::Number(2.0)), // 1201rx B169
        (r##"=ARRAYTOTEXT(REGEXEXTRACT("2024-01-15","(?<y>\d+)-(?<m>\d+)",2))"##, Value::Text(r##"2024, 01"##.into())), // 1201rx B171
        (r##"=REGEXEXTRACT("abc","(?<=a)\w")"##, Value::Text(r##"b"##.into())), // 1201rx B173
        (r##"=REGEXEXTRACT("a"&CHAR(10)&"b","b$")"##, Value::Text(r##"b"##.into())), // 1201rx B175
        (r##"=REGEXEXTRACT("abc","\Kc")"##, Value::Text(r##"c"##.into())), // 1201rx B177
        (r##"=REGEXEXTRACT("abab","(ab)+")"##, Value::Text(r##"abab"##.into())), // 1201rx B179
        (r##"=REGEXREPLACE("a1b2c3","\d","#")"##, Value::Text(r##"a#b#c#"##.into())), // 1201rx B181
        (r##"=REGEXREPLACE("a1b2c3","\d","#",0)"##, Value::Text(r##"a#b#c#"##.into())), // 1201rx B183
        (r##"=REGEXREPLACE("a1b2c3","\d","#",1)"##, Value::Text(r##"a#b2c3"##.into())), // 1201rx B185
        (r##"=REGEXREPLACE("a1b2c3","\d","#",2)"##, Value::Text(r##"a1b#c3"##.into())), // 1201rx B187
        (r##"=REGEXREPLACE("a1b2c3","\d","#",4)"##, Value::Text(r##"a1b2c3"##.into())), // 1201rx B189
        (r##"=REGEXREPLACE("a1b2c3","\d","#",-1)"##, Value::Text(r##"a1b2c#"##.into())), // 1201rx B191
        (r##"=REGEXREPLACE("a1b2c3","\d","#",-3)"##, Value::Text(r##"a#b2c3"##.into())), // 1201rx B193
        (r##"=REGEXREPLACE("a1b2c3","\d","#",-4)"##, Value::Text(r##"a1b2c3"##.into())), // 1201rx B195
        (r##"=REGEXREPLACE("a1b2c3","\d","#",1.7)"##, Value::Text(r##"a#b2c3"##.into())), // 1201rx B197
        (r##"=REGEXREPLACE("a1b2c3","\d","#",TRUE)"##, Value::Text(r##"a#b2c3"##.into())), // 1201rx B199
        (r##"=REGEXREPLACE("John Smith","(\w+) (\w+)","$2, $1")"##, Value::Text(r##"Smith, John"##.into())), // 1201rx B201
        (r##"=REGEXREPLACE("John Smith","(\w+) (\w+)","${2}x")"##, Value::Text(r##"Smithx"##.into())), // 1201rx B203
        (r##"=REGEXREPLACE("John Smith","(?<f>\w+) (?<l>\w+)","${l}")"##, Value::Text(r##"Smith"##.into())), // 1201rx B205
        (r##"=REGEXREPLACE("abc","b","$0$0")"##, Value::Text(r##"abbc"##.into())), // 1201rx B207
        (r##"=REGEXREPLACE("abc","b","$&")"##, Value::Text(r##"abc"##.into())), // 1201rx B209
        (r##"=REGEXREPLACE("abc","b","$$")"##, Value::Text(r##"a$c"##.into())), // 1201rx B211
        (r##"=REGEXREPLACE("abc","b","$9")"##, Value::Error(CellError::Value)), // 1201rx B213
        (r##"=REGEXREPLACE("abc","b","\1")"##, Value::Error(CellError::Value)), // 1201rx B215
        (r##"=REGEXREPLACE("abc","(b)","\1\1")"##, Value::Text(r##"abbc"##.into())), // 1201rx B217
        (r##"=REGEXREPLACE("abc","b","$")"##, Value::Error(CellError::Value)), // 1201rx B219
        (r##"=REGEXREPLACE("abc","b","${")"##, Value::Error(CellError::Value)), // 1201rx B221
        (r##"=REGEXREPLACE("abc","(b)","$10")"##, Value::Error(CellError::Value)), // 1201rx B223
        (r##"=REGEXREPLACE("abc","(b)","${1}0")"##, Value::Text(r##"ab0c"##.into())), // 1201rx B225
        (r##"=REGEXREPLACE("abc","","-")"##, Value::Text(r##"-a-b-c-"##.into())), // 1201rx B227
        (r##"=REGEXREPLACE("abc","x*","-")"##, Value::Text(r##"-a-b-c-"##.into())), // 1201rx B229
        (r##"=REGEXREPLACE("ABC","b","x",0,1)"##, Value::Text(r##"AxC"##.into())), // 1201rx B231
        (r##"=REGEXREPLACE("ABC","b","x",0,0)"##, Value::Text(r##"ABC"##.into())), // 1201rx B233
        (r##"=REGEXREPLACE("ABC","b","x",0,2)"##, Value::Error(CellError::Value)), // 1201rx B235
        (r##"=REGEXREPLACE(12345,"3","x")"##, Value::Text(r##"12x45"##.into())), // 1201rx B237
        (r##"=ISTEXT(REGEXREPLACE(12345,"9","x"))"##, Value::Bool(true)), // 1201rx B239
        (r##"=REGEXREPLACE(TRUE,"T","t")"##, Value::Text(r##"tRUE"##.into())), // 1201rx B241
        (r##"=REGEXREPLACE("abc","(","x")"##, Value::Error(CellError::Value)), // 1201rx B243
        (r##"=REGEXREPLACE("abc","b",123)"##, Value::Text(r##"a123c"##.into())), // 1201rx B245
        (r##"=REGEXREPLACE("abc","b",TRUE)"##, Value::Text(r##"aTRUEc"##.into())), // 1201rx B247
        (r##"=REGEXREPLACE("abc","b",#N/A)"##, Value::Error(CellError::NA)), // 1201rx B249
        (r##"=ARRAYTOTEXT(REGEXREPLACE({"a1","b2"},"\d","#"))"##, Value::Text(r##"a#, b#"##.into())), // 1201rx B251
        (r##"=ARRAYTOTEXT(REGEXREPLACE("a1",{"a","1"},"#"))"##, Value::Text(r##"#1, a#"##.into())), // 1201rx B253
        (r##"=REGEXREPLACE("aaa","a","b",{1,3})"##, Value::Text(r##"baa"##.into())), // 1201rx B255
        (r##"=REGEXREPLACE("hello world","\b(\w)","\u$1")"##, Value::Text(r##"Hello World"##.into())), // 1201rx B261
        (r##"=REGEXREPLACE("hello world","(\w+)","\U$1")"##, Value::Text(r##"HELLO WORLD"##.into())), // 1201rx B263
        (r##"=REGEXREPLACE("Hello","(?i)h","J")"##, Value::Text(r##"Jello"##.into())), // 1201rx B265
        (r##"=REGEXREPLACE("😀😀","😀","x",2)"##, Value::Text(r##"😀x"##.into())), // 1201rx B267
        (r##"=REGEXREPLACE("ab","(?<=a)","-")"##, Value::Text(r##"a-b"##.into())), // 1201rx B269
        (r##"=LEN(REGEXREPLACE(REPT("a",32767),"a","bb"))"##, Value::Number(65534.0)), // 1201rx B271
        (r##"=REGEXREPLACE("a.b.c","\.","",-1)"##, Value::Text(r##"a.bc"##.into())), // 1201rx B273
        (r##"=REGEXREPLACE("abc","[","x")"##, Value::Error(CellError::Value)), // 1201rx B275
        (r##"=REGEXREPLACE("abc","b","x",0,-1)"##, Value::Error(CellError::Value)), // 1201rx B277
        (r##"=REGEXREPLACE("abc","b","x",,1)"##, Value::Text(r##"axc"##.into())), // 1201rx B279
    ]);
}
