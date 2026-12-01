//! SWITCH error case values and array lift, EFFECT logical, SERIESSUM non-real power (Excel 365, measured)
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
    set(&mut wb, "C1", Cell::value(Value::Text(r#"SUM(SCAN(0,G1:G10,LAMBDA(a,v,a+v)))"#.into())));
    set(&mut wb, "E1", Cell::value(Value::Number(1.0)));
    set(&mut wb, "G1", Cell::value(Value::Number(2.0)));
    set(&mut wb, "H1", Cell::value(Value::Number(1.0)));
    set(&mut wb, "K1", Cell::value(Value::Number(46381.0)));
    set(&mut wb, "L1", Cell::formula(Formula::new(r#"=1/0"#)));
    set(&mut wb, "C2", Cell::value(Value::Text(r#"INDEX(SCAN(0,G1:G10,LAMBDA(a,v,a+v)),10)"#.into())));
    set(&mut wb, "E2", Cell::value(Value::Text(r#"x"#.into())));
    set(&mut wb, "G2", Cell::value(Value::Number(4.0)));
    set(&mut wb, "H2", Cell::value(Value::Number(3.0)));
    set(&mut wb, "K2", Cell::value(Value::Number(46388.0)));
    set(&mut wb, "C3", Cell::value(Value::Text(r#"INDEX(SCAN("",{"a","b","c"},LAMBDA(a,v,a&v)),3)"#.into())));
    set(&mut wb, "G3", Cell::value(Value::Number(4.0)));
    set(&mut wb, "H3", Cell::value(Value::Number(2.0)));
    set(&mut wb, "K3", Cell::value(Value::Number(46382.0)));
    set(&mut wb, "C4", Cell::value(Value::Text(r#"SCAN(0,G1:G3,LAMBDA(a,a))"#.into())));
    set(&mut wb, "E4", Cell::value(Value::Bool(true)));
    set(&mut wb, "G4", Cell::value(Value::Number(5.0)));
    set(&mut wb, "H4", Cell::value(Value::Number(5.0)));
    set(&mut wb, "K4", Cell::value(Value::Number(46381.0)));
    set(&mut wb, "C5", Cell::value(Value::Text(r#"INDEX(SCAN(,G1:G3,LAMBDA(a,v,a+v)),3)"#.into())));
    set(&mut wb, "E5", Cell::value(Value::Number(3.0)));
    set(&mut wb, "G5", Cell::value(Value::Number(7.0)));
    set(&mut wb, "H5", Cell::value(Value::Number(4.0)));
    set(&mut wb, "K5", Cell::value(Value::Text(r#"x"#.into())));
    set(&mut wb, "C6", Cell::value(Value::Text(r#"SUM(SCAN(0,E1:E10,LAMBDA(a,v,a+v)))"#.into())));
    set(&mut wb, "E6", Cell::value(Value::Number(-1.0)));
    set(&mut wb, "G6", Cell::value(Value::Number(9.0)));
    set(&mut wb, "H6", Cell::value(Value::Number(8.0)));
    set(&mut wb, "C7", Cell::value(Value::Text(r#"INDEX(SCAN(0,E1:E10,LAMBDA(a,v,a+v)),1)"#.into())));
    set(&mut wb, "E7", Cell::value(Value::Number(0.0)));
    set(&mut wb, "G7", Cell::value(Value::Number(10.0)));
    set(&mut wb, "H7", Cell::value(Value::Number(6.0)));
    set(&mut wb, "C8", Cell::value(Value::Text(r#"ROWS(SCAN(0,G1:H3,LAMBDA(a,v,a+v)))"#.into())));
    set(&mut wb, "E8", Cell::value(Value::Text(r#"2"#.into())));
    set(&mut wb, "G8", Cell::value(Value::Number(12.0)));
    set(&mut wb, "H8", Cell::value(Value::Number(9.0)));
    set(&mut wb, "C9", Cell::value(Value::Text(r#"INDEX(SCAN(0,G1:H3,LAMBDA(a,v,a+v)),2,1)"#.into())));
    set(&mut wb, "E9", Cell::value(Value::Number(5.0)));
    set(&mut wb, "G9", Cell::value(Value::Number(15.0)));
    set(&mut wb, "H9", Cell::value(Value::Number(7.0)));
    set(&mut wb, "C10", Cell::value(Value::Text(r#"SCAN(0,L1,LAMBDA(a,v,a+1))"#.into())));
    set(&mut wb, "E10", Cell::value(Value::Number(6.0)));
    set(&mut wb, "G10", Cell::value(Value::Number(20.0)));
    set(&mut wb, "H10", Cell::value(Value::Number(10.0)));
    set(&mut wb, "C11", Cell::value(Value::Text(r#"SCAN(0,G1:G3,LAMBDA(a,v,G1:G2))"#.into())));
    set(&mut wb, "C12", Cell::value(Value::Text(r#"REDUCE(0,G1:G10,LAMBDA(a,v,a+v))"#.into())));
    set(&mut wb, "C13", Cell::value(Value::Text(r#"REDUCE(1,G1:G3,LAMBDA(a,v,a*v))"#.into())));
    set(&mut wb, "C14", Cell::value(Value::Text(r#"REDUCE(,G1:G3,LAMBDA(a,v,a+v))"#.into())));
    set(&mut wb, "C15", Cell::value(Value::Text(r#"REDUCE(0,E1:E10,LAMBDA(a,v,IF(ISNUMBER(v),a+v,a)))"#.into())));
    set(&mut wb, "C16", Cell::value(Value::Text(r#"REDUCE(0,E1:E10,LAMBDA(a,v,a+v))"#.into())));
    set(&mut wb, "C17", Cell::value(Value::Text(r#"ROWS(REDUCE(0,G1:G3,LAMBDA(a,v,VSTACK(a,v))))"#.into())));
    set(&mut wb, "C18", Cell::value(Value::Text(r#"REDUCE(0,G1:H2,LAMBDA(a,v,a*10+v))"#.into())));
    set(&mut wb, "C19", Cell::value(Value::Text(r#"REDUCE(0,G1:G3,LAMBDA(a,a+1))"#.into())));
    set(&mut wb, "C20", Cell::value(Value::Text(r#"REDUCE(0,"",LAMBDA(a,v,a+LEN(v)))"#.into())));
    set(&mut wb, "C21", Cell::value(Value::Text(r#"SUM(MAKEARRAY(3,4,LAMBDA(r,c,r*c)))"#.into())));
    set(&mut wb, "C22", Cell::value(Value::Text(r#"INDEX(MAKEARRAY(3,4,LAMBDA(r,c,r*10+c)),2,3)"#.into())));
    set(&mut wb, "C23", Cell::value(Value::Text(r#"MAKEARRAY(0,2,LAMBDA(r,c,1))"#.into())));
    set(&mut wb, "C24", Cell::value(Value::Text(r#"MAKEARRAY(2,-1,LAMBDA(r,c,1))"#.into())));
    set(&mut wb, "C25", Cell::value(Value::Text(r#"ROWS(MAKEARRAY(2.9,1,LAMBDA(r,c,r)))"#.into())));
    set(&mut wb, "C26", Cell::value(Value::Text(r#"MAKEARRAY(1,1,LAMBDA(r,c,{1,2}))"#.into())));
    set(&mut wb, "C27", Cell::value(Value::Text(r#"MAKEARRAY("2",1,LAMBDA(r,c,r))"#.into())));
    set(&mut wb, "C28", Cell::value(Value::Text(r#"MAKEARRAY(1,1,LAMBDA(r,r))"#.into())));
    set(&mut wb, "C29", Cell::value(Value::Text(r#"SUM(MAP(G1:G10,H1:H10,LAMBDA(a,b,a*b)))"#.into())));
    set(&mut wb, "C30", Cell::value(Value::Text(r#"MAP(G1:G3,H1:H2,LAMBDA(a,b,a+b))"#.into())));
    set(&mut wb, "C31", Cell::value(Value::Text(r#"ROWS(MAP(G1:G3,H1,LAMBDA(a,b,a+b)))"#.into())));
    set(&mut wb, "C32", Cell::value(Value::Text(r#"INDEX(MAP(E1:E10,LAMBDA(v,ISBLANK(v))),3)"#.into())));
    set(&mut wb, "C33", Cell::value(Value::Text(r#"INDEX(MAP(E1:E10,LAMBDA(v,v)),3)"#.into())));
    set(&mut wb, "C34", Cell::value(Value::Text(r#"INDEX(MAP(E1:E10,LAMBDA(v,TYPE(v))),3)"#.into())));
    set(&mut wb, "C35", Cell::value(Value::Text(r#"MAP(L1,LAMBDA(v,1))"#.into())));
    set(&mut wb, "C36", Cell::value(Value::Text(r#"MAP(L1,LAMBDA(v,ISERROR(v)))"#.into())));
    set(&mut wb, "C37", Cell::value(Value::Text(r#"SUM(BYROW(G1:H10,LAMBDA(r,MAX(r))))"#.into())));
    set(&mut wb, "C38", Cell::value(Value::Text(r#"INDEX(BYROW(G1:H3,LAMBDA(r,SUM(r))),2)"#.into())));
    set(&mut wb, "C39", Cell::value(Value::Text(r#"BYROW(G1:H3,LAMBDA(r,r))"#.into())));
    set(&mut wb, "C40", Cell::value(Value::Text(r#"BYROW(G1:H3,LAMBDA(r,{1}))"#.into())));
    set(&mut wb, "C41", Cell::value(Value::Text(r#"INDEX(BYCOL(G1:H10,LAMBDA(c,AVERAGE(c))),2)"#.into())));
    set(&mut wb, "C42", Cell::value(Value::Text(r#"BYROW(G1:H3,LAMBDA(a,b,a))"#.into())));
    set(&mut wb, "C43", Cell::value(Value::Text(r#"LAMBDA(x,x)()"#.into())));
    set(&mut wb, "C44", Cell::value(Value::Text(r#"LAMBDA(x,x)(1,2)"#.into())));
    set(&mut wb, "C45", Cell::value(Value::Text(r#"LAMBDA(x,y,x+y)(1)"#.into())));
    set(&mut wb, "C46", Cell::value(Value::Text(r#"LET(f,LAMBDA(x,x*2),f(f(3)))"#.into())));
    set(&mut wb, "C47", Cell::value(Value::Text(r#"LET(x,1,y,x+1,y*10)"#.into())));
    set(&mut wb, "C48", Cell::value(Value::Text(r#"LET(x,G1:G3,SUM(x))"#.into())));
    set(&mut wb, "C49", Cell::value(Value::Text(r#"LET(x,G1:G3,ROWS(x))"#.into())));
    set(&mut wb, "C50", Cell::value(Value::Text(r#"LET(x,L1,1)"#.into())));
    set(&mut wb, "C51", Cell::value(Value::Text(r#"LET(x,L1,x)"#.into())));
    set(&mut wb, "C52", Cell::value(Value::Text(r#"SWITCH(2,1,"a",2,"b","z")"#.into())));
    set(&mut wb, "C53", Cell::value(Value::Text(r#"SWITCH(3,1,"a",2,"b")"#.into())));
    set(&mut wb, "C54", Cell::value(Value::Text(r#"SWITCH(3,1,"a",2,"b","z")"#.into())));
    set(&mut wb, "C55", Cell::value(Value::Text(r#"SWITCH("2",2,"num","str")"#.into())));
    set(&mut wb, "C56", Cell::value(Value::Text(r#"SWITCH(TRUE,1=2,"a",2=2,"b")"#.into())));
    set(&mut wb, "C57", Cell::value(Value::Text(r#"SWITCH(L1,1,"a","z")"#.into())));
    set(&mut wb, "C58", Cell::value(Value::Text(r#"SWITCH(1,L1,"a",1,"b")"#.into())));
    set(&mut wb, "C59", Cell::value(Value::Text(r#"SWITCH(1,1,L1,"z")"#.into())));
    set(&mut wb, "C60", Cell::value(Value::Text(r#"SUM(SWITCH(G1:G3,4,1,0))"#.into())));
    set(&mut wb, "C61", Cell::value(Value::Text(r#"SWITCH("A","a",1,2)"#.into())));
    set(&mut wb, "C62", Cell::value(Value::Text(r#"SWITCH(E3,0,"zero","","empty","other")"#.into())));
    set(&mut wb, "C63", Cell::value(Value::Text(r#"IFS(FALSE,1,TRUE,2)"#.into())));
    set(&mut wb, "C64", Cell::value(Value::Text(r#"IFS(FALSE,1)"#.into())));
    set(&mut wb, "C65", Cell::value(Value::Text(r#"IFS(1,"a")"#.into())));
    set(&mut wb, "C66", Cell::value(Value::Text(r#"IFS(0,1,2,"b")"#.into())));
    set(&mut wb, "C67", Cell::value(Value::Text(r#"IFS("TRUE",1)"#.into())));
    set(&mut wb, "C68", Cell::value(Value::Text(r#"IFS("x",1)"#.into())));
    set(&mut wb, "C69", Cell::value(Value::Text(r#"IFS(L1,1,TRUE,2)"#.into())));
    set(&mut wb, "C70", Cell::value(Value::Text(r#"IFS(FALSE,L1,TRUE,2)"#.into())));
    set(&mut wb, "C71", Cell::value(Value::Text(r#"SUM(IFS(G1:G3>3,1,TRUE,0))"#.into())));
    set(&mut wb, "C72", Cell::value(Value::Text(r#"IFS(E3,1,TRUE,2)"#.into())));
    set(&mut wb, "C73", Cell::value(Value::Text(r#"CHOOSE(2,"a","b","c")"#.into())));
    set(&mut wb, "C74", Cell::value(Value::Text(r#"CHOOSE(2.9,"a","b","c")"#.into())));
    set(&mut wb, "C75", Cell::value(Value::Text(r#"CHOOSE(0,"a")"#.into())));
    set(&mut wb, "C76", Cell::value(Value::Text(r#"CHOOSE(4,"a","b","c")"#.into())));
    set(&mut wb, "C77", Cell::value(Value::Text(r#"CHOOSE("2","a","b")"#.into())));
    set(&mut wb, "C78", Cell::value(Value::Text(r#"CHOOSE(TRUE,"a","b")"#.into())));
    set(&mut wb, "C79", Cell::value(Value::Text(r#"SUM(CHOOSE({1,2},G1,H1))"#.into())));
    set(&mut wb, "C80", Cell::value(Value::Text(r#"SUM(CHOOSE(2,G1:G3,H1:H3))"#.into())));
    set(&mut wb, "C81", Cell::value(Value::Text(r#"CHOOSE(1,L1,2)"#.into())));
    set(&mut wb, "C82", Cell::value(Value::Text(r#"CHOOSE(2,L1,2)"#.into())));
    set(&mut wb, "C83", Cell::value(Value::Text(r#"CHOOSE(E3+1,"a","b")"#.into())));
    set(&mut wb, "C84", Cell::value(Value::Text(r#"NETWORKDAYS(46357,46387)"#.into())));
    set(&mut wb, "C85", Cell::value(Value::Text(r#"NETWORKDAYS(46387,46357)"#.into())));
    set(&mut wb, "C86", Cell::value(Value::Text(r#"NETWORKDAYS(46357,46387,K1:K4)"#.into())));
    set(&mut wb, "C87", Cell::value(Value::Text(r#"NETWORKDAYS(46357,46387,K1:K5)"#.into())));
    set(&mut wb, "C88", Cell::value(Value::Text(r#"NETWORKDAYS(46357.9,46387.1)"#.into())));
    set(&mut wb, "C89", Cell::value(Value::Text(r#"NETWORKDAYS(46357,46357)"#.into())));
    set(&mut wb, "C90", Cell::value(Value::Text(r#"NETWORKDAYS(46358,46358)"#.into())));
    set(&mut wb, "C91", Cell::value(Value::Text(r#"NETWORKDAYS(46357,46387,L1)"#.into())));
    set(&mut wb, "C92", Cell::value(Value::Text(r#"NETWORKDAYS("2026-12-01","2026-12-31")"#.into())));
    set(&mut wb, "C93", Cell::value(Value::Text(r#"NETWORKDAYS(-1,5)"#.into())));
    set(&mut wb, "C94", Cell::value(Value::Text(r#"NETWORKDAYS(0,7)"#.into())));
    set(&mut wb, "C95", Cell::value(Value::Text(r#"NETWORKDAYS.INTL(46357,46387,1)"#.into())));
    set(&mut wb, "C96", Cell::value(Value::Text(r#"NETWORKDAYS.INTL(46357,46387,7)"#.into())));
    set(&mut wb, "C97", Cell::value(Value::Text(r#"NETWORKDAYS.INTL(46357,46387,11)"#.into())));
    set(&mut wb, "C98", Cell::value(Value::Text(r#"NETWORKDAYS.INTL(46357,46387,17)"#.into())));
    set(&mut wb, "C99", Cell::value(Value::Text(r#"NETWORKDAYS.INTL(46357,46387,8)"#.into())));
    set(&mut wb, "C100", Cell::value(Value::Text(r#"NETWORKDAYS.INTL(46357,46387,"0000011")"#.into())));
    set(&mut wb, "C101", Cell::value(Value::Text(r#"NETWORKDAYS.INTL(46357,46387,"1111111")"#.into())));
    set(&mut wb, "C102", Cell::value(Value::Text(r#"NETWORKDAYS.INTL(46357,46387,"0000000")"#.into())));
    set(&mut wb, "C103", Cell::value(Value::Text(r#"NETWORKDAYS.INTL(46357,46387,"000001")"#.into())));
    set(&mut wb, "C104", Cell::value(Value::Text(r#"NETWORKDAYS.INTL(46357,46387,"0000012")"#.into())));
    set(&mut wb, "C105", Cell::value(Value::Text(r#"NETWORKDAYS.INTL(46357,46387,"")"#.into())));
    set(&mut wb, "C106", Cell::value(Value::Text(r#"NETWORKDAYS.INTL(46357,46387,TRUE)"#.into())));
    set(&mut wb, "C107", Cell::value(Value::Text(r#"NETWORKDAYS.INTL(46357,46387,1.9)"#.into())));
    set(&mut wb, "C108", Cell::value(Value::Text(r#"NETWORKDAYS.INTL(46357,46387,"1")"#.into())));
    set(&mut wb, "C109", Cell::value(Value::Text(r#"NETWORKDAYS.INTL(46387,46357,"1010101",K1:K4)"#.into())));
    set(&mut wb, "C110", Cell::value(Value::Text(r#"NETWORKDAYS.INTL(46357,46387,,K1:K4)"#.into())));
    set(&mut wb, "C111", Cell::value(Value::Text(r#"WORKDAY(46380,1)"#.into())));
    set(&mut wb, "C112", Cell::value(Value::Text(r#"WORKDAY(46380,1,K1:K4)"#.into())));
    set(&mut wb, "C113", Cell::value(Value::Text(r#"WORKDAY(46380,-1,K1:K4)"#.into())));
    set(&mut wb, "C114", Cell::value(Value::Text(r#"WORKDAY(46380,0)"#.into())));
    set(&mut wb, "C115", Cell::value(Value::Text(r#"WORKDAY(46382,0)"#.into())));
    set(&mut wb, "C116", Cell::value(Value::Text(r#"WORKDAY(46380,2.9)"#.into())));
    set(&mut wb, "C117", Cell::value(Value::Text(r#"WORKDAY(46380,-2.9)"#.into())));
    set(&mut wb, "C118", Cell::value(Value::Text(r#"WORKDAY(46380.7,1)"#.into())));
    set(&mut wb, "C119", Cell::value(Value::Text(r#"WORKDAY(46380,1,K1:K5)"#.into())));
    set(&mut wb, "C120", Cell::value(Value::Text(r#"WORKDAY(46380,1,L1)"#.into())));
    set(&mut wb, "C121", Cell::value(Value::Text(r#"WORKDAY(2958465,1)"#.into())));
    set(&mut wb, "C122", Cell::value(Value::Text(r#"WORKDAY(1,-1)"#.into())));
    set(&mut wb, "C123", Cell::value(Value::Text(r#"WORKDAY(46380,"3")"#.into())));
    set(&mut wb, "C124", Cell::value(Value::Text(r#"WORKDAY.INTL(46380,1,7)"#.into())));
    set(&mut wb, "C125", Cell::value(Value::Text(r#"WORKDAY.INTL(46380,5,"0000000")"#.into())));
    set(&mut wb, "C126", Cell::value(Value::Text(r#"WORKDAY.INTL(46380,1,"1111111")"#.into())));
    set(&mut wb, "C127", Cell::value(Value::Text(r#"WORKDAY.INTL(46380,1,99)"#.into())));
    set(&mut wb, "C128", Cell::value(Value::Text(r#"WORKDAY.INTL(46380,-3,"0110000",K1:K4)"#.into())));
    set(&mut wb, "C129", Cell::value(Value::Text(r#"WORKDAY.INTL(46382,0,1)"#.into())));
    set(&mut wb, "C130", Cell::value(Value::Text(r#"WORKDAY.INTL(46380,10,11,K1:K4)"#.into())));
    set(&mut wb, "C131", Cell::value(Value::Text(r#"RATE(360,-500,100000)"#.into())));
    set(&mut wb, "C132", Cell::value(Value::Text(r#"RATE(360,-500,100000,0,0,0.5)"#.into())));
    set(&mut wb, "C133", Cell::value(Value::Text(r#"RATE(360,-500,100000,0,0,-0.5)"#.into())));
    set(&mut wb, "C134", Cell::value(Value::Text(r#"RATE(10,-100,1000,0,1)"#.into())));
    set(&mut wb, "C135", Cell::value(Value::Text(r#"RATE(10,0,-100,200)"#.into())));
    set(&mut wb, "C136", Cell::value(Value::Text(r#"RATE(1,0,-100,200)"#.into())));
    set(&mut wb, "C137", Cell::value(Value::Text(r#"RATE(0.5,0,-100,200)"#.into())));
    set(&mut wb, "C138", Cell::value(Value::Text(r#"RATE(10,-1,1000)"#.into())));
    set(&mut wb, "C139", Cell::value(Value::Text(r#"RATE(10,100,1000)"#.into())));
    set(&mut wb, "C140", Cell::value(Value::Text(r#"RATE(1E6,-1,1000)"#.into())));
    set(&mut wb, "C141", Cell::value(Value::Text(r#"RATE(12,-10,100,0,0,10)"#.into())));
    set(&mut wb, "C142", Cell::value(Value::Text(r#"RATE(12,-10,100,0,0,-0.99)"#.into())));
    set(&mut wb, "C143", Cell::value(Value::Text(r#"RATE(12,-10,100,0,2)"#.into())));
    set(&mut wb, "C144", Cell::value(Value::Text(r#"RATE(48,-200,8000,0,0,"0.1")"#.into())));
    set(&mut wb, "C145", Cell::value(Value::Text(r#"RATE(-12,-10,100)"#.into())));
    set(&mut wb, "C146", Cell::value(Value::Text(r#"EFFECT(0.1,1)"#.into())));
    set(&mut wb, "C147", Cell::value(Value::Text(r#"EFFECT(0.1,1.9)"#.into())));
    set(&mut wb, "C148", Cell::value(Value::Text(r#"EFFECT(0.1,0.9)"#.into())));
    set(&mut wb, "C149", Cell::value(Value::Text(r#"EFFECT(0,4)"#.into())));
    set(&mut wb, "C150", Cell::value(Value::Text(r#"EFFECT(-0.1,4)"#.into())));
    set(&mut wb, "C151", Cell::value(Value::Text(r#"EFFECT(0.1,1E10)"#.into())));
    set(&mut wb, "C152", Cell::value(Value::Text(r#"EFFECT(1E-10,12)"#.into())));
    set(&mut wb, "C153", Cell::value(Value::Text(r#"EFFECT("0.1","4")"#.into())));
    set(&mut wb, "C154", Cell::value(Value::Text(r#"EFFECT(TRUE,4)"#.into())));
    set(&mut wb, "C155", Cell::value(Value::Text(r#"NOMINAL(0.1,1)"#.into())));
    set(&mut wb, "C156", Cell::value(Value::Text(r#"NOMINAL(0.1,12.7)"#.into())));
    set(&mut wb, "C157", Cell::value(Value::Text(r#"NOMINAL(0,4)"#.into())));
    set(&mut wb, "C158", Cell::value(Value::Text(r#"NOMINAL(-0.1,4)"#.into())));
    set(&mut wb, "C159", Cell::value(Value::Text(r#"NOMINAL(0.1,1E10)"#.into())));
    set(&mut wb, "C160", Cell::value(Value::Text(r#"NOMINAL(1E-10,12)"#.into())));
    set(&mut wb, "C161", Cell::value(Value::Text(r#"SERIESSUM(2,0,1,{1,1,1})"#.into())));
    set(&mut wb, "C162", Cell::value(Value::Text(r#"SERIESSUM(2,0,1,G1:H2)"#.into())));
    set(&mut wb, "C163", Cell::value(Value::Text(r#"SERIESSUM(2,0,1,{1,"x",1})"#.into())));
    set(&mut wb, "C164", Cell::value(Value::Text(r#"SERIESSUM(0,-1,1,{1})"#.into())));
    set(&mut wb, "C165", Cell::value(Value::Text(r#"SERIESSUM(0,0,1,{1,2})"#.into())));
    set(&mut wb, "C166", Cell::value(Value::Text(r#"SERIESSUM(-2,0.5,1,{1})"#.into())));
    set(&mut wb, "C167", Cell::value(Value::Text(r#"SERIESSUM(2,1,1,E1:E3)"#.into())));
    set(&mut wb, "C168", Cell::value(Value::Text(r#"SERIESSUM(2,1,1,1)"#.into())));
    set(&mut wb, "C169", Cell::value(Value::Text(r#"SERIESSUM("2",0,1,{1})"#.into())));
    set(&mut wb, "C170", Cell::value(Value::Text(r#"LOG(8,2)"#.into())));
    set(&mut wb, "C171", Cell::value(Value::Text(r#"LOG(8,1)"#.into())));
    set(&mut wb, "C172", Cell::value(Value::Text(r#"LOG(1,1)"#.into())));
    set(&mut wb, "C173", Cell::value(Value::Text(r#"LOG(8,0.5)"#.into())));
    set(&mut wb, "C174", Cell::value(Value::Text(r#"LOG(8,-2)"#.into())));
    set(&mut wb, "C175", Cell::value(Value::Text(r#"LOG(0,2)"#.into())));
    set(&mut wb, "C176", Cell::value(Value::Text(r#"LOG(1000)"#.into())));
    set(&mut wb, "C177", Cell::value(Value::Text(r#"LOG(1E-300*1E-20)"#.into())));
    set(&mut wb, "C178", Cell::value(Value::Text(r#"LOG(2,1E-300*1E-20)"#.into())));
    set(&mut wb, "C179", Cell::value(Value::Text(r#"LOG(9E307,10)"#.into())));
    set(&mut wb, "C180", Cell::value(Value::Text(r#"ISPMT(0.1,0,10,1000)"#.into())));
    set(&mut wb, "C181", Cell::value(Value::Text(r#"ISPMT(0.1,10,10,1000)"#.into())));
    set(&mut wb, "C182", Cell::value(Value::Text(r#"ISPMT(0.1,1,0,1000)"#.into())));
    set(&mut wb, "C183", Cell::value(Value::Text(r#"ISPMT(0.1,-1,10,1000)"#.into())));
    set(&mut wb, "C184", Cell::value(Value::Text(r#"ISPMT(0.1,2.5,10,1000)"#.into())));
    set(&mut wb, "C185", Cell::value(Value::Text(r#"SLOPE(G1:G3,{1;1;1})"#.into())));
    set(&mut wb, "C186", Cell::value(Value::Text(r#"INTERCEPT(G1:G3,{1;1;1})"#.into())));
    set(&mut wb, "C187", Cell::value(Value::Text(r#"RSQ(G1:G3,{1;1;1})"#.into())));
    set(&mut wb, "C188", Cell::value(Value::Text(r#"RSQ({1;1;1},G1:G3)"#.into())));
    set(&mut wb, "C189", Cell::value(Value::Text(r#"STEYX(G1:G2,H1:H2)"#.into())));
    set(&mut wb, "C190", Cell::value(Value::Text(r#"STEYX(G1:G3,H1:H3)"#.into())));
    set(&mut wb, "C191", Cell::value(Value::Text(r#"SLOPE(E1:E10,G1:G10)"#.into())));
    set(&mut wb, "C192", Cell::value(Value::Text(r#"INTERCEPT(E1:E10,G1:G10)"#.into())));
    set(&mut wb, "C193", Cell::value(Value::Text(r#"RSQ(G1:G10,H1:H10)"#.into())));
    set(&mut wb, "C194", Cell::value(Value::Text(r#"SLOPE(G1:G3,H1:H2)"#.into())));
    set(&mut wb, "C195", Cell::value(Value::Text(r#"SLOPE({1,2,3},{1;2;3})"#.into())));
    set(&mut wb, "C196", Cell::value(Value::Text(r#"STEYX(E1:E10,G1:G10)"#.into())));
    set(&mut wb, "C197", Cell::value(Value::Text(r#"SLOPE(L1,G1)"#.into())));
    set(&mut wb, "C198", Cell::value(Value::Text(r#"INTERCEPT(1E200*G1:G3,H1:H3)"#.into())));
    set(&mut wb, "C199", Cell::value(Value::Text(r#"COLUMNS(MAKEARRAY(1,16384,LAMBDA(r,c,c)))"#.into())));
    set(&mut wb, "C200", Cell::value(Value::Text(r#"MAKEARRAY(1,16385,LAMBDA(r,c,c))"#.into())));
    set(&mut wb, "C201", Cell::value(Value::Text(r#"MAKEARRAY(1048577,1,LAMBDA(r,c,r))"#.into())));
    wb
}

#[test]
fn switch_effect_seriessum_measured() {
    let rows: &[(&str, &str, Want)] = &[
        ("B58", r#"=SWITCH(1,L1,"a",1,"b")"#, Want::Err(r#"#DIV/0!"#)),
        ("B60", r#"=SUM(SWITCH(G1:G3,4,1,0))"#, Want::Num(2.0)),
        ("B154", r#"=EFFECT(TRUE,4)"#, Want::Err(r#"#VALUE!"#)),
        ("B166", r#"=SERIESSUM(-2,0.5,1,{1})"#, Want::Num(0.0)),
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
