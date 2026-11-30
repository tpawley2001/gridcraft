//! LAMBDA optional parameters (`[y]` in the model) are saved with the file grammar's `_xlop.` declaration
//! ([MS-XLSX] 2.2.2 `lambda-parameter-name`), never as `[y]` or a bare `y`: Excel refuses a workbook whose
//! formula text holds either.

use crate::fmla::{from_file, text_to_file, to_file};
use gridcraft_model::Formula;

/// How a use of an optional parameter inside the LAMBDA body is spelled in a file.
const USE: &str = "_xlpm.";

fn file(model: &str) -> String {
    to_file(&Formula::new(model))
}

#[test]
fn optional_parameter_is_declared_with_xlop_and_used_with_its_prefix() {
    let cases = [
        ("LAMBDA(x,[y],ISOMITTED(y))(1)", format!("_xlfn.LAMBDA(_xlpm.x,_xlop.y,_xlfn.ISOMITTED({USE}y))(1)")),
        ("LAMBDA(x,[y],IF(ISOMITTED(y),x,x+y))(1,)", format!("_xlfn.LAMBDA(_xlpm.x,_xlop.y,IF(_xlfn.ISOMITTED({USE}y),_xlpm.x,_xlpm.x+{USE}y))(1,)")),
        ("LAMBDA([a],[b],a&b)()", format!("_xlfn.LAMBDA(_xlop.a,_xlop.b,{USE}a&{USE}b)()")),
        ("LET(f,LAMBDA(x,[y],ISOMITTED(y)),f(1))", format!("_xlfn.LET(_xlpm.f,_xlfn.LAMBDA(_xlpm.x,_xlop.y,_xlfn.ISOMITTED({USE}y)),_xlpm.F(1))")),
        // Case of the use doesn't matter, as for required parameters.
        ("LAMBDA(x,[Yy],x+YY)(1,2)", format!("_xlfn.LAMBDA(_xlpm.x,_xlop.Yy,_xlpm.x+{USE}YY)(1,2)")),
    ];
    for (model, want) in cases {
        let out = file(model);
        assert_eq!(out, want, "{model}");
        assert!(!out.contains('['), "{model} saved brackets: {out}");
    }
}

#[test]
fn optional_parameter_reads_back_and_is_stable() {
    for f in [
        format!("_xlfn.LAMBDA(_xlpm.x,_xlop.y,_xlfn.ISOMITTED({USE}y))(1)"),
        format!("_xlfn.LET(_xlpm.f,_xlfn.LAMBDA(_xlpm.x,_xlop.y,IF(_xlfn.ISOMITTED({USE}y),_xlpm.x*10,_xlpm.x+{USE}y)),_xlpm.F(3)+_xlpm.F(3,4))"),
    ] {
        let model = from_file(&f);
        assert!(model.contains("[y]"), "{f} read as {model}");
        assert!(!model.contains("_xl"), "{f} read as {model}");
        assert_eq!(file(&model), f, "{f} not stable");
    }
    // Either body spelling reads.
    assert_eq!(from_file("_xlfn.LAMBDA(_xlpm.x,_xlop.y,_xlfn.ISOMITTED(_xlop.y))(1)"), "LAMBDA(x,[y],ISOMITTED(y))(1)");
    assert_eq!(from_file("_xlfn.LAMBDA(_xlpm.x,_xlop.y,_xlfn.ISOMITTED(_xlpm.y))(1)"), "LAMBDA(x,[y],ISOMITTED(y))(1)");
}

#[test]
fn defined_name_lambda_with_optional_parameter() {
    let out = text_to_file("LAMBDA(x,[step],IF(ISOMITTED(step),x+1,x+step))");
    assert_eq!(out, format!("_xlfn.LAMBDA(_xlpm.x,_xlop.step,IF(_xlfn.ISOMITTED({USE}step),_xlpm.x+1,_xlpm.x+{USE}step))"));
}

#[test]
fn brackets_outside_a_lambda_declaration_are_unchanged() {
    // Table references keep their file spelling.
    assert_eq!(file("SUM(Table1[Amount])"), "SUM(Table1[Amount])");
    assert_eq!(file("LAMBDA(x,x+SUM(Table1[Amount]))(1)"), "_xlfn.LAMBDA(_xlpm.x,_xlpm.x+SUM(Table1[Amount]))(1)");
}
