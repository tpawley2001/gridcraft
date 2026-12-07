//! Legacy formulas: formulas read from a file without dynamic-array metadata (see
//! `Formula::legacy`). Excel calculates them with implicit intersection and never spills them.
//!
//! The formula's tree is rewritten for calculation only (the stored text and tree are unchanged):
//! an implicit intersection `@` goes wherever a single value is expected, so the evaluator's `@`
//! reduces a multi-cell reference to the cell in the formula's row or column (`#VALUE!` when there
//! is none), and an array to its first value. Single values are expected
//!
//! - by the operands of the unary and binary operators (other than the reference operators `:`,
//!   `,` and space, which build references);
//! - by the parameters of functions that take a value ([`FnSpec::is_scalar_arg`], and
//!   [`value_param`] for the functions the evaluator implements itself);
//! - as the formula's result.
//!
//! A parameter that takes a reference ([`reference_param`]: MATCH's lookup_array, N's and T's
//! value) keeps a reference argument, but any other expression there is evaluated for one value.
//!
//! An argument of a parameter that takes a reference or an array (SUM's numbers, SUMPRODUCT,
//! INDEX's array, COUNTIF's range) is left as it is, so ranges and the expressions in it are
//! evaluated as arrays.
//!
//! [`FnSpec::is_scalar_arg`]: gridcraft_functions::FnSpec::is_scalar_arg

use gridcraft_formula::{BinOp, Expr, RefKind, SheetSel, UnOp};

/// Nesting past which subtrees are left as they are. The parser nests at most 256 levels (an
/// operator chain such as `A1+A2+…` is followed in a loop, not by recursion), so this only
/// bounds the stack for trees built some other way.
const MAX_DEPTH: usize = 320;

/// `expr` with implicit intersection made explicit where Excel applies it to a legacy formula.
pub(crate) fn legacy_expr(expr: &Expr) -> Expr {
    let mut lifting = false;
    expr.walk(&mut |e| lifting |= matches!(e, Expr::Call(name, args) if (0..args.len()).any(|i| array_evaluated(name, i))));
    value(expr.clone(), 0, lifting)
}

/// `e` rewritten for a place that expects a single value.
fn value(e: Expr, depth: usize, lifting: bool) -> Expr {
    if depth > MAX_DEPTH {
        return e;
    }
    match e {
        Expr::Number(_) | Expr::Text(_) | Expr::Bool(_) | Expr::Error(_) | Expr::SheetRefError(_) | Expr::Missing => e,
        Expr::Ref(ref r) if matches!(r.kind, RefKind::Cell(_)) && !matches!(r.sheet, SheetSel::Span(_, _)) => e,
        Expr::Unary(UnOp::At, _) => e,
        Expr::Unary(op @ (UnOp::Neg | UnOp::Plus | UnOp::Percent), x) => Expr::Unary(op, Box::new(value(*x, depth + 1, lifting))),
        Expr::Paren(x) => Expr::Paren(Box::new(value(*x, depth + 1, lifting))),
        Expr::Binary(op, a, b) if !is_reference_op(op) => {
            // A flat chain such as A1+A2+… nests one level per operator on its left: unwind it
            // in a loop rather than recursing once per operand.
            let mut spine = vec![(op, *b)];
            let mut left = *a;
            loop {
                match left {
                    Expr::Binary(op, a, b) if !is_reference_op(op) => {
                        spine.push((op, *b));
                        left = *a;
                    }
                    other => {
                        left = other;
                        break;
                    }
                }
            }
            let mut acc = value(left, depth + 1, lifting);
            while let Some((op, b)) = spine.pop() {
                acc = Expr::Binary(op, Box::new(acc), Box::new(value(b, depth + 1, lifting)));
            }
            acc
        }
        Expr::Call(name, args) => {
            let args = args
                .into_iter()
                .enumerate()
                .map(|(i, a)| {
                    if value_param(&name, i) || (reference_param(&name, i) && !reference(&a)) || (value_of_reference(&name) && reference(&a)) {
                        value(a, depth + 1, lifting)
                    } else if array_param(&name, i) {
                        a
                    } else {
                        // The reference OFFSET moves from, when OFFSET's result is one value, is
                        // read as one cell: a lifted one-item array of references has the same value.
                        kept(a, depth + 1, lifting && !(name == "OFFSET" && i == 0))
                    }
                })
                .collect();
            at(Expr::Call(name, args))
        }
        // References, names, structured references, array constants, the reference operators,
        // spill and trim references, and lambda calls.
        other => at(other),
    }
}

/// `e`, an argument a function takes as it is (a reference or an array), with the arguments of
/// reference parameters inside it rewritten ([`reference_param`]): `SUM(N(E1:E40+0))` sums N of
/// the formula's row. Nothing inside an array parameter is rewritten ([`array_param`]). With
/// `lifting` (the formula has an argument evaluated as an array, [`array_evaluated`]), the positions
/// of a reference function are left as they are, so the call is lifted over an array constant there.
fn kept(e: Expr, depth: usize, lifting: bool) -> Expr {
    if depth > MAX_DEPTH {
        return e;
    }
    match e {
        Expr::Call(name, args) => {
            let args = args
                .into_iter()
                .enumerate()
                .map(|(i, a)| {
                    if (reference_param(&name, i) && !reference(&a)) || (position_param(&name, i) && !lifting) {
                        value(a, depth + 1, lifting)
                    } else if array_param(&name, i) {
                        a
                    } else {
                        kept(a, depth + 1, lifting)
                    }
                })
                .collect();
            Expr::Call(name, args)
        }
        Expr::Paren(x) => Expr::Paren(Box::new(kept(*x, depth + 1, lifting))),
        Expr::Unary(op, x) => Expr::Unary(op, Box::new(kept(*x, depth + 1, lifting))),
        Expr::Binary(op, a, b) => {
            // A flat chain is unwound in a loop, as in `value`.
            let mut spine = vec![(op, *b)];
            let mut left = *a;
            while let Expr::Binary(op, a, b) = left {
                spine.push((op, *b));
                left = *a;
            }
            let mut acc = kept(left, depth + 1, lifting);
            while let Some((op, b)) = spine.pop() {
                acc = Expr::Binary(op, Box::new(acc), Box::new(kept(b, depth + 1, lifting)));
            }
            acc
        }
        other => other,
    }
}

/// Whether argument `i` of `name` is a position, size or address of a function that returns a
/// reference: one value wherever the call stands, so `ISREF(OFFSET(U1,{2},0))` is TRUE (the array
/// constant is its element and OFFSET still gives a reference) and `SHEET(INDIRECT({"U2"}))` is 1.
fn position_param(name: &str, i: usize) -> bool {
    match name {
        "INDEX" | "OFFSET" => i != 0,
        "INDIRECT" => true,
        _ => false,
    }
}

/// Whether argument `i` of `name` is evaluated as an array the way a dynamic-array formula is
/// (ARRAYTOTEXT's array). In a formula with such an argument a reference function is lifted over a
/// one-item array constant at its position, inside that argument and elsewhere in the formula, unless
/// its result is read as one value (a value parameter keeps the positions one value):
/// legacy `IFERROR(ARRAYTOTEXT(ISREF(OFFSET(U1,{2},0)),1),…)` is "{FALSE}" and the fallback's
/// `ERROR.TYPE(SHEET(INDIRECT({"U2"})))` is 7, where a bare `SHEET(INDIRECT({"U2"}))` is 1
/// (measured in Excel).
fn array_evaluated(name: &str, i: usize) -> bool {
    name == "ARRAYTOTEXT" && i == 0
}

/// Whether argument `i` of `name` evaluates what it is given as a whole array, with nothing
/// inside intersected (SUMPRODUCT's arrays, INDEX's array, LOOKUP's vectors, ROWS' array).
fn array_param(name: &str, i: usize) -> bool {
    match name {
        "SUMPRODUCT" | "MMULT" | "MINVERSE" | "MDETERM" | "TRANSPOSE" | "FREQUENCY" | "LINEST" | "LOGEST" | "TREND" | "GROWTH" | "ROWS"
        | "COLUMNS" => true,
        "INDEX" => i == 0,
        "LOOKUP" => i > 0,
        "AGGREGATE" => i == 2,
        "GROUPBY" => matches!(i, 0 | 1 | 6),
        "PIVOTBY" => matches!(i, 0 | 1 | 2 | 9),
        _ => false,
    }
}

fn at(e: Expr) -> Expr {
    Expr::Unary(UnOp::At, Box::new(e))
}

fn is_reference_op(op: BinOp) -> bool {
    matches!(op, BinOp::Range | BinOp::Union | BinOp::Intersect)
}

/// Whether argument `i` of `name` takes a reference: a reference there is kept whole (N and T read
/// its top-left cell, MATCH searches it), but any other expression is evaluated for one value, so
/// `MATCH(TRUE,E1:E40>5,0)` searches the one boolean of the formula's row (and finds nothing) and
/// `N(E1:E40+0)` is N of the formula's row.
fn reference_param(name: &str, i: usize) -> bool {
    match name {
        "MATCH" => i == 1,
        "N" | "T" => i == 0,
        _ => false,
    }
}

/// Whether `name` takes its argument as one value when it is a reference, which is then
/// intersected (`TYPE(E2:E3)` outside rows 2 and 3 is TYPE of `#VALUE!`, 16), while an array that
/// isn't a reference stays whole (`TYPE({1,2})` is 64).
fn value_of_reference(name: &str) -> bool {
    name == "TYPE"
}

/// Whether `e` evaluates to a reference: a reference, a name, the reference operators, or a
/// function that returns one.
fn reference(e: &Expr) -> bool {
    match e {
        Expr::Ref(_) | Expr::Name(_) | Expr::Struct(_) => true,
        Expr::Binary(op, _, _) => is_reference_op(*op),
        Expr::Paren(x) | Expr::Unary(UnOp::Spill | UnOp::Trim(_), x) => reference(x),
        Expr::Call(name, _) => matches!(
            name.as_str(),
            "INDEX" | "OFFSET" | "INDIRECT" | "IF" | "IFS" | "CHOOSE" | "SWITCH" | "LET" | "XLOOKUP" | "TRIMRANGE" | "ANCHORARRAY"
        ),
        _ => false,
    }
}

/// Whether argument `i` of `name` is taken as a single value (in a place that expects one).
/// The functions the evaluator implements itself are listed here; the others follow the function
/// registry's scalar parameters. Unknown functions and the LAMBDA family keep their arguments.
fn value_param(name: &str, i: usize) -> bool {
    match name {
        // The condition, and the results, which become the call's own (single) result.
        "IF" | "IFS" | "IFERROR" | "IFNA" | "CHOOSE" | "SWITCH" | "INDIRECT" | "TEXT" => true,
        // The reference parameter keeps the reference; the positions and sizes are values.
        "INDEX" | "OFFSET" => i != 0,
        "CELL" | "SUBTOTAL" => i == 0,
        // N and T read a multi-cell reference at its top-left cell, not by implicit intersection
        // (see `reference_param`).
        "N" | "T" => false,
        "AGGREGATE" => i < 2,
        "ROW" | "COLUMN" | "ROWS" | "COLUMNS" | "AREAS" | "ISREF" | "ISFORMULA" | "FORMULATEXT" | "SHEET" | "SHEETS" | "TRIMRANGE" | "LET"
        | "LAMBDA" | "ISOMITTED" | "MAP" | "REDUCE" | "SCAN" | "BYROW" | "BYCOL" | "MAKEARRAY" => false,
        // The grouping fields, the values and the filter are arrays; the other parameters follow the registry.
        "GROUPBY" if matches!(i, 0 | 1 | 6) => false,
        "PIVOTBY" if matches!(i, 0 | 1 | 2 | 9) => false,
        _ => gridcraft_functions::lookup(name).is_some_and(|spec| spec.is_scalar_arg(i)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rewritten(text: &str) -> String {
        gridcraft_formula::parse(text).map(|e| gridcraft_formula::print(&legacy_expr(&e))).unwrap_or_default()
    }

    #[test]
    fn single_values_are_expected_by_operators_value_parameters_and_the_result() {
        assert_eq!(rewritten("A1:A5"), "@A1:A5");
        assert_eq!(rewritten("A1+B1"), "A1+B1");
        assert_eq!(rewritten("A1:A5*2"), "@A1:A5*2");
        assert_eq!(rewritten("C7+G7:J7"), "C7+@G7:J7");
        assert_eq!(rewritten("SUM(A1:A5)"), "@SUM(A1:A5)");
        assert_eq!(rewritten("SUMPRODUCT(A1:A5*B1:B5)"), "@SUMPRODUCT(A1:A5*B1:B5)");
        assert_eq!(rewritten("COUNTIF(A1:A5,A1:A5>25)"), "@COUNTIF(A1:A5,@A1:A5>25)");
        assert_eq!(rewritten("INDEX(A1:B5,0,2)"), "@INDEX(A1:B5,0,2)");
        // T reads a multi-cell reference at its top-left cell, so its argument keeps the reference.
        assert_eq!(rewritten("T(A1:C1)"), "@T(A1:C1)");
        // A reference parameter keeps a reference, but an expression there is one value.
        assert_eq!(rewritten("N(E1:E40+0)"), "@N(@E1:E40+0)");
        assert_eq!(rewritten("MATCH(TRUE,E1:E40>5,0)"), "@MATCH(TRUE,@E1:E40>5,0)");
        assert_eq!(rewritten("MATCH(1,INDEX(A1:B5,0,1),0)"), "@MATCH(1,INDEX(A1:B5,0,1),0)");
        assert_eq!(rewritten("SUM(N(E1:E40+0))"), "@SUM(N(@E1:E40+0))");
        assert_eq!(rewritten("SUMPRODUCT(N(E1:E40+0))"), "@SUMPRODUCT(N(E1:E40+0))");
        // The positions and sizes of a reference function are one value wherever the call stands.
        assert_eq!(rewritten("ISREF(OFFSET(U1,{2},0))"), "@ISREF(OFFSET(U1,@{2},0))");
        assert_eq!(rewritten("SUM(INDEX(A1:B5,{1,2},1))"), "@SUM(INDEX(A1:B5,@{1,2},1))");
        // In a formula with an argument evaluated as an array, they are lifted over.
        assert_eq!(rewritten("ARRAYTOTEXT(ISREF(OFFSET(U1,{2},0)))"), "@ARRAYTOTEXT(ISREF(OFFSET(U1,{2},0)))");
        assert_eq!(rewritten("IF(ARRAYTOTEXT(1),ISREF(OFFSET(U1,{2},0)))"), "@IF(@ARRAYTOTEXT(1),@ISREF(OFFSET(U1,{2},0)))");
        // The intersection operator builds a reference, which is then intersected as a whole.
        let e = gridcraft_formula::parse("A:A B:B").map(|e| legacy_expr(&e));
        assert!(matches!(e, Ok(Expr::Unary(UnOp::At, x)) if matches!(*x, Expr::Binary(BinOp::Intersect, _, _))));
    }

    #[test]
    fn groupby_and_pivotby_take_their_fields_values_and_filter_as_arrays() {
        assert_eq!(
            rewritten("TEXTJOIN(\",\",FALSE,GROUPBY(H1:H10,E1:E10,SUM,0,0,,E1:E10>3))"),
            "@TEXTJOIN(\",\",FALSE,GROUPBY(H1:H10,E1:E10,SUM,0,0,,E1:E10>3))"
        );
        assert_eq!(rewritten("PIVOTBY(A1:A9,B1:B9,C1:C9,SUM,0,0,,0,,C1:C9>3)"), "@PIVOTBY(A1:A9,B1:B9,C1:C9,SUM,0,0,,0,,C1:C9>3)");
    }

    #[test]
    fn a_long_operator_chain_is_rewritten_without_deep_recursion() {
        let text = (1..=4000).map(|r| format!("A{r}:B{r}")).collect::<Vec<_>>().join("+");
        let Ok(e) = gridcraft_formula::parse(&text) else { return };
        let mut ats = 0;
        legacy_expr(&e).walk(&mut |x| ats += usize::from(matches!(x, Expr::Unary(UnOp::At, _))));
        assert_eq!(ats, 4000);
    }
}
