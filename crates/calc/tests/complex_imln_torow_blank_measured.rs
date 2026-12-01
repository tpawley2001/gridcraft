//! COMPLEX logical suffix, IMLN tiny modulus, TOROW blanks in TEXTJOIN (Excel 365, measured)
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
    set(&mut wb, "C1", Cell::value(Value::Text(r#"GESTEP(-0.00001)"#.into())));
    set(&mut wb, "E1", Cell::value(Value::Number(1.0)));
    set(&mut wb, "G1", Cell::value(Value::Number(2.0)));
    set(&mut wb, "H1", Cell::value(Value::Number(1.0)));
    set(&mut wb, "J1", Cell::value(Value::Text(r#"Tree"#.into())));
    set(&mut wb, "K1", Cell::value(Value::Text(r#"Height"#.into())));
    set(&mut wb, "L1", Cell::value(Value::Text(r#"Yield"#.into())));
    set(&mut wb, "N1", Cell::value(Value::Text(r#"Tree"#.into())));
    set(&mut wb, "O1", Cell::value(Value::Text(r#"Height"#.into())));
    set(&mut wb, "P1", Cell::value(Value::Text(r#"Tree"#.into())));
    set(&mut wb, "Q1", Cell::value(Value::Text(r#"Yield"#.into())));
    set(&mut wb, "R1", Cell::value(Value::Text(r#"Nope"#.into())));
    set(&mut wb, "C2", Cell::value(Value::Text(r#"GESTEP(5,5)"#.into())));
    set(&mut wb, "E2", Cell::value(Value::Number(2.0)));
    set(&mut wb, "G2", Cell::value(Value::Number(4.0)));
    set(&mut wb, "H2", Cell::value(Value::Number(3.0)));
    set(&mut wb, "J2", Cell::value(Value::Text(r#"Apple"#.into())));
    set(&mut wb, "K2", Cell::value(Value::Number(18.0)));
    set(&mut wb, "L2", Cell::value(Value::Number(14.0)));
    set(&mut wb, "N2", Cell::value(Value::Text(r#"Apple"#.into())));
    set(&mut wb, "O2", Cell::value(Value::Text(r#">10"#.into())));
    set(&mut wb, "P2", Cell::formula(Formula::new(r#"="=Apple""#)));
    set(&mut wb, "Q2", Cell::value(Value::Text(r#"<>"#.into())));
    set(&mut wb, "R2", Cell::value(Value::Text(r#"x"#.into())));
    set(&mut wb, "C3", Cell::value(Value::Text(r#"GESTEP("4",3)"#.into())));
    set(&mut wb, "E3", Cell::value(Value::Text(r#"3"#.into())));
    set(&mut wb, "G3", Cell::value(Value::Number(4.0)));
    set(&mut wb, "H3", Cell::value(Value::Number(2.0)));
    set(&mut wb, "J3", Cell::value(Value::Text(r#"Pear"#.into())));
    set(&mut wb, "K3", Cell::value(Value::Number(12.0)));
    set(&mut wb, "L3", Cell::value(Value::Number(10.0)));
    set(&mut wb, "P3", Cell::value(Value::Text(r#"Pear"#.into())));
    set(&mut wb, "C4", Cell::value(Value::Text(r#"GESTEP(E5)"#.into())));
    set(&mut wb, "E4", Cell::value(Value::Bool(true)));
    set(&mut wb, "G4", Cell::value(Value::Number(5.0)));
    set(&mut wb, "H4", Cell::value(Value::Number(8.0)));
    set(&mut wb, "J4", Cell::value(Value::Text(r#"Cherry"#.into())));
    set(&mut wb, "K4", Cell::value(Value::Number(13.0)));
    set(&mut wb, "L4", Cell::value(Value::Number(9.0)));
    set(&mut wb, "C5", Cell::value(Value::Text(r#"GESTEP(1E-300,0)"#.into())));
    set(&mut wb, "G5", Cell::value(Value::Number(7.0)));
    set(&mut wb, "H5", Cell::value(Value::Number(6.0)));
    set(&mut wb, "J5", Cell::value(Value::Text(r#"Apple"#.into())));
    set(&mut wb, "K5", Cell::value(Value::Number(14.0)));
    set(&mut wb, "L5", Cell::value(Value::Number(10.0)));
    set(&mut wb, "C6", Cell::value(Value::Text(r#"DELTA(0.1+0.2,0.3)"#.into())));
    set(&mut wb, "E6", Cell::value(Value::Number(4.5)));
    set(&mut wb, "G6", Cell::value(Value::Number(9.0)));
    set(&mut wb, "H6", Cell::value(Value::Number(11.0)));
    set(&mut wb, "J6", Cell::value(Value::Text(r#"Pear"#.into())));
    set(&mut wb, "K6", Cell::value(Value::Number(9.0)));
    set(&mut wb, "L6", Cell::value(Value::Number(8.0)));
    set(&mut wb, "C7", Cell::value(Value::Text(r#"DELTA(E5,0)"#.into())));
    set(&mut wb, "E7", Cell::value(Value::Number(-2.0)));
    set(&mut wb, "G7", Cell::value(Value::Number(10.0)));
    set(&mut wb, "H7", Cell::value(Value::Number(9.0)));
    set(&mut wb, "J7", Cell::value(Value::Text(r#"apple"#.into())));
    set(&mut wb, "K7", Cell::value(Value::Number(8.0)));
    set(&mut wb, "L7", Cell::value(Value::Number(6.0)));
    set(&mut wb, "C8", Cell::value(Value::Text(r#"DELTA("1","1")"#.into())));
    set(&mut wb, "E8", Cell::value(Value::Number(0.0)));
    set(&mut wb, "G8", Cell::value(Value::Number(12.0)));
    set(&mut wb, "H8", Cell::value(Value::Number(14.0)));
    set(&mut wb, "C9", Cell::value(Value::Text(r#"RADIANS(9E307)"#.into())));
    set(&mut wb, "E9", Cell::value(Value::Text(r#"abc"#.into())));
    set(&mut wb, "G9", Cell::value(Value::Number(15.0)));
    set(&mut wb, "H9", Cell::value(Value::Number(13.0)));
    set(&mut wb, "C10", Cell::value(Value::Text(r#"RADIANS(-360)"#.into())));
    set(&mut wb, "E10", Cell::value(Value::Number(10.0)));
    set(&mut wb, "G10", Cell::value(Value::Number(20.0)));
    set(&mut wb, "H10", Cell::value(Value::Number(25.0)));
    set(&mut wb, "C11", Cell::value(Value::Text(r#"RADIANS("180")"#.into())));
    set(&mut wb, "C12", Cell::value(Value::Text(r#"DEGREES(1E-300*1E-20)"#.into())));
    set(&mut wb, "C13", Cell::value(Value::Text(r#"DEGREES(9E307)"#.into())));
    set(&mut wb, "C14", Cell::value(Value::Text(r#"DEGREES(TRUE)"#.into())));
    set(&mut wb, "C15", Cell::value(Value::Text(r#"ATANH(0.9999999999999999)"#.into())));
    set(&mut wb, "C16", Cell::value(Value::Text(r#"ATANH(-1)"#.into())));
    set(&mut wb, "C17", Cell::value(Value::Text(r#"ATANH(1E-300)"#.into())));
    set(&mut wb, "C18", Cell::value(Value::Text(r#"ATANH(0.5)"#.into())));
    set(&mut wb, "C19", Cell::value(Value::Text(r#"BITXOR(2^48-1,1)"#.into())));
    set(&mut wb, "C20", Cell::value(Value::Text(r#"BITXOR(2^48,1)"#.into())));
    set(&mut wb, "C21", Cell::value(Value::Text(r#"BITXOR(5.5,1)"#.into())));
    set(&mut wb, "C22", Cell::value(Value::Text(r#"BITXOR(-1,1)"#.into())));
    set(&mut wb, "C23", Cell::value(Value::Text(r#"BITXOR("12",5)"#.into())));
    set(&mut wb, "C24", Cell::value(Value::Text(r#"BITAND(2^48-1,2^47)"#.into())));
    set(&mut wb, "C25", Cell::value(Value::Text(r#"BITAND(13,25.0000000001)"#.into())));
    set(&mut wb, "C26", Cell::value(Value::Text(r#"BITAND(E5,1)"#.into())));
    set(&mut wb, "C27", Cell::value(Value::Text(r#"GAMMA(-1E-300)"#.into())));
    set(&mut wb, "C28", Cell::value(Value::Text(r#"GAMMA(171.62)"#.into())));
    set(&mut wb, "C29", Cell::value(Value::Text(r#"GAMMA(171.7)"#.into())));
    set(&mut wb, "C30", Cell::value(Value::Text(r#"GAMMA(-170.5)"#.into())));
    set(&mut wb, "C31", Cell::value(Value::Text(r#"GAMMA(-0.5)"#.into())));
    set(&mut wb, "C32", Cell::value(Value::Text(r#"GAMMA(1E-300*1E-7)"#.into())));
    set(&mut wb, "C33", Cell::value(Value::Text(r#"GAMMA(-1)"#.into())));
    set(&mut wb, "C34", Cell::value(Value::Text(r#"GAMMA(0.5)"#.into())));
    set(&mut wb, "C35", Cell::value(Value::Text(r#"NOMINAL(0.0525,4)"#.into())));
    set(&mut wb, "C36", Cell::value(Value::Text(r#"NOMINAL(0.0525,4.9)"#.into())));
    set(&mut wb, "C37", Cell::value(Value::Text(r#"NOMINAL(0.0525,0.9)"#.into())));
    set(&mut wb, "C38", Cell::value(Value::Text(r#"NOMINAL(0,1)"#.into())));
    set(&mut wb, "C39", Cell::value(Value::Text(r#"NOMINAL(-0.1,2)"#.into())));
    set(&mut wb, "C40", Cell::value(Value::Text(r#"NOMINAL(1E10,1E10)"#.into())));
    set(&mut wb, "C41", Cell::value(Value::Text(r#"NOMINAL(1E-15,1E9)"#.into())));
    set(&mut wb, "C42", Cell::value(Value::Text(r#"NORMDIST(42,40,1.5,TRUE)"#.into())));
    set(&mut wb, "C43", Cell::value(Value::Text(r#"NORMDIST(42,40,1.5,FALSE)"#.into())));
    set(&mut wb, "C44", Cell::value(Value::Text(r#"NORMDIST(-40,0,1,TRUE)"#.into())));
    set(&mut wb, "C45", Cell::value(Value::Text(r#"NORMDIST(40,0,1,FALSE)"#.into())));
    set(&mut wb, "C46", Cell::value(Value::Text(r#"NORMDIST(1,0,0,TRUE)"#.into())));
    set(&mut wb, "C47", Cell::value(Value::Text(r#"NORMDIST(1,0,1E-300,FALSE)"#.into())));
    set(&mut wb, "C48", Cell::value(Value::Text(r#"NORM.S.INV(1E-300)"#.into())));
    set(&mut wb, "C49", Cell::value(Value::Text(r#"NORM.S.INV(0.5)"#.into())));
    set(&mut wb, "C50", Cell::value(Value::Text(r#"NORM.S.INV(1-1E-16)"#.into())));
    set(&mut wb, "C51", Cell::value(Value::Text(r#"NORM.S.INV(0.9999999999)"#.into())));
    set(&mut wb, "C52", Cell::value(Value::Text(r#"NORM.S.INV(0)"#.into())));
    set(&mut wb, "C53", Cell::value(Value::Text(r#"LOGNORM.INV(1E-300,0,1)"#.into())));
    set(&mut wb, "C54", Cell::value(Value::Text(r#"LOGNORM.INV(0.5,700,1)"#.into())));
    set(&mut wb, "C55", Cell::value(Value::Text(r#"LOGNORM.INV(0.039084,3.5,1.2)"#.into())));
    set(&mut wb, "C56", Cell::value(Value::Text(r#"LOGNORM.INV(0.5,0,0)"#.into())));
    set(&mut wb, "C57", Cell::value(Value::Text(r#"PEARSON(G1:G10,H1:H10)"#.into())));
    set(&mut wb, "C58", Cell::value(Value::Text(r#"PEARSON(E1:E10,H1:H10)"#.into())));
    set(&mut wb, "C59", Cell::value(Value::Text(r#"PEARSON({1,1,1},{1,2,3})"#.into())));
    set(&mut wb, "C60", Cell::value(Value::Text(r#"PEARSON(G1:G10*1E154,H1:H10)"#.into())));
    set(&mut wb, "C61", Cell::value(Value::Text(r#"PEARSON({1,2},{2,4,6})"#.into())));
    set(&mut wb, "C62", Cell::value(Value::Text(r#"RSQ(E1:E10,H1:H10)"#.into())));
    set(&mut wb, "C63", Cell::value(Value::Text(r#"RSQ(G1:G10+1E10,H1:H10)"#.into())));
    set(&mut wb, "C64", Cell::value(Value::Text(r#"STEYX(G1:G10,H1:H10)"#.into())));
    set(&mut wb, "C65", Cell::value(Value::Text(r#"STEYX({1,2},{3,4})"#.into())));
    set(&mut wb, "C66", Cell::value(Value::Text(r#"STEYX({1,2,3},{3,4,6})"#.into())));
    set(&mut wb, "C67", Cell::value(Value::Text(r#"SUMX2MY2(E1:E10,H1:H10)"#.into())));
    set(&mut wb, "C68", Cell::value(Value::Text(r#"SUMX2MY2({1,2,"3"},{4,5,6})"#.into())));
    set(&mut wb, "C69", Cell::value(Value::Text(r#"SUMX2MY2(G1:G10,H1:H9)"#.into())));
    set(&mut wb, "C70", Cell::value(Value::Text(r#"SUMX2PY2(E1:E10,G1:G10)"#.into())));
    set(&mut wb, "C71", Cell::value(Value::Text(r#"SUMX2PY2(L1:L2,G1:G2)"#.into())));
    set(&mut wb, "C72", Cell::value(Value::Text(r#"AVERAGEIF(G1:G10,">=10")"#.into())));
    set(&mut wb, "C73", Cell::value(Value::Text(r#"AVERAGEIF(E1:E10,"<>")"#.into())));
    set(&mut wb, "C74", Cell::value(Value::Text(r#"AVERAGEIF(E1:E10,"")"#.into())));
    set(&mut wb, "C75", Cell::value(Value::Text(r#"AVERAGEIF(E1:E10,"*",G1:G10)"#.into())));
    set(&mut wb, "C76", Cell::value(Value::Text(r#"AVERAGEIF(E1:E10,TRUE,G1:G10)"#.into())));
    set(&mut wb, "C77", Cell::value(Value::Text(r#"AVERAGEIF(G1:G10,">100")"#.into())));
    set(&mut wb, "C78", Cell::value(Value::Text(r#"AVERAGEIF(G1:G10,">5",H1:H3)"#.into())));
    set(&mut wb, "C79", Cell::value(Value::Text(r#"AVERAGEIF(L1:L3,"<1")"#.into())));
    set(&mut wb, "C80", Cell::value(Value::Text(r#"AVERAGEIF(J2:J7,"apple",L2:L7)"#.into())));
    set(&mut wb, "C81", Cell::value(Value::Text(r#"COMPLEX(0,0)"#.into())));
    set(&mut wb, "C82", Cell::value(Value::Text(r#"COMPLEX(-0.5,1E-300)"#.into())));
    set(&mut wb, "C83", Cell::value(Value::Text(r#"COMPLEX(1,-1,"j")"#.into())));
    set(&mut wb, "C84", Cell::value(Value::Text(r#"COMPLEX(1,1,"J")"#.into())));
    set(&mut wb, "C85", Cell::value(Value::Text(r#"COMPLEX(1,2,"")"#.into())));
    set(&mut wb, "C86", Cell::value(Value::Text(r#"COMPLEX("1",TRUE)"#.into())));
    set(&mut wb, "C87", Cell::value(Value::Text(r#"COMPLEX(1E300,1E300)"#.into())));
    set(&mut wb, "C88", Cell::value(Value::Text(r#"COMPLEX(0,-1)"#.into())));
    set(&mut wb, "C89", Cell::value(Value::Text(r#"COMPLEX(1.23456789012345678,0)"#.into())));
    set(&mut wb, "C90", Cell::value(Value::Text(r#"IMLN("-1")"#.into())));
    set(&mut wb, "C91", Cell::value(Value::Text(r#"IMLN("1e-300i")"#.into())));
    set(&mut wb, "C92", Cell::value(Value::Text(r#"IMLOG2("8")"#.into())));
    set(&mut wb, "C93", Cell::value(Value::Text(r#"IMLOG2("-4+0i")"#.into())));
    set(&mut wb, "C94", Cell::value(Value::Text(r#"IMLOG2("3+4i")"#.into())));
    set(&mut wb, "C95", Cell::value(Value::Text(r#"IMCOS("710")"#.into())));
    set(&mut wb, "C96", Cell::value(Value::Text(r#"IMCOS("1+710i")"#.into())));
    set(&mut wb, "C97", Cell::value(Value::Text(r#"IMCOS("0.5i")"#.into())));
    set(&mut wb, "C98", Cell::value(Value::Text(r#"DMAX(J1:L7,"Yield",N1:N2)"#.into())));
    set(&mut wb, "C99", Cell::value(Value::Text(r#"DMAX(J1:L7,3,O1:O2)"#.into())));
    set(&mut wb, "C100", Cell::value(Value::Text(r#"DMAX(J1:L7,"Yield",P1:P3)"#.into())));
    set(&mut wb, "C101", Cell::value(Value::Text(r#"DMAX(J1:L7,"Yield",Q1:Q2)"#.into())));
    set(&mut wb, "C102", Cell::value(Value::Text(r#"DMAX(J1:L7,"Yield",R1:R2)"#.into())));
    set(&mut wb, "C103", Cell::value(Value::Text(r#"DMAX(J1:L7,4,N1:N2)"#.into())));
    set(&mut wb, "C104", Cell::value(Value::Text(r#"DMAX(J1:L7,"yield",N1:O2)"#.into())));
    set(&mut wb, "C105", Cell::value(Value::Text(r#"DMAX(J1:L7,0,N1:N2)"#.into())));
    set(&mut wb, "C106", Cell::value(Value::Text(r#"DPRODUCT(J1:L7,"Height",N1:N2)"#.into())));
    set(&mut wb, "C107", Cell::value(Value::Text(r#"DPRODUCT(J1:L7,2.9,P1:P3)"#.into())));
    set(&mut wb, "C108", Cell::value(Value::Text(r#"DPRODUCT(J1:L7,"Tree",N1:N2)"#.into())));
    set(&mut wb, "C109", Cell::value(Value::Text(r#"DSTDEV(J1:L7,"Yield",N1:N2)"#.into())));
    set(&mut wb, "C110", Cell::value(Value::Text(r#"DSTDEV(J1:L7,"Yield",O1:O2)"#.into())));
    set(&mut wb, "C111", Cell::value(Value::Text(r#"DSTDEV(J1:L7,"Yield",N1:O2)"#.into())));
    set(&mut wb, "C112", Cell::value(Value::Text(r#"DSTDEVP(J1:L7,"Yield",N1:N2)"#.into())));
    set(&mut wb, "C113", Cell::value(Value::Text(r#"ARRAYTOTEXT(E1:E10)"#.into())));
    set(&mut wb, "C114", Cell::value(Value::Text(r#"ARRAYTOTEXT(E1:E10,1)"#.into())));
    set(&mut wb, "C115", Cell::value(Value::Text(r#"ARRAYTOTEXT(L1:L2,1)"#.into())));
    set(&mut wb, "C116", Cell::value(Value::Text(r#"ARRAYTOTEXT({1,"a";TRUE,2.5},1)"#.into())));
    set(&mut wb, "C117", Cell::value(Value::Text(r#"ARRAYTOTEXT(1E-20,0)"#.into())));
    set(&mut wb, "C118", Cell::value(Value::Text(r#"ARRAYTOTEXT(E1:E3,2)"#.into())));
    set(&mut wb, "C119", Cell::value(Value::Text(r#"TEXTJOIN(",",,SORTBY(G1:G5,H1:H5,-1))"#.into())));
    set(&mut wb, "C120", Cell::value(Value::Text(r#"TEXTJOIN(",",,SORTBY(E1:E10,G1:G10,-1))"#.into())));
    set(&mut wb, "C121", Cell::value(Value::Text(r#"SORTBY(G1:G3,H1:H2)"#.into())));
    set(&mut wb, "C122", Cell::value(Value::Text(r#"SORTBY(G1:G3,H1:H3,0)"#.into())));
    set(&mut wb, "C123", Cell::value(Value::Text(r#"TEXTJOIN(",",,SORTBY(J2:J7,J2:J7,1,L2:L7,-1))"#.into())));
    set(&mut wb, "C124", Cell::value(Value::Text(r#"TEXTJOIN(",",,TOROW(E1:E10,1))"#.into())));
    set(&mut wb, "C125", Cell::value(Value::Text(r#"TEXTJOIN(",",,TOROW(E1:E10,2))"#.into())));
    set(&mut wb, "C126", Cell::value(Value::Text(r#"TEXTJOIN(",",,TOROW(E1:E10,3))"#.into())));
    set(&mut wb, "C127", Cell::value(Value::Text(r#"COLUMNS(TOROW(G1:H3,0,TRUE))"#.into())));
    set(&mut wb, "C128", Cell::value(Value::Text(r#"INDEX(TOROW(G1:H3,0,TRUE),2)"#.into())));
    set(&mut wb, "C129", Cell::value(Value::Text(r#"TOROW(L1:L2,4)"#.into())));
    set(&mut wb, "C130", Cell::value(Value::Text(r#"ISREF(G1:H3 H2)"#.into())));
    set(&mut wb, "C131", Cell::value(Value::Text(r#"ISREF(G1 H1)"#.into())));
    set(&mut wb, "C132", Cell::value(Value::Text(r#"ISREF(INDIRECT("zz0"))"#.into())));
    set(&mut wb, "C133", Cell::value(Value::Text(r#"ISREF((G1,H1))"#.into())));
    set(&mut wb, "C134", Cell::value(Value::Text(r#"ISREF(L1)"#.into())));
    set(&mut wb, "C135", Cell::value(Value::Text(r#"TEXTJOIN(",",,MODE.MULT(G1:G10))"#.into())));
    set(&mut wb, "C136", Cell::value(Value::Text(r#"TEXTJOIN(",",,MODE.MULT({1,2,2,3,3}))"#.into())));
    set(&mut wb, "C137", Cell::value(Value::Text(r#"MODE.MULT({1,2,3})"#.into())));
    set(&mut wb, "C138", Cell::value(Value::Text(r#"TEXTJOIN(",",,MODE.MULT(E1:E10,E1:E10))"#.into())));
    set(&mut wb, "C139", Cell::value(Value::Text(r#"PROB({1,2,3},{0.2,0.3,0.5},2)"#.into())));
    set(&mut wb, "C140", Cell::value(Value::Text(r#"PROB({1,2,3},{0.2,0.3,0.5},1,2)"#.into())));
    set(&mut wb, "C141", Cell::value(Value::Text(r#"PROB({1,2,3},{0.2,0.3,0.4},2)"#.into())));
    set(&mut wb, "C142", Cell::value(Value::Text(r#"PROB({1,2,3},{0.2,0.3,0.5},5)"#.into())));
    set(&mut wb, "C143", Cell::value(Value::Text(r#"PROB({1,2,3},{0.2,-0.3,1.1},2)"#.into())));
    set(&mut wb, "C144", Cell::value(Value::Text(r#"PROB({1,2,3},{0.2,0.3,0.5},3,1)"#.into())));
    set(&mut wb, "C145", Cell::value(Value::Text(r#"PERCENTRANK.INC(G1:G10,4)"#.into())));
    set(&mut wb, "C146", Cell::value(Value::Text(r#"PERCENTRANK.INC(G1:G10,4.5)"#.into())));
    set(&mut wb, "C147", Cell::value(Value::Text(r#"PERCENTRANK.INC(G1:G10,4.5,1)"#.into())));
    set(&mut wb, "C148", Cell::value(Value::Text(r#"PERCENTRANK.INC(G1:G10,4.5,15)"#.into())));
    set(&mut wb, "C149", Cell::value(Value::Text(r#"PERCENTRANK.INC(G1:G10,21)"#.into())));
    set(&mut wb, "C150", Cell::value(Value::Text(r#"PERCENTRANK.INC(G1:G10,6,2.9)"#.into())));
    set(&mut wb, "C151", Cell::value(Value::Text(r#"PERCENTRANK.INC({1},1)"#.into())));
    set(&mut wb, "C152", Cell::value(Value::Text(r#"ENCODEURL("a b&c=d/é")"#.into())));
    set(&mut wb, "C153", Cell::value(Value::Text(r#"ENCODEURL("")"#.into())));
    set(&mut wb, "C154", Cell::value(Value::Text(r#"ENCODEURL(1.5)"#.into())));
    set(&mut wb, "C155", Cell::value(Value::Text(r#"ENCODEURL("!*'();:@+$,?#[]")"#.into())));
    set(&mut wb, "C156", Cell::value(Value::Text(r#"ENCODEURL(TRUE)"#.into())));
    set(&mut wb, "C157", Cell::value(Value::Text(r#"SHEETS()"#.into())));
    set(&mut wb, "C158", Cell::value(Value::Text(r#"SHEETS(G1)"#.into())));
    set(&mut wb, "C159", Cell::value(Value::Text(r#"SHEETS(L1)"#.into())));
    set(&mut wb, "C160", Cell::value(Value::Text(r#"INFO("system")"#.into())));
    set(&mut wb, "C161", Cell::value(Value::Text(r#"INFO("recalc")"#.into())));
    set(&mut wb, "C162", Cell::value(Value::Text(r#"INFO("bogus")"#.into())));
    set(&mut wb, "C163", Cell::value(Value::Text(r#"INFO("SYSTEM")"#.into())));
    set(&mut wb, "C164", Cell::value(Value::Text(r#"FISHERINV(400)"#.into())));
    set(&mut wb, "C165", Cell::value(Value::Text(r#"FISHERINV(-400)"#.into())));
    set(&mut wb, "C166", Cell::value(Value::Text(r#"FISHERINV(1E-300)"#.into())));
    set(&mut wb, "C167", Cell::value(Value::Text(r#"FISHERINV("0.5")"#.into())));
    set(&mut wb, "C168", Cell::value(Value::Text(r#"FVSCHEDULE(1,{0.09,0.11,0.1})"#.into())));
    set(&mut wb, "C169", Cell::value(Value::Text(r#"FVSCHEDULE(1,E1:E10)"#.into())));
    set(&mut wb, "C170", Cell::value(Value::Text(r#"FVSCHEDULE(1,{"0.1"})"#.into())));
    set(&mut wb, "C171", Cell::value(Value::Text(r#"FVSCHEDULE("",{0.1})"#.into())));
    set(&mut wb, "C172", Cell::value(Value::Text(r#"FVSCHEDULE(1,L1)"#.into())));
    set(&mut wb, "C173", Cell::value(Value::Text(r#"FVSCHEDULE(1E300,{1E10})"#.into())));
    wb
}

#[test]
fn complex_imln_torow_blank_measured() {
    let rows: &[(&str, &str, Want)] = &[
        ("B86", r#"=COMPLEX("1",TRUE)"#, Want::Err(r#"#VALUE!"#)),
        ("B91", r#"=IMLN("1e-300i")"#, Want::Text(r#"-690.775527898214+1.5707963267949i"#)),
        ("B124", r#"=TEXTJOIN(",",,TOROW(E1:E10,1))"#, Want::Text(r#"1,2,3,TRUE,4.5,-2,0,abc,10"#)),
        ("B125", r#"=TEXTJOIN(",",,TOROW(E1:E10,2))"#, Want::Text(r#"1,2,3,TRUE,4.5,-2,0,abc,10"#)),
        ("B126", r#"=TEXTJOIN(",",,TOROW(E1:E10,3))"#, Want::Text(r#"1,2,3,TRUE,4.5,-2,0,abc,10"#)),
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
