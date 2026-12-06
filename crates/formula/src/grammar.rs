//! The file-format formula grammar ([MS-XLSX] 2.2.2): which parsed formulas a workbook may hold.
//! Excel won't open a workbook whose formula breaks it, so typed entry refuses such a formula and
//! file import keeps its saved value instead.

use gridcraft_core::CellError;

use crate::{BinOp, Expr, UnOp};

/// Why `expr` breaks the file-format formula grammar, or `None` when it is allowed: an error
/// literal outside the grammar's list (`#SPILL!`, `#CALC!`), a constant where only a reference may
/// stand (`RANK(2,{1,2})`, `COUNTIF(UNIQUE(E1:E3),1)`), and a non-name in a LET or LAMBDA name
/// slot. A function call counts as a reference only when its function can return one (the
/// grammar's `ref-function-call`: CHOOSE, IF, INDEX, INDIRECT, OFFSET, and the newer TAKE, DROP,
/// XLOOKUP, LET, TRIMRANGE…) or when the name isn't a built-in worksheet function (a LAMBDA name,
/// an add-in call): a call that can't be classified is never refused.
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
            // `ref-expression ref-infix-operator ref-expression`: a reference operator needs a
            // reference on both sides (`CHOOSEROWS(A1:B6,2):B6`, `(MIN(A1:A2),A1)` are refused).
            Expr::Binary(op @ (BinOp::Range | BinOp::Union | BinOp::Intersect), a, b) if !is_reference_expr(a) || !is_reference_expr(b) => {
                let what = match op {
                    BinOp::Range => "range",
                    BinOp::Union => "union",
                    _ => "intersection",
                };
                bad = Some(format!("the {what} operator needs a reference on both sides"));
            }
            Expr::Unary(UnOp::Trim(_), inner) if !is_reference_expr(inner) => {
                bad = Some("the trim range operator needs a reference on both sides".to_string());
            }
            _ => {}
        }
    });
    bad.or_else(|| r1c1_name_violation(expr))
}

/// Why `expr` uses a name Excel reserves for R1C1 notation (`c`, `R`, `rc`, `R2C3`; see
/// [`gridcraft_core::is_r1c1_reserved_name`]), or `None` when it doesn't: such a name, alone,
/// sheet-qualified (`Sheet1!c`) or called (`c(1)`), is refused unless a LET or LAMBDA in scope
/// binds it (`LET(c,1,c)`, `LAMBDA(r,c,r)`), which the file stores as `_xlpm.c`. Excel won't open
/// a workbook whose cell, conditional formatting or data validation formula holds one, and drops
/// a defined name whose formula does. LET and LAMBDA name slots are declarations, never refused.
pub fn r1c1_name_violation(expr: &Expr) -> Option<String> {
    use std::rc::Rc;
    // The names bound where an expression stands, innermost last; shared between siblings.
    type Scope = Rc<Vec<String>>;
    let reserved = |name: &str, scope: &Scope| {
        let bare = name.rsplit_once('!').map_or(name, |(_, n)| n);
        gridcraft_core::is_r1c1_reserved_name(bare) && !scope.iter().any(|b| b.eq_ignore_ascii_case(bare))
    };
    let bound = |e: &Expr| match e {
        Expr::Name(n) => Some(n.clone()),
        // An optional LAMBDA parameter `[x]`.
        Expr::Struct(s) if s.table.is_empty() && s.specifiers.is_empty() => s.col_start.clone(),
        _ => None,
    };
    // An explicit stack: a long operator chain must not recurse once per operand.
    let mut pending: Vec<(&Expr, Scope)> = vec![(expr, Rc::new(Vec::new()))];
    while let Some((e, scope)) = pending.pop() {
        match e {
            Expr::Name(n) if reserved(n, &scope) => return Some(format!("`{n}` can't be used as a name")),
            Expr::Call(n, _) if reserved(n, &scope) => return Some(format!("`{n}` can't be used as a name")),
            Expr::Call(n, args) if n == "LET" && !args.is_empty() => {
                let last = args.len() - 1;
                let mut names = (*scope).clone();
                for (i, a) in args.iter().enumerate() {
                    if i % 2 == 0 && i < last {
                        names.extend(bound(a));
                    } else {
                        pending.push((a, Rc::new(names.clone())));
                    }
                }
            }
            Expr::Call(n, args) if n == "LAMBDA" && !args.is_empty() => {
                let last = args.len() - 1;
                let mut names = (*scope).clone();
                names.extend(args.iter().take(last).filter_map(bound));
                if let Some(body) = args.get(last) {
                    pending.push((body, Rc::new(names)));
                }
            }
            Expr::Call(_, args) => pending.extend(args.iter().map(|a| (a, scope.clone()))),
            Expr::Invoke(c, args) => {
                pending.push((c, scope.clone()));
                pending.extend(args.iter().map(|a| (a, scope.clone())));
            }
            Expr::Array(rows) => pending.extend(rows.iter().flatten().map(|a| (a, scope.clone()))),
            Expr::Unary(_, a) | Expr::Paren(a) => pending.push((a, scope)),
            Expr::Binary(_, a, b) => {
                pending.push((b, scope.clone()));
                pending.push((a, scope));
            }
            _ => {}
        }
    }
    None
}

/// Why `expr` can't be a conditional formatting formula ([MS-XLSX] 2.2.2.2), or `None` when it
/// can: besides [`grammar_violation`], no structured reference, array constant, union or
/// intersection operator, LAMBDA, or 3-D reference (`Sheet1:Sheet2!B2`; the Excel 2010 rule form,
/// [MS-XLSX] 2.6.27, forbids it too), and no range operator: `:` may only join two plain cell
/// references into one area (`$D$1:D5`, `A:A`, `1:3`, `Sheet2!A1:B2`); between any other operands
/// (`$D$1:INDEX($D:$D,ROW(D1))`, `Start:B5`, `A1:B2:C3`) it makes a workbook Excel can't open.
pub fn cf_formula_violation(expr: &Expr) -> Option<String> {
    grammar_violation(expr).or_else(|| restricted_violation(expr))
}

/// Why `expr` can't be a data validation formula ([MS-XLSX] 2.2.2.3), or `None` when it can: the
/// same restrictions as [`cf_formula_violation`].
pub fn dv_formula_violation(expr: &Expr) -> Option<String> {
    grammar_violation(expr).or_else(|| restricted_violation(expr))
}

fn restricted_violation(expr: &Expr) -> Option<String> {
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
            Expr::Ref(r) if matches!(r.sheet, SheetSel::Span(..)) => Some("references to a range of sheets"),
            Expr::SheetRefError(SheetSel::Span(..)) | Expr::LinkedRefError(SheetSel::Span(..)) => Some("references to a range of sheets"),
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

/// Whether `e` is a reference expression in the grammar's sense: a reference, a name, a call that
/// may return a reference ([`call_may_return_reference`]), a reference operator between such
/// operands, or a spill (`B1#`, `ANCHORARRAY` in files), trim (`E1.:.E9`, `TRIMRANGE`) or implicit
/// intersection (`@E1:E3`) of one.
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
            | Expr::Invoke(..)
            | Expr::Error(CellError::Ref) => true,
            Expr::Call(name, _) => call_may_return_reference(name),
            Expr::Unary(UnOp::Spill | UnOp::Trim(_) | UnOp::At, inner) => {
                e = inner;
                continue;
            }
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

/// Whether a call to `name` may stand where only a reference may: a function that can return a
/// reference, or a name that isn't a built-in worksheet function (a LAMBDA name, `_xludf.` and
/// add-in calls, an unknown name), since a call that can't be classified is never refused.
/// Measured: Excel won't open a file with TOROW, TOCOL, SORT, UNIQUE, FILTER, VSTACK, CHOOSECOLS,
/// SEQUENCE, IFERROR or ABS there, and opens one with TAKE, DROP, XLOOKUP, LET, TRIMRANGE or
/// ANCHORARRAY. As an operand of `:` it also refuses CHOOSEROWS, EXPAND, SORTBY, TRANSPOSE, WRAPROWS,
/// IFNA, LOOKUP, VLOOKUP, HLOOKUP and MAP, and opens IFS, SWITCH, IF, CHOOSE, SINGLE and a LAMBDA
/// invocation. In a reference-only slot it opens REDUCE (its accumulator can be a reference) and
/// SINGLE, and refuses SCAN, BYROW, LOOKUP, VLOOKUP, XMATCH, SORTBY, HYPERLINK and IFNA. The
/// worksheet functions GridCraft doesn't evaluate in [`UNEVALUATED_VALUE_FUNCTIONS`] are refused
/// too (measured: FIELDVALUE, STOCKHISTORY, TRANSLATE, DETECTLANGUAGE, CALL, REGISTER.ID and PY).
fn call_may_return_reference(name: &str) -> bool {
    let name = crate::normalize_function_name(name);
    matches!(
        name.as_str(),
        "CHOOSE"
            | "IF"
            | "IFS"
            | "SWITCH"
            | "INDEX"
            | "INDIRECT"
            | "OFFSET"
            | "TAKE"
            | "DROP"
            | "XLOOKUP"
            | "LET"
            | "LAMBDA"
            | "TRIMRANGE"
            | "ANCHORARRAY"
            | "REDUCE"
            | "SINGLE"
    ) || (BUILTIN_FUNCTIONS.binary_search(&name.as_str()).is_err() && UNEVALUATED_VALUE_FUNCTIONS.binary_search(&name.as_str()).is_err())
}

/// Excel worksheet functions that never return a reference but that GridCraft doesn't evaluate,
/// so they are missing from [`BUILTIN_FUNCTIONS`], sorted.
const UNEVALUATED_VALUE_FUNCTIONS: &[&str] = &["CALL", "DETECTLANGUAGE", "FIELDVALUE", "PY", "REGISTER.ID", "STOCKHISTORY", "TRANSLATE"];

/// The built-in worksheet functions, sorted: the function registry and the evaluator's own
/// functions (IF, INDEX, LET…). A test in the calc crate keeps it in step with them.
const BUILTIN_FUNCTIONS: &[&str] = &[
    "ABS",
    "ACCRINT",
    "ACCRINTM",
    "ACOS",
    "ACOSH",
    "ACOT",
    "ACOTH",
    "ADDRESS",
    "AGGREGATE",
    "AMORDEGRC",
    "AMORLINC",
    "AND",
    "ARABIC",
    "AREAS",
    "ARRAYTOTEXT",
    "ASC",
    "ASIN",
    "ASINH",
    "ATAN",
    "ATAN2",
    "ATANH",
    "AVEDEV",
    "AVERAGE",
    "AVERAGEA",
    "AVERAGEIF",
    "AVERAGEIFS",
    "BAHTTEXT",
    "BASE",
    "BESSELI",
    "BESSELJ",
    "BESSELK",
    "BESSELY",
    "BETA.DIST",
    "BETA.INV",
    "BETADIST",
    "BETAINV",
    "BIN2DEC",
    "BIN2HEX",
    "BIN2OCT",
    "BINOM.DIST",
    "BINOM.DIST.RANGE",
    "BINOM.INV",
    "BINOMDIST",
    "BITAND",
    "BITLSHIFT",
    "BITOR",
    "BITRSHIFT",
    "BITXOR",
    "BYCOL",
    "BYROW",
    "CEILING",
    "CEILING.MATH",
    "CEILING.PRECISE",
    "CELL",
    "CHAR",
    "CHIDIST",
    "CHIINV",
    "CHISQ.DIST",
    "CHISQ.DIST.RT",
    "CHISQ.INV",
    "CHISQ.INV.RT",
    "CHISQ.TEST",
    "CHITEST",
    "CHOOSE",
    "CHOOSECOLS",
    "CHOOSEROWS",
    "CLEAN",
    "CODE",
    "COLUMN",
    "COLUMNS",
    "COMBIN",
    "COMBINA",
    "COMPLEX",
    "CONCAT",
    "CONCATENATE",
    "CONFIDENCE",
    "CONFIDENCE.NORM",
    "CONFIDENCE.T",
    "CONVERT",
    "CORREL",
    "COS",
    "COSH",
    "COT",
    "COTH",
    "COUNT",
    "COUNTA",
    "COUNTBLANK",
    "COUNTIF",
    "COUNTIFS",
    "COUPDAYBS",
    "COUPDAYS",
    "COUPDAYSNC",
    "COUPNCD",
    "COUPNUM",
    "COUPPCD",
    "COVAR",
    "COVARIANCE.P",
    "COVARIANCE.S",
    "CRITBINOM",
    "CSC",
    "CSCH",
    "CUBEKPIMEMBER",
    "CUBEMEMBER",
    "CUBEMEMBERPROPERTY",
    "CUBERANKEDMEMBER",
    "CUBESET",
    "CUBESETCOUNT",
    "CUBEVALUE",
    "CUMIPMT",
    "CUMPRINC",
    "DATE",
    "DATEDIF",
    "DATESTRING",
    "DATEVALUE",
    "DAVERAGE",
    "DAY",
    "DAYS",
    "DAYS360",
    "DB",
    "DBCS",
    "DCOUNT",
    "DCOUNTA",
    "DDB",
    "DEC2BIN",
    "DEC2HEX",
    "DEC2OCT",
    "DECIMAL",
    "DEGREES",
    "DELTA",
    "DEVSQ",
    "DGET",
    "DISC",
    "DMAX",
    "DMIN",
    "DOLLAR",
    "DOLLARDE",
    "DOLLARFR",
    "DPRODUCT",
    "DROP",
    "DSTDEV",
    "DSTDEVP",
    "DSUM",
    "DURATION",
    "DVAR",
    "DVARP",
    "ECMA.CEILING",
    "EDATE",
    "EFFECT",
    "ENCODEURL",
    "EOMONTH",
    "ERF",
    "ERF.PRECISE",
    "ERFC",
    "ERFC.PRECISE",
    "ERROR.TYPE",
    "EUROCONVERT",
    "EVEN",
    "EXACT",
    "EXP",
    "EXPAND",
    "EXPON.DIST",
    "EXPONDIST",
    "F.DIST",
    "F.DIST.RT",
    "F.INV",
    "F.INV.RT",
    "F.TEST",
    "FACT",
    "FACTDOUBLE",
    "FALSE",
    "FDIST",
    "FILTER",
    "FILTERXML",
    "FIND",
    "FINDB",
    "FINV",
    "FISHER",
    "FISHERINV",
    "FIXED",
    "FLOOR",
    "FLOOR.MATH",
    "FLOOR.PRECISE",
    "FORECAST",
    "FORECAST.ETS",
    "FORECAST.ETS.CONFINT",
    "FORECAST.ETS.SEASONALITY",
    "FORECAST.ETS.STAT",
    "FORECAST.LINEAR",
    "FORMULATEXT",
    "FREQUENCY",
    "FTEST",
    "FV",
    "FVSCHEDULE",
    "GAMMA",
    "GAMMA.DIST",
    "GAMMA.INV",
    "GAMMADIST",
    "GAMMAINV",
    "GAMMALN",
    "GAMMALN.PRECISE",
    "GAUSS",
    "GCD",
    "GEOMEAN",
    "GESTEP",
    "GETPIVOTDATA",
    "GROUPBY",
    "GROWTH",
    "HARMEAN",
    "HEX2BIN",
    "HEX2DEC",
    "HEX2OCT",
    "HLOOKUP",
    "HOUR",
    "HSTACK",
    "HYPERLINK",
    "HYPGEOM.DIST",
    "HYPGEOMDIST",
    "IF",
    "IFERROR",
    "IFNA",
    "IFS",
    "IMABS",
    "IMAGE",
    "IMAGINARY",
    "IMARGUMENT",
    "IMCONJUGATE",
    "IMCOS",
    "IMCOSH",
    "IMCOT",
    "IMCSC",
    "IMCSCH",
    "IMDIV",
    "IMEXP",
    "IMLN",
    "IMLOG10",
    "IMLOG2",
    "IMPOWER",
    "IMPRODUCT",
    "IMREAL",
    "IMSEC",
    "IMSECH",
    "IMSIN",
    "IMSINH",
    "IMSQRT",
    "IMSUB",
    "IMSUM",
    "IMTAN",
    "INDEX",
    "INDIRECT",
    "INFO",
    "INT",
    "INTERCEPT",
    "INTRATE",
    "IPMT",
    "IRR",
    "ISBLANK",
    "ISERR",
    "ISERROR",
    "ISEVEN",
    "ISFORMULA",
    "ISLOGICAL",
    "ISNA",
    "ISNONTEXT",
    "ISNUMBER",
    "ISO.CEILING",
    "ISODD",
    "ISOMITTED",
    "ISOWEEKNUM",
    "ISPMT",
    "ISREF",
    "ISTEXT",
    "JIS",
    "KURT",
    "LAMBDA",
    "LARGE",
    "LCM",
    "LEFT",
    "LEFTB",
    "LEN",
    "LENB",
    "LET",
    "LINEST",
    "LN",
    "LOG",
    "LOG10",
    "LOGEST",
    "LOGINV",
    "LOGNORM.DIST",
    "LOGNORM.INV",
    "LOGNORMDIST",
    "LOOKUP",
    "LOWER",
    "MAKEARRAY",
    "MAP",
    "MATCH",
    "MAX",
    "MAXA",
    "MAXIFS",
    "MDETERM",
    "MDURATION",
    "MEDIAN",
    "MID",
    "MIDB",
    "MIN",
    "MINA",
    "MINIFS",
    "MINUTE",
    "MINVERSE",
    "MIRR",
    "MMULT",
    "MOD",
    "MODE",
    "MODE.MULT",
    "MODE.SNGL",
    "MONTH",
    "MROUND",
    "MULTINOMIAL",
    "MUNIT",
    "N",
    "NA",
    "NEGBINOM.DIST",
    "NEGBINOMDIST",
    "NETWORKDAYS",
    "NETWORKDAYS.INTL",
    "NOMINAL",
    "NORM.DIST",
    "NORM.INV",
    "NORM.S.DIST",
    "NORM.S.INV",
    "NORMDIST",
    "NORMINV",
    "NORMSDIST",
    "NORMSINV",
    "NOT",
    "NOW",
    "NPER",
    "NPV",
    "NUMBERSTRING",
    "NUMBERVALUE",
    "OCT2BIN",
    "OCT2DEC",
    "OCT2HEX",
    "ODD",
    "ODDFPRICE",
    "ODDFYIELD",
    "ODDLPRICE",
    "ODDLYIELD",
    "OFFSET",
    "OR",
    "PDURATION",
    "PEARSON",
    "PERCENTILE",
    "PERCENTILE.EXC",
    "PERCENTILE.INC",
    "PERCENTOF",
    "PERCENTRANK",
    "PERCENTRANK.EXC",
    "PERCENTRANK.INC",
    "PERMUT",
    "PERMUTATIONA",
    "PHI",
    "PHONETIC",
    "PI",
    "PIVOTBY",
    "PMT",
    "POISSON",
    "POISSON.DIST",
    "POWER",
    "PPMT",
    "PRICE",
    "PRICEDISC",
    "PRICEMAT",
    "PROB",
    "PRODUCT",
    "PROPER",
    "PV",
    "QUARTILE",
    "QUARTILE.EXC",
    "QUARTILE.INC",
    "QUOTIENT",
    "RADIANS",
    "RAND",
    "RANDARRAY",
    "RANDBETWEEN",
    "RANK",
    "RANK.AVG",
    "RANK.EQ",
    "RATE",
    "RECEIVED",
    "REDUCE",
    "REGEXEXTRACT",
    "REGEXREPLACE",
    "REGEXTEST",
    "REPLACE",
    "REPLACEB",
    "REPT",
    "RIGHT",
    "RIGHTB",
    "ROMAN",
    "ROUND",
    "ROUNDDOWN",
    "ROUNDUP",
    "ROW",
    "ROWS",
    "RRI",
    "RSQ",
    "RTD",
    "SCAN",
    "SEARCH",
    "SEARCHB",
    "SEC",
    "SECH",
    "SECOND",
    "SEQUENCE",
    "SERIESSUM",
    "SHEET",
    "SHEETS",
    "SIGN",
    "SIN",
    "SINH",
    "SKEW",
    "SKEW.P",
    "SLN",
    "SLOPE",
    "SMALL",
    "SORT",
    "SORTBY",
    "SQRT",
    "SQRTPI",
    "STANDARDIZE",
    "STDEV",
    "STDEV.P",
    "STDEV.S",
    "STDEVA",
    "STDEVP",
    "STDEVPA",
    "STEYX",
    "SUBSTITUTE",
    "SUBTOTAL",
    "SUM",
    "SUMIF",
    "SUMIFS",
    "SUMPRODUCT",
    "SUMSQ",
    "SUMX2MY2",
    "SUMX2PY2",
    "SUMXMY2",
    "SWITCH",
    "SYD",
    "T",
    "T.DIST",
    "T.DIST.2T",
    "T.DIST.RT",
    "T.INV",
    "T.INV.2T",
    "T.TEST",
    "TAKE",
    "TAN",
    "TANH",
    "TBILLEQ",
    "TBILLPRICE",
    "TBILLYIELD",
    "TDIST",
    "TEXT",
    "TEXTAFTER",
    "TEXTBEFORE",
    "TEXTJOIN",
    "TEXTSPLIT",
    "TIME",
    "TIMEVALUE",
    "TINV",
    "TOCOL",
    "TODAY",
    "TOROW",
    "TRANSPOSE",
    "TREND",
    "TRIM",
    "TRIMMEAN",
    "TRIMRANGE",
    "TRUE",
    "TRUNC",
    "TTEST",
    "TYPE",
    "UNICHAR",
    "UNICODE",
    "UNIQUE",
    "UPPER",
    "USDOLLAR",
    "VALUE",
    "VALUETOTEXT",
    "VAR",
    "VAR.P",
    "VAR.S",
    "VARA",
    "VARP",
    "VARPA",
    "VDB",
    "VLOOKUP",
    "VSTACK",
    "WEBSERVICE",
    "WEEKDAY",
    "WEEKNUM",
    "WEIBULL",
    "WEIBULL.DIST",
    "WORKDAY",
    "WORKDAY.INTL",
    "WRAPCOLS",
    "WRAPROWS",
    "XIRR",
    "XLOOKUP",
    "XMATCH",
    "XNPV",
    "XOR",
    "YEAR",
    "YEARFRAC",
    "YIELD",
    "YIELDDISC",
    "YIELDMAT",
    "Z.TEST",
    "ZTEST",
];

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
        for f in [
            "T[A]>0",
            "A1>MAX({1,2})",
            "SUM((A1,B1))>0",
            "SUM(A1:B3 B1:B3)>0",
            "LAMBDA(x,x)(A1)>0",
            "COUNTIF($D$1:INDEX($D:$D,ROW(D1)),D1)=1",
            "SUM(Sheet1:Sheet2!B2)>0",
        ] {
            assert!(cf(f).is_some(), "CF {f}");
            assert!(dv(f).is_some(), "DV {f}");
        }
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
