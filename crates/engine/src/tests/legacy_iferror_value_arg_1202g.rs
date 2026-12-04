//! Legacy (pre-dynamic-array) formulas with IFERROR/IFNA over ranges and arrays, as Excel calculates them.
//! Measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic workbook whose formulas carry no
//! dynamic-array metadata, so Excel reads every formula as legacy Excel would. Data: E1:E10 = 3,5,5,8,1,9,5,2,8,4;
//! K1:K80 = 10,20,..,800; H40:H42 and H200:H202 = 1,#N/A,3; M40:M42 and M200:M202 = -1,0,2; E200:E209 as E1:E10.
//! The same formulas sit before the data rows, on a data row (row 201) and after them, so implicit intersection
//! (or its failure, #VALUE!) shows in the result. The file is written, its dynamic-array markers stripped, read back
//! as a legacy file and recalculated.

use std::io::{Read, Write};

use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

#[rustfmt::skip]
const DATA: &[(u32, u32, f64)] = &[
    (0, 4, 3.0), // E1
    (0, 10, 10.0), // K1
    (1, 4, 5.0), // E2
    (1, 10, 20.0), // K2
    (2, 4, 5.0), // E3
    (2, 10, 30.0), // K3
    (3, 4, 8.0), // E4
    (3, 10, 40.0), // K4
    (4, 4, 1.0), // E5
    (4, 10, 50.0), // K5
    (5, 4, 9.0), // E6
    (5, 10, 60.0), // K6
    (6, 4, 5.0), // E7
    (6, 10, 70.0), // K7
    (7, 4, 2.0), // E8
    (7, 10, 80.0), // K8
    (8, 4, 8.0), // E9
    (8, 10, 90.0), // K9
    (9, 4, 4.0), // E10
    (9, 10, 100.0), // K10
    (10, 10, 110.0), // K11
    (11, 10, 120.0), // K12
    (12, 10, 130.0), // K13
    (13, 10, 140.0), // K14
    (14, 10, 150.0), // K15
    (15, 10, 160.0), // K16
    (16, 10, 170.0), // K17
    (17, 10, 180.0), // K18
    (18, 10, 190.0), // K19
    (19, 10, 200.0), // K20
    (20, 10, 210.0), // K21
    (21, 10, 220.0), // K22
    (22, 10, 230.0), // K23
    (23, 10, 240.0), // K24
    (24, 10, 250.0), // K25
    (25, 10, 260.0), // K26
    (26, 10, 270.0), // K27
    (27, 10, 280.0), // K28
    (28, 10, 290.0), // K29
    (29, 10, 300.0), // K30
    (30, 10, 310.0), // K31
    (31, 10, 320.0), // K32
    (32, 10, 330.0), // K33
    (33, 10, 340.0), // K34
    (34, 10, 350.0), // K35
    (35, 10, 360.0), // K36
    (36, 10, 370.0), // K37
    (37, 10, 380.0), // K38
    (38, 10, 390.0), // K39
    (39, 7, 1.0), // H40
    (39, 10, 400.0), // K40
    (39, 12, -1.0), // M40
    (40, 10, 410.0), // K41
    (40, 12, 0.0), // M41
    (41, 7, 3.0), // H42
    (41, 10, 420.0), // K42
    (41, 12, 2.0), // M42
    (42, 10, 430.0), // K43
    (43, 10, 440.0), // K44
    (44, 10, 450.0), // K45
    (45, 10, 460.0), // K46
    (46, 10, 470.0), // K47
    (47, 10, 480.0), // K48
    (48, 10, 490.0), // K49
    (49, 10, 500.0), // K50
    (50, 10, 510.0), // K51
    (51, 10, 520.0), // K52
    (52, 10, 530.0), // K53
    (53, 10, 540.0), // K54
    (54, 10, 550.0), // K55
    (55, 10, 560.0), // K56
    (56, 10, 570.0), // K57
    (57, 10, 580.0), // K58
    (58, 10, 590.0), // K59
    (59, 10, 600.0), // K60
    (60, 10, 610.0), // K61
    (61, 10, 620.0), // K62
    (62, 10, 630.0), // K63
    (63, 10, 640.0), // K64
    (64, 10, 650.0), // K65
    (65, 10, 660.0), // K66
    (66, 10, 670.0), // K67
    (67, 10, 680.0), // K68
    (68, 10, 690.0), // K69
    (69, 10, 700.0), // K70
    (70, 10, 710.0), // K71
    (71, 10, 720.0), // K72
    (72, 10, 730.0), // K73
    (73, 10, 740.0), // K74
    (74, 10, 750.0), // K75
    (75, 10, 760.0), // K76
    (76, 10, 770.0), // K77
    (77, 10, 780.0), // K78
    (78, 10, 790.0), // K79
    (79, 10, 800.0), // K80
    (199, 4, 3.0), // E200
    (199, 7, 1.0), // H200
    (199, 12, -1.0), // M200
    (200, 4, 5.0), // E201
    (200, 12, 0.0), // M201
    (201, 4, 5.0), // E202
    (201, 7, 3.0), // H202
    (201, 12, 2.0), // M202
    (202, 4, 8.0), // E203
    (203, 4, 1.0), // E204
    (204, 4, 9.0), // E205
    (205, 4, 5.0), // E206
    (206, 4, 2.0), // E207
    (207, 4, 8.0), // E208
    (208, 4, 4.0), // E209
];

enum Want {
    N(f64),
    T(&'static str),
    B(bool),
    E(CellError),
}

/// (address, row, column, formula, Excel's value). Error-producing data cells (=NA()) are formulas too.
#[rustfmt::skip]
fn formulas() -> Vec<(&'static str, u32, u32, &'static str, Want)> {
    vec![
    ("B1", 0, 1, r##"SUM(IFERROR(1/M200:M202,10))"##, Want::N(10.0)),
    ("R1", 0, 17, r##"SUM(IFNA({1,#N/A,3},10))"##, Want::N(1.0)),
    ("B2", 1, 1, r##"SUM(IFERROR(1/(M200:M202),10))"##, Want::N(10.0)),
    ("R2", 1, 17, r##"SUM(IFNA({1,#N/A,3},{10,20,30}))"##, Want::N(1.0)),
    ("B3", 2, 1, r##"SUM(IFERROR(1/(M200:M202-5),10))"##, Want::N(10.0)),
    ("R3", 2, 17, r##"SUM(IFNA(H40:H42,10))"##, Want::E(CellError::Value)),
    ("B4", 3, 1, r##"SUM(IFERROR(1/(M200:M202-5),0))"##, Want::N(0.0)),
    ("D4", 3, 3, r##"SUM(IFERROR(1/M40:M42,10))"##, Want::N(10.0)),
    ("R4", 3, 17, r##"SUM(IFNA(K1:K80,10))"##, Want::N(40.0)),
    ("B5", 4, 1, r##"SUM(IFERROR(H200:H202,0))"##, Want::N(0.0)),
    ("D5", 4, 3, r##"SUM(IFERROR(1/(E1:E10-5),0))"##, Want::N(-0.25)),
    ("R5", 4, 17, r##"SUM(IFERROR({1,#DIV/0!,3},10))"##, Want::N(1.0)),
    ("B6", 5, 1, r##"SUM(IFNA(H200:H202,10))"##, Want::E(CellError::Value)),
    ("R6", 5, 17, r##"SUM(IFERROR(1/{1,0,2},10))"##, Want::N(1.0)),
    ("B7", 6, 1, r##"SUM(M200:M202*2)"##, Want::E(CellError::Value)),
    ("R7", 6, 17, r##"SUM(IFERROR(1/M40:M42,10))"##, Want::N(10.0)),
    ("B8", 7, 1, r##"SUM(M200:M202+0)"##, Want::E(CellError::Value)),
    ("R8", 7, 17, r##"SUM(IFERROR(K1:K80,0))"##, Want::N(80.0)),
    ("B9", 8, 1, r##"SUM(IF(M200:M202>0,1,0))"##, Want::E(CellError::Value)),
    ("R9", 8, 17, r##"SUM(IF({1,2,3}>1,1,0))"##, Want::N(2.0)),
    ("B10", 9, 1, r##"SUM(IFERROR(1/(E200:E209-5),0))"##, Want::N(0.0)),
    ("R10", 9, 17, r##"SUM(IF({TRUE,FALSE,TRUE},{1,2,3},0))"##, Want::N(4.0)),
    ("B11", 10, 1, r##"SUM(IFERROR(1/(E200:E209-5),10))"##, Want::N(10.0)),
    ("R11", 10, 17, r##"SUM(IF(TRUE,{1,2,3}))"##, Want::N(6.0)),
    ("B12", 11, 1, r##"SUMPRODUCT(1/(M200:M202+5))"##, Want::N(0.5928571428571429)),
    ("R12", 11, 17, r##"SUM(IF(H40:H42>1,1,0))"##, Want::E(CellError::Value)),
    ("B13", 12, 1, r##"SUM(ABS(M200:M202))"##, Want::E(CellError::Value)),
    ("R13", 12, 17, r##"SUM(IF(K1:K80>100,1,0))"##, Want::N(1.0)),
    ("B14", 13, 1, r##"MAX(IFERROR(1/M200:M202,10))"##, Want::N(10.0)),
    ("R14", 13, 17, r##"SUM(IF(TRUE,K1:K80))"##, Want::N(32400.0)),
    ("B15", 14, 1, r##"AVERAGE(M200:M202*1)"##, Want::E(CellError::Value)),
    ("R15", 14, 17, r##"SUM(IF(TRUE,{1,2,3},0)*1)"##, Want::N(1.0)),
    ("B16", 15, 1, r##"SUM(IFERROR(M200:M202,0))"##, Want::N(0.0)),
    ("R16", 15, 17, r##"SUM(IFS({TRUE,FALSE},{1,2},TRUE,5))"##, Want::N(6.0)),
    ("B17", 16, 1, r##"SUM(-M200:M202)"##, Want::E(CellError::Value)),
    ("R17", 16, 17, r##"SUM(CHOOSE(1,{1,2,3}))"##, Want::N(6.0)),
    ("B18", 17, 1, r##"SUM((M200:M202))"##, Want::N(1.0)),
    ("R18", 17, 17, r##"SUM(CHOOSE({1,2},10,20))"##, Want::N(30.0)),
    ("B19", 18, 1, r##"COUNT(IFERROR(1/M200:M202,"x"))"##, Want::N(0.0)),
    ("R19", 18, 17, r##"SUM(CHOOSE(1,K1:K80))"##, Want::N(32400.0)),
    ("B20", 19, 1, r##"SUM(IFERROR(1/M200:M202,0))"##, Want::N(0.0)),
    ("R20", 19, 17, r##"SUM(SWITCH(1,1,{1,2,3},0))"##, Want::N(6.0)),
    ("R21", 20, 17, r##"SUM(TEXT({1,2},"0")+0)"##, Want::N(3.0)),
    ("R22", 21, 17, r##"SUM(ABS({-1,-2}))"##, Want::N(3.0)),
    ("R23", 22, 17, r##"SUM(ABS(M40:M42))"##, Want::E(CellError::Value)),
    ("R24", 23, 17, r##"SUM(ROUND({1.4,2.6},0))"##, Want::N(4.0)),
    ("R25", 24, 17, r##"SUM(LEN({"a","bb"}))"##, Want::N(3.0)),
    ("R26", 25, 17, r##"SUM(LEN(K1:K80))"##, Want::N(3.0)),
    ("R27", 26, 17, r##"SUM(--(K1:K80>100))"##, Want::N(1.0)),
    ("R28", 27, 17, r##"MAX(IFNA({1,#N/A,3},10))"##, Want::N(1.0)),
    ("R29", 28, 17, r##"MIN(IF({1,2,3}>1,{1,2,3}))"##, Want::N(2.0)),
    ("R30", 29, 17, r##"COUNT(IFERROR(1/{1,0,2},"x"))"##, Want::N(1.0)),
    ("R31", 30, 17, r##"AVERAGE(IFNA({1,#N/A,3},10))"##, Want::N(1.0)),
    ("R32", 31, 17, r##"COUNTA(IFNA({1,#N/A,3},10))"##, Want::N(1.0)),
    ("R33", 32, 17, r##"SUMPRODUCT(IFNA({1,#N/A,3},10))"##, Want::N(14.0)),
    ("R34", 33, 17, r##"SUMPRODUCT(IFERROR(1/M40:M42,10))"##, Want::N(10.0)),
    ("R35", 34, 17, r##"ROWS(IFNA({1;2;3},0))"##, Want::N(3.0)),
    ("R36", 35, 17, r##"COLUMNS(IF(TRUE,{1,2,3}))"##, Want::N(3.0)),
    ("R37", 36, 17, r##"INDEX(IFNA({1,#N/A,3},10),3)"##, Want::N(3.0)),
    ("R38", 37, 17, r##"INDEX(IF(TRUE,{1,2,3}),3)"##, Want::N(3.0)),
    ("R39", 38, 17, r##"SUM(INDEX(IFNA({1,#N/A,3},10),0))"##, Want::N(14.0)),
    ("R40", 39, 17, r##"MAX(LARGE(K1:K80,{1,2}))"##, Want::N(800.0)),
    ("D41", 40, 3, r##"SUM(IFERROR(1/M40:M42,10))"##, Want::N(10.0)),
    ("H41", 40, 7, r##"NA()"##, Want::E(CellError::NA)),
    ("R41", 40, 17, r##"SUM(SMALL({5,1,3},{1,2}))"##, Want::N(4.0)),
    ("R42", 41, 17, r##"SUM(LARGE(IFNA({1,#N/A,3},10),{1,2}))"##, Want::E(CellError::Num)),
    ("R43", 42, 17, r##"IFNA({1,#N/A,3},10)"##, Want::N(1.0)),
    ("R44", 43, 17, r##"IFERROR(1/{0,1},7)"##, Want::N(7.0)),
    ("R45", 44, 17, r##"SUM(N(IFNA({1,#N/A,3},10)))"##, Want::N(1.0)),
    ("R46", 45, 17, r##"CONCAT(IFNA({"a",#N/A},"z"))"##, Want::T(r##"a"##)),
    ("R47", 46, 17, r##"TEXTJOIN(",",TRUE,IF({1,2,3}>1,"y","n"))"##, Want::T(r##"n,y,y"##)),
    ("R48", 47, 17, r##"AND(IF({1,2,3}>1,TRUE,FALSE))"##, Want::B(false)),
    ("R49", 48, 17, r##"OR(IFNA({FALSE,#N/A},TRUE))"##, Want::B(false)),
    ("R50", 49, 17, r##"FACTDOUBLE(FALSE)"##, Want::E(CellError::Value)),
    ("R51", 50, 17, r##"FACTDOUBLE("TRUE")"##, Want::E(CellError::Value)),
    ("R52", 51, 17, r##"FACTDOUBLE("")"##, Want::E(CellError::Value)),
    ("R53", 52, 17, r##"FACT(TRUE)"##, Want::N(1.0)),
    ("R54", 53, 17, r##"FACTDOUBLE({5,6})"##, Want::N(15.0)),
    ("R55", 54, 17, r##"SUM(FACTDOUBLE({5,6}))"##, Want::N(63.0)),
    ("B113", 112, 1, r##"SUM(IFERROR(1/(E1:E10-5),0))"##, Want::N(0.0)),
    ("H201", 200, 7, r##"NA()"##, Want::E(CellError::NA)),
    ("O201", 200, 14, r##"SUM(IFERROR(1/M200:M202,10))"##, Want::N(10.0)),
    ("P201", 200, 15, r##"SUM(IFERROR(1/(M200:M202),10))"##, Want::N(10.0)),
    ("Q201", 200, 16, r##"SUM(IFERROR(1/(M200:M202-5),10))"##, Want::N(-0.2)),
    ("R201", 200, 17, r##"SUM(IFERROR(1/(M200:M202-5),0))"##, Want::N(-0.2)),
    ("S201", 200, 18, r##"SUM(IFERROR(H200:H202,0))"##, Want::N(0.0)),
    ("T201", 200, 19, r##"SUM(IFNA(H200:H202,10))"##, Want::N(10.0)),
    ("U201", 200, 20, r##"SUM(M200:M202*2)"##, Want::N(0.0)),
    ("V201", 200, 21, r##"SUM(M200:M202+0)"##, Want::N(0.0)),
    ("W201", 200, 22, r##"SUM(IF(M200:M202>0,1,0))"##, Want::N(0.0)),
    ("X201", 200, 23, r##"SUM(IFERROR(1/(E200:E209-5),0))"##, Want::N(0.0)),
    ("Y201", 200, 24, r##"SUM(IFERROR(1/(E200:E209-5),10))"##, Want::N(10.0)),
    ("Z201", 200, 25, r##"SUMPRODUCT(1/(M200:M202+5))"##, Want::N(0.5928571428571429)),
    ("AA201", 200, 26, r##"SUM(ABS(M200:M202))"##, Want::N(0.0)),
    ("AB201", 200, 27, r##"MAX(IFERROR(1/M200:M202,10))"##, Want::N(10.0)),
    ("AC201", 200, 28, r##"AVERAGE(M200:M202*1)"##, Want::N(0.0)),
    ("AD201", 200, 29, r##"SUM(IFERROR(M200:M202,0))"##, Want::N(0.0)),
    ("AE201", 200, 30, r##"SUM(-M200:M202)"##, Want::N(0.0)),
    ("AF201", 200, 31, r##"SUM((M200:M202))"##, Want::N(1.0)),
    ("AG201", 200, 32, r##"COUNT(IFERROR(1/M200:M202,"x"))"##, Want::N(0.0)),
    ("AH201", 200, 33, r##"SUM(IFERROR(1/M200:M202,0))"##, Want::N(0.0)),
    ("B301", 300, 1, r##"SUM(IFERROR(1/M200:M202,10))"##, Want::N(10.0)),
    ("B302", 301, 1, r##"SUM(IFERROR(1/(M200:M202),10))"##, Want::N(10.0)),
    ("B303", 302, 1, r##"SUM(IFERROR(1/(M200:M202-5),10))"##, Want::N(10.0)),
    ("B304", 303, 1, r##"SUM(IFERROR(1/(M200:M202-5),0))"##, Want::N(0.0)),
    ("B305", 304, 1, r##"SUM(IFERROR(H200:H202,0))"##, Want::N(0.0)),
    ("B306", 305, 1, r##"SUM(IFNA(H200:H202,10))"##, Want::E(CellError::Value)),
    ("B307", 306, 1, r##"SUM(M200:M202*2)"##, Want::E(CellError::Value)),
    ("B308", 307, 1, r##"SUM(M200:M202+0)"##, Want::E(CellError::Value)),
    ("B309", 308, 1, r##"SUM(IF(M200:M202>0,1,0))"##, Want::E(CellError::Value)),
    ("B310", 309, 1, r##"SUM(IFERROR(1/(E200:E209-5),0))"##, Want::N(0.0)),
    ("B311", 310, 1, r##"SUM(IFERROR(1/(E200:E209-5),10))"##, Want::N(10.0)),
    ("B312", 311, 1, r##"SUMPRODUCT(1/(M200:M202+5))"##, Want::N(0.5928571428571429)),
    ("B313", 312, 1, r##"SUM(ABS(M200:M202))"##, Want::E(CellError::Value)),
    ("B314", 313, 1, r##"MAX(IFERROR(1/M200:M202,10))"##, Want::N(10.0)),
    ("B315", 314, 1, r##"AVERAGE(M200:M202*1)"##, Want::E(CellError::Value)),
    ("B316", 315, 1, r##"SUM(IFERROR(M200:M202,0))"##, Want::N(0.0)),
    ("B317", 316, 1, r##"SUM(-M200:M202)"##, Want::E(CellError::Value)),
    ("B318", 317, 1, r##"SUM((M200:M202))"##, Want::N(1.0)),
    ("B319", 318, 1, r##"COUNT(IFERROR(1/M200:M202,"x"))"##, Want::N(0.0)),
    ("B320", 319, 1, r##"SUM(IFERROR(1/M200:M202,0))"##, Want::N(0.0)),
    ]
}

/// The package with every dynamic-array marker removed: a file from pre-dynamic-array Excel.
fn as_legacy_file(bytes: &[u8]) -> Vec<u8> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let o: zip::write::SimpleFileOptions = Default::default();
    for i in 0..archive.len() {
        let mut part = archive.by_index(i).unwrap();
        let name = part.name().unwrap().to_string();
        let mut body = Vec::new();
        part.read_to_end(&mut body).unwrap();
        if name.starts_with("xl/worksheets/sheet") {
            let mut xml = String::from_utf8(body).unwrap().replace(" cm=\"1\"", "");
            while let Some(start) = xml.find("<f t=\"array\"") {
                let end = start + xml[start..].find('>').unwrap();
                xml.replace_range(start..=end, "<f>");
            }
            body = xml.into_bytes();
        }
        z.start_file(name, o).unwrap();
        z.write_all(&body).unwrap();
    }
    z.finish().unwrap().into_inner()
}

#[test]
fn legacy_iferror_ifna_over_ranges_and_arrays_match_excel() {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    for &(r, c, v) in DATA {
        s.cells.set(CellRef::new(r, c), Cell::value(Value::Number(v)));
    }
    let rows = formulas();
    for (_, r, c, f, _) in &rows {
        s.cells.set(CellRef::new(*r, *c), Cell::formula(Formula::new(f)));
    }
    let legacy = as_legacy_file(&gridcraft_xlsx::write_xlsx(&wb).unwrap());
    let (mut back, _) = gridcraft_xlsx::read_xlsx(&legacy).unwrap();
    gridcraft_calc::Calc::new().recalc_all(&mut back);
    let sh = back.sheet(0).unwrap();
    let mut bad = Vec::new();
    for (a, r, c, f, want) in &rows {
        let got = sh.value(CellRef::new(*r, *c));
        let ok = match (want, &got) {
            (Want::N(x), Value::Number(y)) => (x - y).abs() <= 1e-12 * x.abs().max(1.0),
            (Want::T(x), Value::Text(y)) => *x == &**y,
            (Want::B(x), Value::Bool(y)) => x == y,
            (Want::E(x), Value::Error(y)) => x == y,
            _ => false,
        };
        if !ok {
            bad.push(format!("{a} ={f}: got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} legacy formulas differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
