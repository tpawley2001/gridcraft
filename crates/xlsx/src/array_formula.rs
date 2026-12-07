//! Legacy (pre-dynamic-array) cell formulas and implicit intersection, without evaluating.
//!
//! Excel evaluates a cell formula saved without dynamic-array metadata (no `cm` attribute) the
//! legacy way: a reference that may cover several cells, used where one value is expected, is
//! intersected with the formula's row or column, and a multi-valued result shows its top-left
//! value. Dynamic-array Excel displays such a formula with the implicit intersection operator `@`
//! inserted where that happens (Microsoft support, "Implicit intersection operator: @"). The
//! reader does the same ([`apply_legacy`]), so the dynamic-array evaluator computes the legacy
//! result; the writer ([`export`]) saves a formula that is the legacy reading of some text as
//! that text, without the implied `@` (an `@` of a single value stays, as `_xlfn.SINGLE`), and
//! gives every other formula dynamic-array metadata.
//!
//! A range is harmless in SUM, but not in SQRT or arithmetic: `SUM(A1:A3*B1:B3)` intersects both
//! operands. Legacy array-aware parameters such as SUMPRODUCT's evaluate what is inside as
//! arrays, so nothing there is intersected, except IF's condition, SWITCH's expression and match
//! values, IFS's conditions and IFERROR's and IFNA's arguments ([`Param::Single`]). The results of
//! IF, CHOOSE, SWITCH and IFS are evaluated like the call itself ([`Param::Pass`]): `SUM(SWITCH(1,1,
//! P2:P5))` sums the range. Two kinds of array are reduced to their first element with
//! `@`: the condition of an IF whose result is one value, and an array constant as a lookup
//! value. So is an array constant written as an operand of a value list (SUM's, MAX's, CONCAT's,
//! LARGE's array, N's argument) one step down: as IFERROR's or IFNA's value
//! (`SUM(IFNA({1,#N/A,3},10))` is 1, and so is `SUM(IFERROR(1/{1,0,2},10))`; a range there is
//! intersected), or as the result of an IF whose condition is one value when that IF is an
//! arithmetic operand there (`SUM(IF(TRUE,{1,2,3},0)*1)` is 1). The same IF given straight to the
//! list and array-evaluating parents (SUMPRODUCT, INDEX's array, ROWS) keep the whole array
//! (measured in Excel). This is file-format policy, not a second evaluator: unknown results are never
//! calculated.

use std::collections::HashMap;
use std::sync::Arc;

use gridcraft_core::CellRef;
use gridcraft_formula::{BinOp, Expr, RefKind, SheetSel, StructItem, UnOp};
use gridcraft_model::{Formula, Workbook};

use crate::FunctionInfo;

/// What an expression produces, as far as implicit intersection is concerned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// One value, or a reference to one cell.
    Scalar,
    /// A reference that may cover several cells.
    Ref,
    /// Several values that are not a reference.
    Array,
}

impl Kind {
    /// A reference as an array when `array` holds: the operator lifts over its cells.
    fn max_array(self, array: bool) -> Kind {
        if array && self == Kind::Ref { Kind::Array } else { self }
    }

    fn join(self, other: Kind) -> Kind {
        match (self, other) {
            (Kind::Array, _) | (_, Kind::Array) => Kind::Array,
            (Kind::Ref, _) | (_, Kind::Ref) => Kind::Ref,
            _ => Kind::Scalar,
        }
    }
}

/// How a position consumes its operand in a legacy formula.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ctx {
    /// One value: a multi-cell reference is intersected.
    Value,
    /// A reference or array as such (SUM's arguments); nested operations still take values.
    Ref,
    /// Array evaluation of everything inside (SUMPRODUCT's arguments): nothing is intersected.
    Array,
    /// A value list (MAX's, SUM's arguments) under array evaluation: operators, IF, reference
    /// functions and criteria functions still see whole ranges, but a nested function's value
    /// parameter (LEN's, ABS's, CHOOSE's values) takes one value and is intersected.
    List,
}

impl Ctx {
    /// Operators evaluate their operands as arrays.
    fn arrays(self) -> bool {
        matches!(self, Ctx::Array | Ctx::List)
    }
}
/// A function parameter's legacy evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Param {
    Value,
    /// One value even inside array evaluation: IF's condition and IFERROR's and IFNA's
    /// arguments. Legacy Excel evaluates them as arrays inside SUMPRODUCT only in a
    /// Ctrl+Shift+Enter formula, which this analysis never sees. A name's definition is still
    /// evaluated as an array throughout ([`Legacy::kind_of`]).
    Single,
    Ref,
    Array,
    /// The parameter is evaluated like the call itself (the results of IF, CHOOSE, SWITCH and IFS).
    Pass,
    /// A value read from the top-left cell of a reference, never intersected (T: Excel caches
    /// `T(H12:J12)` as T of H12 in a formula outside columns H:J). The function lifts over the
    /// cells, so the legacy result is the top-left one.
    First,
    /// An array parameter of a dynamic-array-era function: whether Excel evaluates a legacy
    /// formula there as an array is not established, so such formulas are written as dynamic.
    Uncertain,
}

/// How the writer saves a formula that neither spills nor is a legacy CSE array.
pub(crate) enum Export {
    /// As it is, without dynamic-array metadata.
    Unchanged,
    /// As this expression (the formula without its implicit `@`), without dynamic-array metadata.
    Legacy(Expr),
    /// With dynamic-array metadata: legacy evaluation would differ.
    Dynamic,
}

pub(crate) fn export(wb: &Workbook, sheet: usize, at: CellRef, formula: &Formula, functions: FunctionInfo, names: &mut NameCache) -> Export {
    let Some(expr) = formula.expr_arc().filter(|_| !crate::external::saved_as_read(formula)) else { return Export::Unchanged };
    let mut explicit = false;
    expr.walk(&mut |e| explicit |= matches!(e, Expr::Unary(UnOp::At, _)));
    let mut legacy = Legacy::new(wb, at, functions, names);
    if !explicit {
        legacy.formula(expr.as_ref().clone(), sheet);
        return if !legacy.certain {
            Export::Dynamic
        } else if !legacy.complete || legacy.inserted == 0 {
            // A formula that does not spill and needs no `@`. One the analysis cannot finish
            // reads back with at most a whole-formula `@`, which keeps its one value.
            Export::Unchanged
        } else {
            Export::Dynamic
        };
    }
    // The legacy text of the formula: each `@` legacy evaluation implies at its position is
    // dropped (the reader puts it back), and so is one of a range an edit made one cell; any other
    // `@` of a single value stays, written as `_xlfn.SINGLE` in the legacy formula as Excel does.
    legacy.explicit = true;
    let out = legacy.formula(expr.as_ref().clone(), sheet);
    if !legacy.complete || !legacy.certain {
        // A formula this analysis cannot finish or whose semantics it does not know, but that is
        // the reader's reading of some text: saved as that text. The reader adds a whole-formula
        // `@` over such formulas, or `@` where it intersects.
        let mut candidates = vec![remove_at(expr.as_ref().clone())];
        if let Expr::Unary(UnOp::At, x) = expr.as_ref() {
            candidates.insert(0, unwrap_at(x.as_ref().clone()));
        }
        for text in candidates {
            let read = self::legacy(wb, sheet, at, &Formula::from_expr(text.clone()), functions, names);
            if read.map_or(text == *expr, |f| f.expr_arc().is_some_and(|e| *e == *expr)) {
                return reads_back(text).map_or(Export::Dynamic, Export::Legacy);
            }
        }
        return Export::Dynamic;
    }
    if !legacy.foreign && legacy.inserted == 0 { reads_back(out).map_or(Export::Dynamic, Export::Legacy) } else { Export::Dynamic }
}

/// `e` without any `@` and the parentheses [`at`] adds with one.
fn remove_at(e: Expr) -> Expr {
    e.map(&mut |x| match x {
        Expr::Unary(UnOp::At, x) => unwrap_at(*x),
        other => other,
    })
}

/// Rewrites the legacy cell formulas at `cells` (model sheet index, positions) to their
/// dynamic-array reading, with `@` where Excel intersects. Runs once names and tables are loaded.
pub(crate) fn apply_legacy(wb: &mut Workbook, cells: Vec<(usize, Vec<CellRef>)>, functions: FunctionInfo) {
    // Defined names do not change during the pass: each is analysed once for all the cells.
    let mut names = NameCache::default();
    for (si, positions) in cells {
        let Some(sheet) = wb.sheet(si) else { continue };
        let mut changed = Vec::new();
        for at in positions {
            let Some(formula) = sheet.cell(at).and_then(|c| c.formula.as_deref()) else { continue };
            if let Some(f) = legacy(wb, si, at, formula, functions, &mut names) {
                changed.push((at, f));
            }
        }
        if changed.is_empty() {
            continue;
        }
        let Some(sheet) = wb.sheet_mut(si) else { continue };
        for (at, f) in changed {
            if let Some(cell) = sheet.cells.get_mut(at) {
                cell.formula = Some(Arc::new(f));
            }
        }
    }
}

/// The dynamic-array reading of a legacy formula, when it differs.
fn legacy(wb: &Workbook, sheet: usize, at: CellRef, formula: &Formula, functions: FunctionInfo, names: &mut NameCache) -> Option<Formula> {
    if formula.array.is_some() || crate::external::saved_as_read(formula) {
        return None;
    }
    let expr = formula.expr_arc()?;
    let mut legacy = Legacy::new(wb, at, functions, names);
    let out = legacy.formula(expr.as_ref().clone(), sheet);
    if legacy.certain && legacy.complete {
        if legacy.inserted == 0 {
            return None;
        }
        // Text round trip: the stored expression is exactly what the text parses to.
        if let Some(out) = reads_back(out) {
            return Some(Formula::new(&gridcraft_formula::print(&out)));
        }
        // The reading's `@` take it past the parser's nesting limit: handled as unfinished.
    }
    // An analysis that stopped at its limits, or met semantics it does not know (the array
    // arguments of dynamic-array functions, LAMBDA), leaves the formula as it was read, with only
    // the whole-formula `@` when the result may be several values: legacy Excel shows one value,
    // so the formula must not spill. When that text does not parse either, the formula stays as
    // it was read.
    let whole = matches!(expr.as_ref(), Expr::Unary(UnOp::At, _));
    let multi = legacy.top != Kind::Scalar || (legacy.certain && legacy.complete);
    (multi && !whole).then(|| self::at(expr.as_ref().clone())).and_then(reads_back).map(|e| Formula::new(&gridcraft_formula::print(&e)))
}

/// `e` when its text (the printer writes only the parentheses the expression has) reads back as
/// the same expression, so a dropped `@` never takes parentheses the text needs with it. An `@`
/// of a bare union has no such text, so its formula is saved as a dynamic one.
fn reads_back(e: Expr) -> Option<Expr> {
    gridcraft_formula::parse(&gridcraft_formula::print(&e)).is_ok_and(|p| p == e).then_some(e)
}

/// The operand of an `@` without the parentheses [`at`] adds.
fn unwrap_at(e: Expr) -> Expr {
    match e {
        Expr::Paren(p) if !bare(&p) => *p,
        other => other,
    }
}

/// `@e`, parenthesized unless `e` prints as one operand. An operand already in parentheses (the
/// file's own) gets a second pair, so [`unwrap_at`] can tell them from the ones added here.
fn at(e: Expr) -> Expr {
    let e = if bare(&e) { e } else { Expr::Paren(Box::new(e)) };
    Expr::Unary(UnOp::At, Box::new(e))
}

/// Prints as one operand of `@`: Excel shows a spill reference's `@` without parentheses
/// (`=@F4#`, `=@F5#%`).
fn bare(e: &Expr) -> bool {
    atomic(e) || matches!(e, Expr::Unary(UnOp::Spill, r) if matches!(**r, Expr::Ref(_)))
}

fn atomic(e: &Expr) -> bool {
    matches!(e, Expr::Ref(_) | Expr::Name(_) | Expr::Struct(_) | Expr::Call(..) | Expr::Array(_))
}

/// Nesting the analysis follows: the formula parser's own limit. Functions, parentheses and
/// prefix operators count one level each here as there, so any formula that parses is analysed
/// in full unless names, or levels the parser does not count (postfix `%` and `#`), take it
/// deeper; one that is not keeps its legacy reading ([`legacy`]). Operator chains do not count
/// (see [`Legacy::binary`]).
const MAX_DEPTH: usize = 256;

/// What the analysis of one defined name leaves for a later formula that refers to it.
#[derive(Clone)]
struct NameInfo {
    kind: Kind,
    /// The definition reached a one-cell reference written as a range.
    one_cell_range: bool,
    /// The analysis covered only established legacy semantics.
    certain: bool,
    /// Nodes of the per-formula budget the analysis used.
    cost: usize,
    /// Nesting below the reference that the analysis reached.
    depth: usize,
    /// Every name the analysis read, with its result (itself last): a hit records them all, as a
    /// fresh analysis does, so a later reference to one of them in the formula costs nothing.
    closure: Vec<(NameKey, Kind, bool)>,
}

/// A defined name as [`Legacy::names`] keys it: upper-case name, scope, collapsed.
type NameKey = (String, usize, bool);

/// A name into another workbook that the formula grammar does not read (`[1]Data!$B$2`, as an
/// `.xls` external name is kept): one cell there is one value, so a legacy formula using it needs no `@`.
fn linked_cell(text: &str) -> bool {
    let Some(rest) = text.strip_prefix('[') else { return false };
    let Some((_, rest)) = rest.split_once(']') else { return false };
    let Some((_, cell)) = rest.rsplit_once('!') else { return false };
    matches!(gridcraft_core::addr::parse_a1_prefix(cell), Some((.., tail)) if tail.is_empty())
}

/// Defined names analysed so far, shared by the formulas of one pass (reading a workbook, or
/// writing one) so that a name is parsed and analysed once, not once per formula that refers
/// to it. Keyed like [`Legacy::names`]. Only analyses that finished within their limits, did not
/// depend on the formula's own position and did not reuse a name the formula had already read
/// (or meet a cycle) are kept. A hit charges the budget and nesting the analysis used and records
/// every name it read, and is taken only when the formula can afford it, so a formula reads the
/// same with the cache as without it.
#[derive(Default)]
pub(crate) struct NameCache {
    map: HashMap<NameKey, NameInfo>,
    /// How many names were analysed (not found in the cache).
    pub(crate) analyses: usize,
}

/// Names kept at most: the cache is bounded even when a workbook defines a great many.
const MAX_CACHED_NAMES: usize = 65_536;

struct Legacy<'a> {
    wb: &'a Workbook,
    /// Name analyses shared with the other formulas of this pass.
    shared: &'a mut NameCache,
    /// The analysis read a structured reference without a table name, which depends on `at`.
    position_dependent: bool,
    /// The analysis reused a name this formula had already read, or met a cycle: its result
    /// leaves out what that name cost.
    reused: bool,
    /// The names read so far in this formula, in order, with their results.
    read: Vec<(NameKey, Kind, bool)>,
    /// The deepest nesting reached.
    deepest: usize,
    at: CellRef,
    functions: FunctionInfo,
    remaining: usize,
    locals: Vec<(String, Kind)>,
    /// Kinds of the names analysed so far, by upper-case name, scope and whether one-cell ranges
    /// counted as collapsed ones, with whether the definition reached a one-cell range written as
    /// a range; `None` while a name's definition is being analysed (a cycle).
    names: HashMap<(String, usize, bool), Option<(Kind, bool)>>,
    /// How many `@` were inserted.
    inserted: usize,
    /// The analysis covered only established legacy semantics.
    certain: bool,
    /// The analysis finished within its nesting and size limits.
    complete: bool,
    /// Analysing a formula that has its own `@` (see [`Legacy::explicit_at`]).
    explicit: bool,
    /// A one-cell reference written as a range (`A1:A1`, what an edit leaves of `A1:A3`) counts
    /// as one that may cover several cells, so an `@` the range had before the edit is implied.
    collapsed: bool,
    /// The analysis reached a one-cell reference written as a range, which `collapsed` changes.
    one_cell_range: bool,
    /// An explicit `@` is neither implied by legacy evaluation nor of a single value.
    foreign: bool,
    /// Analysing an expression whose rewrite is discarded (see [`Legacy::kind_of`]).
    discarded: bool,
    /// Analysing a union that is a function's single-value argument (see [`Legacy::expr`]).
    union_arg: bool,
    /// Analysing an argument that legacy Excel reduces to its first value when it is an array
    /// (see [`Legacy::call`]).
    first_of_array: bool,
    /// Analysing a one-item array constant that is INDEX's, OFFSET's or INDIRECT's single-value
    /// argument, which legacy Excel reduces to its element as it does a larger array.
    reference_position: bool,
    /// Analysing (at any depth) an argument evaluated as an array the way a dynamic-array formula is
    /// ([`array_evaluated`]): a reference function there is lifted over an array constant at its
    /// position, and FORMULATEXT/ISFORMULA over an array of references.
    array_evaluated: bool,
    /// The formula has an argument evaluated as an array ([`array_evaluated`]): a one-item array
    /// constant as a reference function's position is then lifted over throughout the formula.
    lifting: bool,
    /// Analysing the reference argument of an OFFSET whose result is read as one value (see
    /// [`Legacy::call`]).
    value_chain: bool,
    /// Analysing a reference/value-list argument (SUM's, CONCAT's), where a FILTERXML call gives
    /// only its first match (see [`Legacy::expr`]).
    first_match: bool,
    /// Analysing an arithmetic operand of a value list (SUM's argument `IF(…)*1`), where an IF with
    /// one-value condition reduces an array-constant result to its first value (see [`Legacy::call`]).
    list_operand: bool,
    /// Analysing a range argument of a criteria function (SUMIF's range, COUNTIFS' criteria
    /// ranges) evaluated as an array, where `INDIRECT` of several texts gives one reference per
    /// text (see [`Legacy::call`]).
    criteria_range: bool,
    /// The kind of the whole formula, before any whole-formula `@`.
    top: Kind,
}

impl<'a> Legacy<'a> {
    fn new(wb: &'a Workbook, at: CellRef, functions: FunctionInfo, shared: &'a mut NameCache) -> Self {
        Legacy {
            wb,
            shared,
            position_dependent: false,
            reused: false,
            read: Vec::new(),
            deepest: 0,
            at,
            functions,
            remaining: 16384,
            locals: Vec::new(),
            names: HashMap::new(),
            inserted: 0,
            certain: true,
            complete: true,
            explicit: false,
            collapsed: false,
            one_cell_range: false,
            foreign: false,
            discarded: false,
            union_arg: false,
            first_of_array: false,
            reference_position: false,
            array_evaluated: false,
            lifting: false,
            value_chain: false,
            first_match: false,
            list_operand: false,
            criteria_range: false,
            top: Kind::Scalar,
        }
    }

    /// The kind of an expression analysed only for its kind (a name's definition, INDIRECT's
    /// text), evaluated as legacy Excel evaluates a name: as an array throughout, IF's condition
    /// included. Its rewrite is discarded, so it inserts no `@` into the formula.
    fn kind_of(&mut self, e: Expr, sheet: usize, depth: usize) -> Kind {
        let outer = (std::mem::replace(&mut self.discarded, true), std::mem::replace(&mut self.explicit, false), self.inserted);
        let (_, kind) = self.expr(e, sheet, Ctx::Array, depth);
        (self.discarded, self.explicit, self.inserted) = outer;
        kind
    }

    /// The whole cell formula: a multi-valued result shows its top-left value.
    fn formula(&mut self, e: Expr, sheet: usize) -> Expr {
        let mut lifting = false;
        e.walk(&mut |x| lifting |= matches!(x, Expr::Call(name, args) if (0..args.len()).any(|i| array_evaluated(name, i))));
        self.lifting = lifting;
        let e = match e {
            Expr::Unary(UnOp::At, x) if self.explicit => return self.explicit_at(*x, sheet, Ctx::Value, 0, true).0,
            e => e,
        };
        let (e, kind) = self.expr(e, sheet, Ctx::Value, 0);
        self.top = kind;
        if kind == Kind::Array && self.certain {
            self.inserted += 1;
            at(e)
        } else {
            e
        }
    }

    /// An `@` already in the formula, at a position the analysis reads in `ctx`: analysed as its
    /// operand alone. The `@` is the one legacy evaluation implies when the analysis puts it back
    /// (that insertion is then not counted, and the `@` is dropped from the legacy text). An `@`
    /// of a single value stays, as Excel keeps it (`_xlfn.SINGLE` in a legacy formula); any other
    /// `@` makes the formula a dynamic-array one (`foreign`).
    fn explicit_at(&mut self, x: Expr, sheet: usize, ctx: Ctx, depth: usize, top: bool) -> (Expr, Kind) {
        let added = matches!(&x, Expr::Paren(p) if !bare(p));
        let operand = unwrap_at(x);
        let nested = matches!(operand, Expr::Unary(UnOp::At, _));
        let before = self.inserted;
        // A one-cell range the `@` applies to, directly or through what a name returns, may be
        // what an edit left of a larger one: when the `@` is otherwise of a single value, it is
        // implied if it is with such ranges counted as several cells. The retry's analysis is
        // kept only when it implies the `@`, and runs only when the first pass reached such a
        // range (otherwise it cannot differ).
        let retry = (!nested && !self.collapsed && matches!(operand, Expr::Ref(_) | Expr::Name(_))).then(|| operand.clone());
        let seen = std::mem::replace(&mut self.one_cell_range, false);
        let (mut y, mut kind) = self.expr(operand, sheet, ctx, depth + 1);
        let mut implied = !nested && self.inserted > before;
        let shrinkable = self.one_cell_range;
        self.one_cell_range |= seen;
        if let Some(operand) = retry.filter(|_| !implied && kind == Kind::Scalar && shrinkable) {
            let state = (self.remaining, self.certain, self.complete, self.foreign);
            self.collapsed = true;
            let (y2, kind2) = self.expr(operand, sheet, ctx, depth + 1);
            self.collapsed = false;
            if self.inserted > before {
                (y, kind, implied) = (y2, kind2, true);
            } else {
                (self.remaining, self.certain, self.complete, self.foreign) = state;
            }
        }
        match y {
            Expr::Unary(UnOp::At, inner) if implied => {
                self.inserted -= 1;
                (unwrap_at(*inner), Kind::Scalar)
            }
            y if top && kind == Kind::Array => {
                // The whole-formula `@` the reader puts back over a multi-valued result.
                self.top = kind;
                (y, Kind::Scalar)
            }
            y => {
                if kind != Kind::Scalar {
                    self.foreign = true;
                }
                let y = if added { Expr::Paren(Box::new(y)) } else { y };
                (Expr::Unary(UnOp::At, Box::new(y)), Kind::Scalar)
            }
        }
    }

    fn expr(&mut self, e: Expr, sheet: usize, ctx: Ctx, depth: usize) -> (Expr, Kind) {
        // Names can be cyclic or nest deeply; their kinds are remembered, so repeated names
        // cost one analysis each.
        self.deepest = self.deepest.max(depth);
        if depth >= MAX_DEPTH || self.remaining == 0 {
            self.complete = false;
            return (e, Kind::Array);
        }
        self.remaining -= 1;
        // The flag reaches the union through parentheses and `@`, and not its operands.
        let union_arg = std::mem::take(&mut self.union_arg);
        self.union_arg = union_arg && matches!(e, Expr::Paren(_) | Expr::Unary(UnOp::At, _));
        // The flag reaches the operand of an `@` the reader put on the argument.
        let first_of_array = std::mem::take(&mut self.first_of_array);
        self.first_of_array = first_of_array && matches!(e, Expr::Unary(UnOp::At, _));
        // The flag reaches the array constant through an `@` the reader put on it, which then
        // analyses it, and not its elements.
        let reference_position = std::mem::take(&mut self.reference_position);
        self.reference_position = reference_position && matches!(e, Expr::Unary(UnOp::At, _));
        let reference_position = reference_position && matches!(e, Expr::Array(_));
        // The flag reaches the FILTERXML call through parentheses and an `@` being checked as
        // implied, and not its arguments.
        let first_match = std::mem::take(&mut self.first_match);
        self.first_match = first_match && (matches!(e, Expr::Paren(_)) || (self.explicit && matches!(e, Expr::Unary(UnOp::At, _))));
        // The flag reaches the INDIRECT call through parentheses, and not its arguments.
        let criteria_range = std::mem::take(&mut self.criteria_range);
        self.criteria_range = criteria_range && matches!(e, Expr::Paren(_) | Expr::Call(..));
        // The flag reaches the IF call through parentheses, and not its arguments.
        let list_operand = std::mem::take(&mut self.list_operand);
        self.list_operand = list_operand && matches!(e, Expr::Paren(_) | Expr::Call(..));
        // The flag reaches the OFFSET call through parentheses, and not its arguments.
        let value_chain = std::mem::take(&mut self.value_chain);
        self.value_chain = value_chain && matches!(e, Expr::Paren(_) | Expr::Call(..));
        let (e, kind) = self.node(e, sheet, ctx, depth);
        self.union_arg = false;
        self.first_of_array = false;
        self.reference_position = false;
        self.first_match = false;
        self.list_operand = false;
        self.criteria_range = false;
        self.value_chain = false;
        // A one-item array constant as INDEX's, OFFSET's or INDIRECT's position, size or address is
        // its element, and the call still gives a reference: legacy `ISREF(OFFSET(U1,{2},0))` is
        // TRUE where the dynamic-array reading lifts OFFSET over the array (measured in Excel).
        if first_of_array && ctx == Ctx::Value && (kind == Kind::Array || reference_position) {
            // Legacy Excel evaluates the argument once, with its first (top-left) value.
            self.inserted += 1;
            return (at(e), Kind::Scalar);
        }
        if first_match && ctx == Ctx::Ref && kind == Kind::Array && matches!(&e, Expr::Call(n, _) if n == "FILTERXML") {
            // Pre-dynamic FILTERXML gives one value unless its caller evaluates the argument as an
            // array: legacy `SUM(FILTERXML(x,"//a"))` adds the first match only, where ROWS,
            // SUMPRODUCT and INDEX's array see every match (measured in Excel).
            self.inserted += 1;
            return (at(e), Kind::Scalar);
        }
        if ctx == Ctx::Value && kind == Kind::Ref {
            if matches!(e, Expr::Binary(BinOp::Union, ..)) && !union_arg {
                // A union, which only stands in parentheses, as an operand: Excel has no legacy
                // text for its `@` (it shows `(F25,F26)%`), and the operator gives #VALUE! either
                // way. A function's argument is intersected, as the function would spill it.
                return (e, Kind::Scalar);
            }
            self.inserted += 1;
            (at(e), Kind::Scalar)
        } else {
            (e, kind)
        }
    }

    fn node(&mut self, e: Expr, sheet: usize, ctx: Ctx, depth: usize) -> (Expr, Kind) {
        let inner = |wanted: Ctx| if ctx.arrays() { ctx } else { wanted };
        match e {
            Expr::Ref(r) => {
                let one_cell_range = r.range().is_single() && !matches!(r.sheet, SheetSel::Span(_, _)) && matches!(r.kind, RefKind::Range(..));
                self.one_cell_range |= one_cell_range;
                let single = r.range().is_single() && !matches!(r.sheet, SheetSel::Span(_, _)) && !(self.collapsed && one_cell_range);
                (Expr::Ref(r), if single { Kind::Scalar } else { Kind::Ref })
            }
            Expr::Array(rows) => {
                let kind = if rows.len() > 1 || rows.first().is_some_and(|r| r.len() > 1) { Kind::Array } else { Kind::Scalar };
                (Expr::Array(rows), kind)
            }
            Expr::Name(n) => {
                let kind = self.name(&n, sheet, depth);
                (Expr::Name(n), kind)
            }
            Expr::Struct(r) => {
                let table = if r.table.is_empty() {
                    self.position_dependent = true;
                    self.wb.sheet(sheet).and_then(|s| s.table_at(self.at))
                } else {
                    self.wb.table(&r.table).and_then(|(si, ti)| self.wb.sheet(si).and_then(|s| s.tables.get(ti)))
                };
                let one_row = r.specifiers.iter().any(|s| matches!(s, StructItem::ThisRow | StructItem::Headers | StructItem::Totals));
                let one_col = match (&r.col_start, &r.col_end) {
                    (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
                    (Some(_), None) => true,
                    _ => table.is_some_and(|t| t.columns.len() == 1),
                };
                (Expr::Struct(r), if one_row && one_col { Kind::Scalar } else { Kind::Ref })
            }
            Expr::Paren(x) => {
                let (x, kind) = self.expr(*x, sheet, ctx, depth + 1);
                (Expr::Paren(Box::new(x)), kind)
            }
            Expr::Unary(UnOp::At, x) if self.explicit => self.explicit_at(*x, sheet, ctx, depth, false),
            Expr::Unary(UnOp::At, x) => {
                let (x, _) = self.expr(*x, sheet, inner(Ctx::Ref), depth + 1);
                (Expr::Unary(UnOp::At, Box::new(x)), Kind::Scalar)
            }
            // A trim reference is a reference operator, like `:`.
            Expr::Unary(op @ (UnOp::Spill | UnOp::Trim(_)), x) => {
                let (x, _) = self.expr(*x, sheet, inner(Ctx::Ref), depth + 1);
                (Expr::Unary(op, Box::new(x)), Kind::Ref)
            }
            Expr::Unary(op, x) => {
                let (x, kind) = self.expr(*x, sheet, inner(Ctx::Value), depth + 1);
                (Expr::Unary(op, Box::new(x)), if kind == Kind::Scalar { Kind::Scalar } else { Kind::Array })
            }
            Expr::Binary(..) => self.binary(e, sheet, ctx, depth),
            Expr::Call(name, args) => self.call(name, args, sheet, ctx, depth + 1),
            Expr::Invoke(f, args) => {
                self.certain = false;
                (Expr::Invoke(f, args), Kind::Array)
            }
            other => (other, Kind::Scalar),
        }
    }

    fn name(&mut self, n: &str, sheet: usize, depth: usize) -> Kind {
        if let Some((_, kind)) = self.locals.iter().rev().find(|(key, _)| key.eq_ignore_ascii_case(n)) {
            return *kind;
        }
        let (scope, bare) = match n.rsplit_once('!') {
            Some((s, name)) => (self.wb.sheet_index(&gridcraft_core::unquote_sheet(s)).unwrap_or(sheet), name),
            None => (sheet, n),
        };
        if let Some(def) = self.wb.name(bare, scope) {
            let key = (bare.to_ascii_uppercase(), scope, self.collapsed);
            match self.names.get(&key) {
                Some(Some((kind, one_cell_range))) => {
                    self.reused = true;
                    self.one_cell_range |= *one_cell_range;
                    return *kind;
                }
                Some(None) => {
                    // A name defined in terms of itself has no legacy value to keep.
                    self.certain = false;
                    self.reused = true;
                    return Kind::Array;
                }
                None => {}
            }
            let reached = depth.saturating_add(1);
            // Taken only when the formula can afford it and has read none of the names it read:
            // otherwise the fresh analysis below differs (cut short, or reusing those names).
            let hit = self.shared.map.get(&key).filter(|i| {
                reached + i.depth < MAX_DEPTH && i.cost <= self.remaining && i.closure.iter().all(|(k, _, _)| !self.names.contains_key(k))
            });
            if let Some(info) = hit {
                // Charged and recorded as the analysis was: the formula reads as a fresh one does.
                self.deepest = self.deepest.max(reached + info.depth);
                self.certain &= info.certain;
                self.one_cell_range |= info.one_cell_range;
                self.remaining -= info.cost;
                for (k, kind, one_cell_range) in &info.closure {
                    self.names.insert(k.clone(), Some((*kind, *one_cell_range)));
                }
                self.read.extend(info.closure.iter().cloned());
                return info.kind;
            }
            let text = def.formula.trim_start_matches('=');
            let Ok(expr) = gridcraft_formula::parse_name(text) else {
                return if linked_cell(text) { Kind::Scalar } else { Kind::Array };
            };
            self.shared.analyses += 1;
            self.names.insert(key.clone(), None);
            // A name's own formula does not see the formula's LET variables.
            let locals = std::mem::take(&mut self.locals);
            let seen = std::mem::replace(&mut self.one_cell_range, false);
            let before = self.remaining;
            let first_read = self.read.len();
            let outer = (
                std::mem::replace(&mut self.certain, true),
                std::mem::replace(&mut self.complete, true),
                std::mem::replace(&mut self.position_dependent, false),
                std::mem::replace(&mut self.reused, false),
                std::mem::replace(&mut self.deepest, 0),
            );
            let kind = self.kind_of(expr, def.scope.unwrap_or(scope), depth + 1);
            let one_cell_range = std::mem::replace(&mut self.one_cell_range, seen);
            self.read.push((key.clone(), kind, one_cell_range));
            let cacheable = self.complete && !self.position_dependent && !self.reused;
            let info = cacheable.then(|| NameInfo {
                kind,
                one_cell_range,
                certain: self.certain,
                cost: before.saturating_sub(self.remaining),
                depth: self.deepest.saturating_sub(depth + 1),
                closure: self.read[first_read..].to_vec(),
            });
            self.certain &= outer.0;
            self.complete &= outer.1;
            self.position_dependent |= outer.2;
            self.reused |= outer.3;
            self.deepest = self.deepest.max(outer.4);
            self.one_cell_range |= one_cell_range;
            self.locals = locals;
            if let Some(info) = info.filter(|_| self.shared.map.len() < MAX_CACHED_NAMES) {
                self.shared.map.insert(key.clone(), info);
            }
            self.names.insert(key, Some((kind, one_cell_range)));
            return kind;
        }
        if self.wb.table(bare).is_some() { Kind::Ref } else { Kind::Scalar }
    }

    fn call(&mut self, name: String, args: Vec<Expr>, sheet: usize, ctx: Ctx, depth: usize) -> (Expr, Kind) {
        if name == "LET" && args.len() >= 3 {
            return self.let_(args, sheet, ctx, depth);
        }
        // An INDIRECT that is the range of a criteria function evaluated as an array (inside
        // SUMPRODUCT) takes its text as an array: SUMIF then runs once per reference, so
        // `SUMPRODUCT(SUMIF(INDIRECT(ROW(INDIRECT("1:3"))&"M!A:A"),k,INDIRECT(…&"M!H:H")))` adds
        // the SUMIF of sheets 1M, 2M and 3M, as legacy Excel computes it.
        let criteria_range = std::mem::take(&mut self.criteria_range) && ctx == Ctx::Array && name == "INDIRECT";
        let operand_of_list = std::mem::take(&mut self.list_operand) && ctx == Ctx::Value;
        // The call's result is read as one value, directly or as the reference OFFSET moves from:
        // a one-item array constant at its position is then its element even in a formula where
        // reference functions are lifted over it (`lifting`). Lifted, the call would give a
        // one-item array of references, whose one value is the same cell's.
        let read_as_value = std::mem::take(&mut self.value_chain) || ctx == Ctx::Value;
        let list_operand = operand_of_list && name == "IF";
        // SWITCH's and IFS's results as an arithmetic operand of a value list keep the whole
        // reference: legacy Excel gives `SUM(SWITCH(1,1,P2:P5)*1)` the sum of the range (measured).
        // (Only SWITCH and IFS have a result at position 1 of two arguments.)
        let whole_results = operand_of_list && result_arg(&name, 1, 2);
        let lambda_name = !(self.functions.is_builtin)(&name) && !host_function(&name) && self.wb.name(&name, sheet).is_some();
        if args.len() > 255
            || lambda_name
            || matches!(name.as_str(), "LAMBDA" | "MAP" | "REDUCE" | "SCAN" | "BYROW" | "BYCOL" | "MAKEARRAY" | "ISOMITTED")
        {
            self.certain = false;
            return (Expr::Call(name, args), Kind::Array);
        }
        let mut lifted = false;
        let count = args.len();
        let mut kinds = Vec::with_capacity(args.len());
        let mut out = Vec::with_capacity(args.len());
        for (i, arg) in args.into_iter().enumerate() {
            let param = if criteria_range && i == 0 { Param::Value } else { call_param(&name, i, count, self.functions) };
            let arg_ctx = match param {
                Param::Value | Param::Single => Ctx::Value,
                Param::Ref | Param::First => Ctx::Ref,
                Param::Pass => ctx,
                Param::Array => Ctx::Array,
                Param::Uncertain => {
                    self.certain = false;
                    Ctx::Array
                }
            };
            // A union argument, under the file's parentheses and any `@` the reader put on it.
            let mut operand = &arg;
            while let Expr::Paren(x) | Expr::Unary(UnOp::At, x) = operand {
                operand = x;
            }
            let arg_ctx = array_arg_ctx(&name, param, ctx, arg_ctx, self.discarded);
            let arg_ctx = if whole_results { whole_result_ctx(&name, i, count, arg_ctx) } else { arg_ctx };
            self.union_arg = arg_ctx == Ctx::Value && matches!(operand, Expr::Binary(BinOp::Union, ..));
            self.criteria_range = arg_ctx == Ctx::Array && criteria_range_param(&name, i);
            // IF's array-constant result, when IF is an arithmetic operand of a value list and its
            // condition is one value.
            let if_result = list_operand && i > 0 && kinds.first() == Some(&Kind::Scalar) && matches!(operand, Expr::Array(_));
            self.first_of_array = !self.discarded && arg_ctx == Ctx::Value && (if_result || reduced_to_first(&name, i, param, ctx, operand));
            self.reference_position =
                self.first_of_array && param == Param::Single && (read_as_value || !self.lifting) && one_item_array(&name, operand);
            self.value_chain = read_as_value && name == "OFFSET" && i == 0;
            let array_arg = array_evaluated(&name, i);
            self.first_match = !self.discarded && arg_ctx == Ctx::Ref && !array_arg;
            let type_intersects = name == "TYPE" && arg_ctx == Ctx::Ref && type_intersected(operand);
            let outer = self.array_evaluated;
            self.array_evaluated |= array_arg;
            let (arg, kind) = self.expr(arg, sheet, arg_ctx, depth);
            self.array_evaluated = outer;
            // TYPE intersects a multi-cell reference but keeps an array constant or a computed
            // array whole: a legacy `TYPE(P2:P5)` is TYPE of the cell in the formula's row (#VALUE!,
            // 16, outside the range), while `TYPE(P2:P5+0)` and `TYPE({1,2})` are 64 (measured in
            // Excel).
            let (arg, kind) = if type_intersects && kind == Kind::Ref {
                self.inserted += 1;
                (at(arg), Kind::Scalar)
            } else {
                (arg, kind)
            };
            // A value parameter given several values evaluates the function once per value.
            lifted |= match param {
                Param::Value | Param::Single => kind == Kind::Array || (kind == Kind::Ref && arg_ctx.arrays()),
                Param::First => kind != Kind::Scalar,
                _ => false,
            };
            kinds.push(kind);
            out.push(arg);
        }
        let first = kinds.first().copied().unwrap_or(Kind::Scalar);
        let kind = match name.as_str() {
            "IF" | "CHOOSE" if !lifted => kinds.iter().skip(1).fold(Kind::Scalar, |k, x| k.join(*x)),
            "SWITCH" | "IFS" if !lifted => results_kind(&name, &kinds, whole_results),
            // FORMULATEXT and ISFORMULA of a multi-cell reference read its top-left cell, not the
            // cell intersected with the formula's row: legacy `FORMULATEXT(L1:L3)` in row 162 is
            // L1's formula (measured in Excel). The dynamic-array reading lifts over the cells, so
            // its first value is the top-left one. Inside an argument evaluated as an array, only a
            // plain reference is read so: an array of references stays one, and
            // `ARRAYTOTEXT(FORMULATEXT(CHOOSE({1;2},U1,U3:U4)))` is `{#VALUE!;#VALUE!}` (measured).
            "FORMULATEXT" | "ISFORMULA" if first != Kind::Scalar && !ctx.arrays() && (first == Kind::Ref || !self.array_evaluated) => {
                self.inserted += 1;
                return (at(Expr::Call(name, out)), Kind::Scalar);
            }
            "ROW" | "COLUMN" => {
                if first == Kind::Scalar {
                    Kind::Scalar
                } else if ctx.arrays() {
                    Kind::Array
                } else {
                    // Outside array evaluation, ROW and COLUMN of a range give its first row or column.
                    self.inserted += 1;
                    return (at(Expr::Call(name, out)), Kind::Scalar);
                }
            }
            "INDIRECT" => match out.first() {
                Some(Expr::Text(text)) if !matches!(out.get(1), Some(Expr::Bool(false))) => match gridcraft_formula::parse(text) {
                    Ok(e) => {
                        let kind = self.kind_of(e, sheet, depth);
                        if kind == Kind::Scalar { Kind::Scalar } else { Kind::Ref }
                    }
                    Err(_) => Kind::Ref,
                },
                _ => Kind::Ref,
            },
            // CELL("width") gives the column width and whether it is the sheet's default; legacy
            // Excel keeps only the width except under array evaluation (INDEX's array parameter
            // still sees both).
            "CELL" if !lifted && ctx != Ctx::Array && cell_width(&out) => {
                self.inserted += 1;
                return (at(Expr::Call(name, out)), Kind::Scalar);
            }
            "CELL" if !lifted && cell_width(&out) => Kind::Array,
            "OFFSET" => offset_kind(&out, first, lifted),
            "INDEX" => index_kind(&out, &kinds, first, lifted),
            "XLOOKUP" if !lifted => xlookup_kind(out.get(1), out.get(2)),
            "ANCHORARRAY" | "TRIMRANGE" => Kind::Ref,
            "FILTER" | "SORT" | "SORTBY" | "UNIQUE" | "SEQUENCE" | "RANDARRAY" | "VSTACK" | "HSTACK" | "TOROW" | "TOCOL" | "WRAPROWS"
            | "WRAPCOLS" | "TAKE" | "DROP" | "CHOOSEROWS" | "CHOOSECOLS" | "EXPAND" | "GROUPBY" | "PIVOTBY" | "TRANSPOSE" | "MMULT" | "MINVERSE"
            | "MUNIT" | "FREQUENCY" | "LINEST" | "LOGEST" | "TREND" | "GROWTH" | "MODE.MULT" | "TEXTSPLIT" | "FILTERXML" => Kind::Array,
            // Every match (mode 1) or the capture groups (mode 2); the first match by default.
            "REGEXEXTRACT" => match out.get(2) {
                None | Some(Expr::Missing) => Kind::Scalar,
                Some(Expr::Number(n)) if *n == 0.0 => Kind::Scalar,
                _ => Kind::Array,
            },
            // Google Sheets' export placeholder fails with #NAME? so an outer IFERROR keeps the cached scalar.
            "__XLUDF.DUMMYFUNCTION" => Kind::Scalar,
            // A user-defined function may return a range or an array.
            n if user_function(n, self.functions) => Kind::Array,
            _ if lifted => Kind::Array,
            _ => Kind::Scalar,
        };
        (Expr::Call(name, out), kind)
    }
}

/// The parameter class of a call's argument in the context the call is evaluated in.
fn call_param(name: &str, i: usize, count: usize, functions: FunctionInfo) -> Param {
    match param(name, i, count, functions) {
        // TRANSPOSE's argument is one value in a cell formula, even under array evaluation
        // (SUMPRODUCT's, MMULT's or INDEX's array argument): a range there is intersected, so
        // `SUM(TRANSPOSE(E1:E3))` and `SUMPRODUCT(TRANSPOSE(F1:F3)*{1,1,1})` are #VALUE! in a row
        // outside the range (measured in Excel). Only a name's definition evaluates it as an
        // array ([`Legacy::kind_of`]).
        Param::Array if name == "TRANSPOSE" => Param::Single,
        p => p,
    }
}

/// Whether argument `i` of a SWITCH or IFS call with `count` arguments is one of its results.
fn result_arg(name: &str, i: usize, count: usize) -> bool {
    match name {
        "SWITCH" => i > 0 && (i.is_multiple_of(2) || i + 1 == count),
        "IFS" => !i.is_multiple_of(2),
        _ => false,
    }
}

/// The context of argument `i` of a SWITCH or IFS call that is an arithmetic operand of a value
/// list: its results keep a reference whole.
fn whole_result_ctx(name: &str, i: usize, count: usize, ctx: Ctx) -> Ctx {
    if result_arg(name, i, count) { Ctx::Ref } else { ctx }
}

/// What a SWITCH or IFS call that is not lifted produces: the join of its results, a reference
/// taken as an array when `whole` (an arithmetic operand of a value list).
fn results_kind(name: &str, kinds: &[Kind], whole: bool) -> Kind {
    let count = kinds.len();
    kinds.iter().enumerate().filter(|(i, _)| result_arg(name, *i, count)).fold(Kind::Scalar, |k, (_, x)| k.join(*x)).max_array(whole)
}

/// The context of an argument evaluated in `ctx` when the call is under array evaluation, given
/// the context `own` its parameter class gives outside it.
fn array_arg_ctx(name: &str, param: Param, ctx: Ctx, own: Ctx, discarded: bool) -> Ctx {
    if !ctx.arrays() || own == Ctx::Array {
        own
    } else if discarded || criteria_function(name) {
        // A name's definition, and a criteria function's arguments, are arrays throughout.
        if param == Param::Single && !discarded { Ctx::Value } else { Ctx::Array }
    } else if param == Param::Ref || (name == "IF" && ctx == Ctx::List) {
        // A value list under array evaluation keeps it for operators, IF and reference
        // functions, not for a nested function's value parameter: `SUMPRODUCT(MAX(E1:E3*F1:F3))`
        // multiplies the ranges, `SUMPRODUCT(MAX(LEN(G1:G3)))` and
        // `SUMPRODUCT(MAX(ABS(E1:E3-21)))` intersect them (measured in Excel).
        Ctx::List
    } else if ctx == Ctx::List && param == Param::Pass {
        // CHOOSE's values in a value list read as outside array evaluation.
        Ctx::Ref
    } else if ctx == Ctx::List || param == Param::Single {
        own
    } else {
        Ctx::Array
    }
}

/// Value-class positions legacy Excel reduces to one value even when they hold an array ([MS-XLS]
/// operand classes, observed): the condition of an IF whose result is itself one value (the
/// cell's, or a single-value parameter's or operator's), an array constant as a lookup value,
/// INDEX's, OFFSET's and INDIRECT's single-value parameters, TEXTSPLIT's text, and IFERROR's and IFNA's arguments
/// where the call's own result may be several values (SUM's or TEXTJOIN's arguments): an array
/// computed there, such as a scalar function lifted over array constants, gives its top-left
/// value. IFERROR's and IFNA's value in a value list outside array evaluation (SUM's argument) is
/// value-typed: a bare range is intersected, and an array constant or an operation on one gives its
/// first element (`SUM(IFNA(H40:H42,10))` is #VALUE! outside rows 40:42,
/// `SUM(IFERROR(1/{1,0,2},10))` is 1, measured in Excel). An array constant written as the fallback,
/// or under an array-evaluating parent (SUMPRODUCT's argument), is left as it is. Arrays elsewhere
/// still lift the function.
fn reduced_to_first(name: &str, i: usize, param: Param, ctx: Ctx, operand: &Expr) -> bool {
    match name {
        "IF" => i == 0 && ctx == Ctx::Value,
        "VLOOKUP" | "HLOOKUP" | "MATCH" | "LOOKUP" => i == 0 && matches!(operand, Expr::Array(_)),
        "INDEX" | "OFFSET" | "INDIRECT" => param == Param::Single,
        "IFERROR" | "IFNA" => matches!(ctx, Ctx::Ref | Ctx::List) && (!matches!(operand, Expr::Array(_)) || (i == 0 && ctx == Ctx::Ref)),
        // TEXTSPLIT returns an array for one text: given several, legacy Excel splits the first
        // (`ARRAYTOTEXT(TEXTSPLIT({"a,b";"c,d"},","),1)` is {"a","b"}, measured in Excel).
        "TEXTSPLIT" => i == 0,
        _ => false,
    }
}

/// Whether a legacy TYPE intersects `operand` when it is a multi-cell reference: not a union, and not
/// a spill reference (`TYPE(D1#)`, read from `TYPE(_xlfn.ANCHORARRAY(D1))`, is 64, measured in Excel).
fn type_intersected(operand: &Expr) -> bool {
    !matches!(operand, Expr::Binary(BinOp::Union, ..) | Expr::Unary(UnOp::Spill, _)) && !matches!(operand, Expr::Call(n, _) if n == "ANCHORARRAY")
}

/// Whether argument `i` of `name` is evaluated as an array the way a dynamic-array formula is
/// (ARRAYTOTEXT's array): a FILTERXML call there gives every match, and FORMULATEXT/ISFORMULA of
/// an array of references inside it lift over it. In a formula with such an argument, a reference
/// function is lifted over a one-item array constant at its position anywhere in the formula
/// unless its result is read as one value:
/// legacy `IFERROR(ARRAYTOTEXT(ISREF(OFFSET(U1,{2},0)),1),…)` is "{FALSE}" and the fallback's
/// `ERROR.TYPE(SHEET(INDIRECT({"U2"})))` is 7, where a bare `SHEET(INDIRECT({"U2"}))` is 1
/// (measured in Excel).
fn array_evaluated(name: &str, i: usize) -> bool {
    name == "ARRAYTOTEXT" && i == 0
}

/// A one-item array constant (`{2}`) as an argument of a function that returns a reference.
fn one_item_array(name: &str, operand: &Expr) -> bool {
    matches!(name, "INDEX" | "OFFSET" | "INDIRECT")
        && matches!(operand, Expr::Array(rows) if rows.len() == 1 && rows.first().is_some_and(|r| r.len() == 1))
}

/// `CELL("width", …)`, whose result is the column width and whether it is the default width.
fn cell_width(out: &[Expr]) -> bool {
    matches!(out.first(), Some(Expr::Text(t)) if t.eq_ignore_ascii_case("width"))
}

fn offset_kind(out: &[Expr], first: Kind, lifted: bool) -> Kind {
    // Omitted dimensions keep the source reference's shape; unknown dimensions might
    // become several cells on a later calculation.
    let first_multi = first != Kind::Scalar;
    let multi = if out.len() <= 3 { first_multi } else { !out.get(3).is_some_and(one) || out.get(4).map_or(first_multi, |e| !one(e)) };
    if lifted {
        Kind::Array
    } else if multi {
        Kind::Ref
    } else {
        Kind::Scalar
    }
}

fn index_kind(out: &[Expr], kinds: &[Kind], first: Kind, lifted: bool) -> Kind {
    let row = out.get(1);
    let col = out.get(2);
    let row_positive = row.is_some_and(|e| positive_index(e, kinds.get(1).copied()));
    let col_positive = col.is_some_and(|e| positive_index(e, kinds.get(2).copied()));
    let multi = !row_positive || col.is_some_and(|_| !col_positive) || (col.is_none() && !out.first().is_some_and(one_line));
    if multi {
        if first == Kind::Array { Kind::Array } else { Kind::Ref }
    } else if lifted {
        Kind::Array
    } else {
        Kind::Scalar
    }
}

impl Legacy<'_> {
    /// A binary operation. `A1+A2+…+A70` parses as a left-nested chain as deep as it is long, so
    /// the chain's left operands are walked iteratively, at the same depth; each operation still
    /// costs one node of the budget.
    fn binary(&mut self, e: Expr, sheet: usize, ctx: Ctx, depth: usize) -> (Expr, Kind) {
        let operand = |op: BinOp, node: Ctx| {
            if node.arrays() {
                node
            } else if matches!(op, BinOp::Range | BinOp::Union | BinOp::Intersect) {
                Ctx::Ref
            } else {
                Ctx::Value
            }
        };
        // (operator, right operand, the operation's context), outermost first.
        let mut spine = Vec::new();
        let mut cur = e;
        let mut cur_ctx = ctx;
        while let Expr::Binary(op, a, b) = cur {
            if !spine.is_empty() {
                // The caller's `expr` counted the outermost operation.
                if self.remaining == 0 {
                    self.complete = false;
                } else {
                    self.remaining -= 1;
                }
            }
            spine.push((op, *b, cur_ctx));
            cur_ctx = operand(op, cur_ctx);
            cur = *a;
        }
        // An arithmetic operand in a chain that is a value list's argument (`SUM(IF(…)*1)`).
        let list_operand = |op: BinOp| ctx == Ctx::Ref && matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Pow);
        self.list_operand = spine.last().is_some_and(|(op, ..)| list_operand(*op));
        let (mut acc, mut kind) = self.expr(cur, sheet, cur_ctx, depth);
        for (i, (op, b, node_ctx)) in spine.into_iter().enumerate().rev() {
            self.list_operand = list_operand(op);
            let (b, kb) = self.expr(b, sheet, operand(op, node_ctx), depth);
            let node = Expr::Binary(op, Box::new(acc), Box::new(b));
            let k = if matches!(op, BinOp::Range | BinOp::Union | BinOp::Intersect) {
                Kind::Ref
            } else if kind == Kind::Scalar && kb == Kind::Scalar {
                Kind::Scalar
            } else {
                Kind::Array
            };
            // An inner operation is an operand: `expr` would intersect it there.
            (acc, kind) = if i > 0 && node_ctx == Ctx::Value && k == Kind::Ref {
                self.inserted += 1;
                (at(node), Kind::Scalar)
            } else {
                (node, k)
            };
        }
        (acc, kind)
    }

    fn let_(&mut self, args: Vec<Expr>, sheet: usize, ctx: Ctx, depth: usize) -> (Expr, Kind) {
        let saved = self.locals.len();
        let count = args.len();
        let mut out = Vec::with_capacity(count);
        let mut pending: Option<String> = None;
        let mut kind = Kind::Scalar;
        for (i, arg) in args.into_iter().enumerate() {
            if i + 1 == count {
                let (body, k) = self.expr(arg, sheet, ctx, depth);
                out.push(body);
                kind = k;
            } else if i % 2 == 0 {
                pending = match &arg {
                    Expr::Name(n) => Some(n.clone()),
                    _ => None,
                };
                out.push(arg);
            } else {
                let value_ctx = if ctx.arrays() { ctx } else { Ctx::Ref };
                let (value, k) = self.expr(arg, sheet, value_ctx, depth);
                if let Some(n) = pending.take() {
                    self.locals.push((n, k));
                }
                out.push(value);
            }
        }
        self.locals.truncate(saved);
        (Expr::Call("LET".into(), out), kind)
    }
}

fn positive(e: &Expr) -> bool {
    matches!(e, Expr::Number(n) if *n >= 1.0)
}
fn positive_index(e: &Expr, kind: Option<Kind>) -> bool {
    // MATCH returns a one-based position or an error, never INDEX's zero whole-row selector.
    positive(e) || (matches!(e, Expr::Call(name, _) if matches!(name.as_str(), "MATCH" | "XMATCH")) && kind.is_some_and(|k| k != Kind::Ref))
}

fn one(e: &Expr) -> bool {
    matches!(e, Expr::Number(n) if *n == 1.0)
}

/// A one-column or one-row reference: INDEX with a single index picks one cell of it.
fn one_line(e: &Expr) -> bool {
    matches!(e, Expr::Ref(r) if r.range().width() == 1 || r.range().height() == 1)
}

/// Functions the calculation engine evaluates itself, whose parameters are described here
/// rather than by the function library's lifting metadata.
fn host_function(name: &str) -> bool {
    matches!(
        name,
        "IF" | "IFS"
            | "IFERROR"
            | "IFNA"
            | "CHOOSE"
            | "SWITCH"
            | "ROW"
            | "COLUMN"
            | "ROWS"
            | "COLUMNS"
            | "AREAS"
            | "ISREF"
            | "ISFORMULA"
            | "FORMULATEXT"
            | "SHEET"
            | "SHEETS"
            | "OFFSET"
            | "INDIRECT"
            | "INDEX"
            | "CELL"
            | "TRIMRANGE"
            | "SUBTOTAL"
            | "AGGREGATE"
            | "TEXT"
            | "LET"
            | "LAMBDA"
            | "ISOMITTED"
            | "MAP"
            | "REDUCE"
            | "SCAN"
            | "BYROW"
            | "BYCOL"
            | "MAKEARRAY"
            | "ANCHORARRAY"
            | "GETPIVOTDATA"
    )
}

/// Whether argument `i` of `name` is a range of a criteria function, which the calculation
/// engine evaluates once per reference when it is `INDIRECT` of several texts.
fn criteria_range_param(name: &str, i: usize) -> bool {
    criteria_function(name) && !scalar_arg(name, i)
}

/// A function matching criteria against ranges: under array evaluation, even inside a value list,
/// its criteria are evaluated as arrays (`SUMPRODUCT(COUNTIF(G1:G3,G1:G3&""))` counts each value,
/// measured in Excel).
fn criteria_function(name: &str) -> bool {
    matches!(name, "SUMIF" | "AVERAGEIF" | "COUNTIF" | "SUMIFS" | "AVERAGEIFS" | "COUNTIFS")
}

/// Not a built-in worksheet function: an add-in or VBA function.
fn user_function(name: &str, functions: FunctionInfo) -> bool {
    !host_function(name) && !(functions.is_builtin)(name)
}

/// The legacy class of argument `i` of a call to `name` with `count` arguments.
fn param(name: &str, i: usize, count: usize, functions: FunctionInfo) -> Param {
    match name {
        "IF" if i == 0 => Param::Single,
        "IFERROR" | "IFNA" => Param::Single,
        // TEXTSPLIT's text and SWITCH's expression take one value even under array evaluation:
        // legacy Excel reads `ROWS(TEXTSPLIT({"a,b";"c,d"},","))` as one split of "a,b" and
        // `ROWS(SWITCH(G1:G3,4,{1,2,3},0))` with G1:G3 intersected (#VALUE! outside its rows),
        // where the dynamic-array evaluator lifts the call (measured in Excel). Under SUM's
        // arguments an array constant still lifts SWITCH (`SUM(SWITCH({2,4},4,1,0))` is 1).
        "TEXTSPLIT" | "SWITCH" if i == 0 => Param::Single,
        "CHOOSE" if i == 0 => Param::Value,
        // SWITCH's match values and IFS's conditions are one value, like IF's condition; their
        // results (and SWITCH's trailing default) pass through like IF's: legacy Excel gives
        // `SUM(SWITCH(1,1,P2:P5))` and `AREAS(IFS(TRUE,(P2,P5)))` the whole reference (measured).
        "SWITCH" if !i.is_multiple_of(2) && i + 1 < count => Param::Single,
        "IFS" if i.is_multiple_of(2) => Param::Single,
        "IF" | "CHOOSE" | "SWITCH" | "IFS" => Param::Pass,
        "SUMPRODUCT" | "MMULT" | "MINVERSE" | "MDETERM" | "TRANSPOSE" | "FREQUENCY" | "LINEST" | "LOGEST" | "TREND" | "GROWTH" => Param::Array,
        "INDEX" if i == 0 => Param::Array,
        // INDEX's row, column and area numbers, OFFSET's offsets and size, and INDIRECT's text
        // take one value even inside SUMPRODUCT: legacy Excel reads `INDEX(H1:H3,{1,3})` as
        // INDEX(H1:H3,1) there, and `OFFSET(H1,{0,2},0)` and `INDIRECT({"H1","H3"})` as #VALUE!.
        "INDEX" if i <= 3 => Param::Single,
        "OFFSET" if (1..=4).contains(&i) => Param::Single,
        "INDIRECT" if i == 0 => Param::Single,
        // LOOKUP's vectors and AGGREGATE's array form evaluate their arguments as arrays.
        "LOOKUP" if i > 0 => Param::Array,
        "AGGREGATE" if i == 2 => Param::Array,
        // GROUPBY's and PIVOTBY's filter_array is evaluated as an array (Excel saves
        // `GROUPBY(…,E1:E10>3)` without dynamic-array metadata and filters by every row).
        "GROUPBY" if i == 6 => Param::Array,
        "PIVOTBY" if i == 9 => Param::Array,
        // ROWS and COLUMNS evaluate an expression as a whole array (`ROWS(E1:E40+0)` is 40 in a
        // legacy formula, measured in Excel).
        "ROWS" | "COLUMNS" => Param::Array,
        "ROW" | "COLUMN" | "AREAS" | "ISREF" | "ISFORMULA" | "FORMULATEXT" | "SHEET" | "SHEETS" | "TRIMRANGE" | "ANCHORARRAY" => Param::Ref,
        "CELL" | "GETPIVOTDATA" if i == 1 => Param::Ref,
        // N reads a reference like T (`N(E1:E40)` is N of E1); an expression is intersected.
        "T" => Param::First,
        "N" if i == 0 => Param::First,
        "FILTER" | "SORT" | "SORTBY" | "UNIQUE" | "VSTACK" | "HSTACK" | "TOROW" | "TOCOL" | "WRAPROWS" | "WRAPCOLS" | "TAKE" | "DROP"
        | "CHOOSEROWS" | "CHOOSECOLS" | "EXPAND" | "GROUPBY" | "PIVOTBY"
            if !scalar_arg(name, i) =>
        {
            Param::Uncertain
        }
        // A database function's field takes one value: an array there lifts the call.
        "DAVERAGE" | "DCOUNT" | "DCOUNTA" | "DGET" | "DMAX" | "DMIN" | "DPRODUCT" | "DSTDEV" | "DSTDEVP" | "DSUM" | "DVAR" | "DVARP" if i == 1 => {
            Param::Value
        }
        n if user_function(n, functions) => Param::Ref,
        n if scalar_arg(n, i) && (host_function(n) || (functions.is_scalar_arg)(n, i)) => Param::Value,
        _ => Param::Ref,
    }
}

/// Legacy reference/array-taking parameters. Other parameters consume a single value; the
/// function library's lifting metadata refines this for the functions it implements.
fn scalar_arg(name: &str, i: usize) -> bool {
    match name {
        "SUM" | "AVERAGE" | "AVERAGEA" | "MIN" | "MINA" | "MAX" | "MAXA" | "COUNT" | "COUNTA" | "COUNTBLANK" | "PRODUCT" | "SUMSQ" | "MEDIAN"
        | "MODE" | "MODE.SNGL" | "STDEV" | "STDEV.S" | "STDEV.P" | "STDEVP" | "VAR" | "VAR.S" | "VAR.P" | "VARP" | "AVEDEV" | "DEVSQ" | "GEOMEAN"
        | "HARMEAN" | "KURT" | "SKEW" | "SKEW.P" | "AND" | "OR" | "XOR" | "SUMPRODUCT" | "SUMX2MY2" | "SUMX2PY2" | "SUMXMY2" | "CORREL" | "COVAR"
        | "COVARIANCE.P" | "COVARIANCE.S" | "PEARSON" | "RSQ" | "SLOPE" | "INTERCEPT" | "STEYX" | "ROWS" | "COLUMNS" | "AREAS" | "ROW" | "COLUMN"
        | "TRANSPOSE" | "ISREF" | "MMULT" | "MINVERSE" | "MDETERM" | "FREQUENCY" | "CONCAT" | "VSTACK" | "HSTACK" | "ANCHORARRAY" => false,
        "SUMIF" | "AVERAGEIF" => i == 1,
        "COUNTIF" => i != 0,
        "SUMIFS" | "AVERAGEIFS" | "MINIFS" | "MAXIFS" => i > 0 && i.is_multiple_of(2),
        "COUNTIFS" => i % 2 == 1,
        "INDEX" | "LARGE" | "SMALL" | "PERCENTILE" | "PERCENTILE.INC" | "PERCENTILE.EXC" | "QUARTILE" | "QUARTILE.INC" | "QUARTILE.EXC" | "IRR"
        | "MIRR" | "RANK" | "RANK.EQ" | "RANK.AVG" => i != if name.starts_with("RANK") { 1 } else { 0 },
        "VLOOKUP" | "HLOOKUP" | "MATCH" | "XMATCH" => i != 1,
        "LOOKUP" | "NPV" | "XNPV" | "SUBTOTAL" => i == 0,
        "XLOOKUP" => i != 1 && i != 2,
        "XIRR" => i > 1,
        "OFFSET" => i != 0,
        "AGGREGATE" | "TEXTJOIN" => i < 2,
        "FILTER" | "SORTBY" => i > 1,
        "SORT" | "UNIQUE" | "TAKE" | "DROP" | "CHOOSECOLS" | "CHOOSEROWS" | "TOROW" | "TOCOL" | "WRAPROWS" | "WRAPCOLS" | "EXPAND" => i != 0,
        "LINEST" | "LOGEST" | "TREND" | "GROWTH" => i > 1,
        "FORECAST" | "FORECAST.LINEAR" => i == 0,
        "FORECAST.ETS" | "FORECAST.ETS.CONFINT" => i != 1 && i != 2,
        "FORECAST.ETS.SEASONALITY" | "FORECAST.ETS.STAT" => i > 1,
        _ => true,
    }
}

#[cfg(test)]
#[path = "tests/legacy_lift_under_array_parent_read.rs"]
mod legacy_lift_under_array_parent_read;

#[cfg(test)]
#[path = "tests/legacy_ref_params_read.rs"]
mod legacy_ref_params_read;

/// Kind of a legacy `XLOOKUP(key, lookup, result)`: a reference when it returns a whole row or column of
/// `result`. A one-cell lookup range runs along the result's one-row or one-column side, so the whole
/// result range (a column, or a row) is returned.
fn xlookup_kind(lookup: Option<&Expr>, result: Option<&Expr>) -> Kind {
    let (Some(Expr::Ref(lookup)), Some(Expr::Ref(result))) = (lookup, result) else {
        return Kind::Ref;
    };
    let (l, r) = (lookup.range(), result.range());
    let multi = if l.width() == 1 && l.height() == 1 {
        (r.height() == 1 && r.width() > 1) || (r.width() == 1 && r.height() > 1)
    } else if l.width() == 1 {
        r.width() > 1
    } else {
        r.height() > 1
    };
    if multi { Kind::Ref } else { Kind::Scalar }
}
