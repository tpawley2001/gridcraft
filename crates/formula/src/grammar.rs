//! The file-format formula grammar ([MS-XLSX] 2.2.2): which parsed formulas a workbook may hold.
//! Excel won't open a workbook whose formula breaks it, so typed entry refuses such a formula and
//! file import keeps its saved value instead.

use gridcraft_core::CellError;

use crate::{BinOp, Expr, UnOp};

/// Why `expr` breaks the file-format formula grammar, or `None` when it is allowed: an error
/// literal outside the grammar's list (`#SPILL!`, `#CALC!`), a constant where only a reference may
/// stand (`RANK(2,{1,2})`), and a non-name in a LET or LAMBDA name slot. Any function call counts
/// as a reference, so a formula is never refused for what a call might return.
pub fn grammar_violation(expr: &Expr) -> Option<String> {
    let mut bad: Option<String> = None;
    expr.walk(&mut |e| {
        if bad.is_some() {
            return;
        }
        match e {
            Expr::Error(err) if !error_literal_allowed(*err) => {
                bad = Some(format!("{} can't be typed in a formula", err.as_str()));
            }
            Expr::Call(name, args) => {
                // AGGREGATE's reference form (a literal function number 1-13) takes only
                // references from argument 4 on; the array form (14-19) takes `k` there.
                let ref_form = name == "AGGREGATE" && matches!(args.first(), Some(Expr::Number(n)) if (1.0..=13.0).contains(n));
                let ref_slot = |slot: usize| ref_only_slot(name, slot) || (ref_form && slot == 4);
                if let Some(i) = args.iter().enumerate().position(|(i, a)| ref_slot(i + 1) && !is_reference_expr(a)) {
                    bad = Some(format!("{name} needs a reference for argument {}", i + 1));
                } else if let Some(i) = name_slot_violation(name, args) {
                    bad = Some(format!("{name} needs a name for argument {}", i + 1));
                }
            }
            _ => {}
        }
    });
    bad
}

/// Why `expr` can't be a conditional formatting formula ([MS-XLSX] 2.2.2.2), or `None` when it
/// can: besides [`grammar_violation`], no structured reference, array constant, union or
/// intersection operator, or LAMBDA, and no range operator: `:` may only join two plain cell
/// references into one area (`$D$1:D5`, `A:A`, `1:3`, `Sheet2!A1:B2`); between any other operands
/// (`$D$1:INDEX($D:$D,ROW(D1))`, `Start:B5`, `A1:B2:C3`) it makes a workbook Excel can't open.
pub fn cf_formula_violation(expr: &Expr) -> Option<String> {
    grammar_violation(expr).or_else(|| restricted_violation(expr, false))
}

/// Why `expr` can't be a data validation formula ([MS-XLSX] 2.2.2.3), or `None` when it can: the
/// conditional formatting restrictions plus no 3-D reference (`Sheet1:Sheet2!B2`).
pub fn dv_formula_violation(expr: &Expr) -> Option<String> {
    grammar_violation(expr).or_else(|| restricted_violation(expr, true))
}

fn restricted_violation(expr: &Expr, no_3d: bool) -> Option<String> {
    use crate::SheetSel;
    let mut bad: Option<&'static str> = None;
    // A trim reference (`A1.:.B5`) wraps its own range; it is left as it is.
    let mut trimmed: Option<&Expr> = None;
    expr.walk(&mut |e| {
        if bad.is_some() {
            return;
        }
        if let Expr::Unary(UnOp::Trim(_), inner) = e {
            trimmed = Some(&**inner);
        }
        bad = match e {
            // The parser folds two plain cell references into one area, so this is `:` between
            // other operands (a call, a name, a parenthesised operand, a chain).
            Expr::Binary(BinOp::Range, ..) if !trimmed.is_some_and(|t| std::ptr::eq(t, e)) => Some("the range operator between these operands"),
            Expr::Struct(_) => Some("structured references (table references)"),
            Expr::Array(_) => Some("array constants"),
            Expr::Binary(BinOp::Union, ..) => Some("the union operator"),
            Expr::Binary(BinOp::Intersect, ..) => Some("the intersection operator"),
            Expr::Call(name, _) if name == "LAMBDA" => Some("LAMBDA functions"),
            Expr::Ref(r) if no_3d && matches!(r.sheet, SheetSel::Span(..)) => Some("references to a range of sheets"),
            Expr::SheetRefError(SheetSel::Span(..)) | Expr::LinkedRefError(SheetSel::Span(..)) if no_3d => Some("references to a range of sheets"),
            _ => None,
        };
    });
    bad.map(|what| format!("{what} can't be used here"))
}

/// The error constants the formula grammar lets a formula spell out.
fn error_literal_allowed(err: CellError) -> bool {
    use CellError as E;
    matches!(err, E::Null | E::Div0 | E::Value | E::Ref | E::Name | E::Num | E::NA | E::GettingData)
}

/// Whether argument `slot` (1-based) of a call to `name` may only hold a reference.
fn ref_only_slot(name: &str, slot: usize) -> bool {
    match name {
        "AREAS" | "COUNTBLANK" | "FORMULATEXT" | "ISFORMULA" | "PHONETIC" | "ROW" | "COLUMN" | "COUNTIF" | "OFFSET" => slot == 1,
        "DAVERAGE" | "DCOUNT" | "DCOUNTA" | "DGET" | "DMAX" | "DMIN" | "DPRODUCT" | "DSTDEV" | "DSTDEVP" | "DSUM" | "DVAR" | "DVARP" => slot == 1,
        "CELL" | "RANK" | "RANK.EQ" | "RANK.AVG" => slot == 2,
        "SUMIF" | "AVERAGEIF" => slot == 1 || slot == 3,
        "SUMIFS" | "AVERAGEIFS" | "MAXIFS" | "MINIFS" => slot == 1 || slot.is_multiple_of(2),
        "COUNTIFS" => !slot.is_multiple_of(2),
        "SUBTOTAL" => slot >= 2,
        "AGGREGATE" => slot >= 5,
        _ => false,
    }
}

/// Whether `e` is a reference expression in the grammar's sense. Every function call counts.
fn is_reference_expr(e: &Expr) -> bool {
    let mut e = e;
    // Unwrap parentheses and walk left-recursive operator chains without recursing per level.
    let mut pending = vec![];
    loop {
        while let Expr::Paren(inner) = e {
            e = inner;
        }
        let ok = match e {
            Expr::Ref(_)
            | Expr::Name(_)
            | Expr::Struct(_)
            | Expr::SheetRefError(_)
            | Expr::LinkedRefError(_)
            | Expr::Missing
            | Expr::Call(..)
            | Expr::Invoke(..)
            | Expr::Error(CellError::Ref) => true,
            Expr::Binary(BinOp::Range | BinOp::Intersect | BinOp::Union, a, b) => {
                pending.push(&**b);
                e = a;
                continue;
            }
            _ => false,
        };
        if !ok {
            return false;
        }
        match pending.pop() {
            Some(next) => e = next,
            None => return true,
        }
    }
}

/// The index of the first LET or LAMBDA name slot that doesn't hold a name.
fn name_slot_violation(name: &str, args: &[Expr]) -> Option<usize> {
    let last = args.len().checked_sub(1)?;
    match name {
        "LET" => (0..last).step_by(2).find(|&i| !matches!(args.get(i), Some(Expr::Name(_)))),
        // An optional parameter written `[x]` is left as the parser reads it.
        "LAMBDA" => (0..last).find(|&i| !matches!(args.get(i), Some(Expr::Name(_) | Expr::Struct(_) | Expr::Missing))),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cf(f: &str) -> Option<String> {
        cf_formula_violation(&crate::parse(f).unwrap())
    }
    fn dv(f: &str) -> Option<String> {
        dv_formula_violation(&crate::parse(f).unwrap())
    }

    #[test]
    fn rule_formulas_refuse_what_their_grammar_forbids() {
        for f in ["T[A]>0", "A1>MAX({1,2})", "SUM((A1,B1))>0", "SUM(A1:B3 B1:B3)>0", "LAMBDA(x,x)(A1)>0", "COUNTIF($D$1:INDEX($D:$D,ROW(D1)),D1)=1"] {
            assert!(cf(f).is_some(), "CF {f}");
            assert!(dv(f).is_some(), "DV {f}");
        }
        // Only data validation refuses a 3-D reference.
        assert!(dv("SUM(Sheet1:Sheet2!B2)>0").is_some());
        assert!(cf("SUM(Sheet1:Sheet2!B2)>0").is_none());
    }

    #[test]
    fn rule_formulas_keep_argument_commas_ranges_and_names() {
        for f in [
            "SUM(A2:A3,B2:B3)>0",
            "COUNTIF($D$1:D1,D1)=1",
            "SUM(Sheet2!A1:B2)>0",
            "SUM(A1.:.INDEX(B:B,3))>0",
            "ItemList",
            "INDIRECT(\"T[A]\")",
            "Sheet2!A1>0",
        ] {
            assert!(cf(f).is_none(), "CF {f}");
            assert!(dv(f).is_none(), "DV {f}");
        }
    }
}
