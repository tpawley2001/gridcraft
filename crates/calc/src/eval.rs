//! The formula evaluator.
//!
//! Expressions evaluate to [`Ev`]: a value, a reference (one or more areas, kept unresolved so
//! `ROW`, `OFFSET`, `INDEX`, `:` and friends can work on references) or a lambda. Cell reads go
//! through [`Host`], which lets the recalculation engine evaluate dirty precedents on demand.

use std::sync::Arc;

use gridcraft_core::{Array, CellError, CellRef, MAX_COLS, MAX_ROWS, RangeRef, Value, compare};
use gridcraft_formula::{BinOp, Expr, Reference, SheetSel, StructItem, StructRef, UnOp};
use gridcraft_functions::{Arg, Ctx, ImagePicture};
use gridcraft_model::{ExternalBook, ExternalName, ExternalSheet, Workbook};

mod array;
mod call;
mod format;
mod lambda;
mod reference_fns;
mod special;

use array::map_unary;
pub use array::{binary_values, binary_values_at, zip2};
pub use format::r1c1_to_a1;
pub(crate) use special::used_range_of;
pub use special::{
    DynamicReads, SPECIAL_FUNCTIONS, dynamic_reads, is_known_function, linked_parts, linked_value, precedents, resized_sum_range, takes_reference,
};
use special::{external_name, external_sheet, linked_definition_readable, linked_sheet_number};

/// Largest array a reference may expand to.
pub const MAX_CELLS: u64 = 16_000_000;
/// References up to this many cells (one whole row) are always read at their full size.
const FULL_SIZE_CELLS: u64 = 16_384;
/// Bounded references up to this many cells (one column's worth) are read at their full size too, as
/// Excel does, so their shape lines up with the arrays next to them (`D3:AZ400*B3:B400` is 398 by
/// 49 even when the data ends at column F) and their blanks count. References that run to the edge
/// of the sheet (`A:A`, `A2:A1048576`, several whole rows) and larger blocks stop at the sheet's used
/// range, so that formulas over them stay fast.
const FULL_SIZE_BOUNDED_CELLS: u64 = 1_048_576;
const MAX_DEPTH: usize = 400;
/// Areas in a linked workbook (`[2]Prices!A:A`) have sheet numbers from here up, so that they stay
/// references (`@`, INDEX, ROWS and the like see their position and size) while their cells are
/// read from the values saved with the link: see [`linked_sheet_number`]. 2^30 + 2^30 - 1 still
/// fits a 32-bit `usize` (wasm).
const LINKED_SHEETS: usize = 1 << 30;
/// Bits of a linked area's sheet number for the sheet within its workbook, and for the workbook.
const LINKED_SHEET_BITS: u32 = 16;
const LINKED_BOOK_BITS: u32 = 30 - LINKED_SHEET_BITS;
/// Lambda invocations one cell may make. A semantically bounded formula in Excel can invoke
/// its lambda at most once per cell of an array (capped here by `MAX_CELLS`), so this covers
/// every legitimate call; hostile work that grows past one dimension (a LAMBDA that recurses
/// or nest `MAP` into `MAP`) then stops at the same bound instead of squaring.
const LAMBDA_FUEL: u64 = MAX_CELLS;
/// Work one cell's formula may do: one unit per expression evaluated, per cell read from a
/// reference, per array value handed to a function, per pair of areas intersected and per
/// character of a defined name's formula parsed where the name is used. Each limit
/// above bounds one kind of step, but a compact formula could still repeat bounded steps
/// exponentially often (defined names that each use the one before twice, a computed criterion
/// whose database function reruns it, an aggregate over a large array inside every LAMBDA call).
/// Past this the formula is `#CALC!`. It is far above what a formula that reads every cell of a
/// full-size array a few times needs.
const EVAL_WORK: u64 = 16 * MAX_CELLS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Area {
    /// One sheet's part of a 3-D reference (`Sheet2:Sheet3!E1`). Excel keeps a 3-D reference
    /// apart from a union: only some functions read it (see `call::accepts_three_d_arg`); a value
    /// use is `#REF!`, a reference-taking function `#VALUE!`, a union with it `#NULL!`.
    pub three_d: bool,
    /// A TRIMRANGE result: it is still a reference, so its empty cells stay empty to COUNTA,
    /// ISBLANK or TEXTJOIN, but when IFERROR/IFNA turns it into values they become 0 (as Excel).
    pub zero_blanks: bool,
    pub sheet: usize,
    pub range: RangeRef,
}

#[derive(Clone, Debug)]
pub struct Lambda {
    pub params: Vec<String>,
    /// How many leading argument positions a call must give: the parameters up to the last one
    /// that isn't optional (`[y]`). A call may stop after these; the rest bind as omitted.
    pub required: usize,
    pub body: Expr,
    pub env: Vec<(String, Ev)>,
}

/// What the tail of a LAMBDA body came to.
enum Tail {
    Done(Ev),
    /// A call to make in place of the current one, its arguments evaluated.
    Call(Arc<Lambda>, Vec<(String, Ev)>),
}

/// A tail call can pass a closure that captures the previous one, thousands deep. Releasing the
/// chain is a loop, not a recursion, so it cannot overflow the native stack.
impl Drop for Lambda {
    fn drop(&mut self) {
        let mut pending = std::mem::take(&mut self.env);
        while let Some((_, ev)) = pending.pop() {
            if let Ev::L(l) = ev
                && let Ok(mut inner) = Arc::try_unwrap(l)
            {
                pending.append(&mut inner.env);
            }
        }
    }
}

#[derive(Clone, Debug)]
pub enum Ev {
    V(Value),
    /// Capped scalar text with the source concatenation overflow signal.
    CappedText(Arc<str>),
    R(Vec<Area>),
    L(Arc<Lambda>),
    /// A LET name or LAMBDA parameter bound to an array of references (OFFSET or INDIRECT with
    /// array arguments). Only `ref_arg` reads it as references; anywhere else it is its values.
    Refs(Arc<reference_fns::RefArray>),
}

impl From<Value> for Ev {
    fn from(v: Value) -> Self {
        Ev::V(v)
    }
}

fn err(e: CellError) -> Ev {
    Ev::V(Value::Error(e))
}

/// Whether `areas` is a 3-D reference (`Sheet2:Sheet3!E1`, see [`Area::three_d`]).
pub(crate) fn is_three_d(areas: &[Area]) -> bool {
    areas.iter().any(|a| a.three_d)
}

/// Whether `ev` is a 3-D reference.
pub(crate) fn is_three_d_ev(ev: &Ev) -> bool {
    matches!(ev, Ev::R(areas) if is_three_d(areas))
}

/// The cells a structured reference written in cell `at` of sheet `sheet` refers to, or the error
/// it evaluates to.
pub fn resolve_struct(wb: &Workbook, sheet: usize, at: CellRef, s: &StructRef) -> Result<Area, CellError> {
    let found = if s.table.is_empty() {
        wb.sheet(sheet).and_then(|sh| sh.tables.iter().position(|t| t.range.contains(at)).map(|ti| (sheet, ti)))
    } else {
        wb.table(&s.table)
    };
    let Some((si, ti)) = found else { return Err(CellError::Ref) };
    let Some(t) = wb.sheet(si).and_then(|sh| sh.tables.get(ti)) else { return Err(CellError::Ref) };
    let mut r0 = t.range.start.row;
    let mut r1 = t.range.end.row;
    let data = t.data_range();
    let items = &s.specifiers;
    if items.is_empty() || items == &[StructItem::Data] {
        match data {
            Some(d) => {
                r0 = d.start.row;
                r1 = d.end.row;
            }
            None => return Err(CellError::Ref),
        }
    } else if items.contains(&StructItem::ThisRow) {
        // "This row" only intersects the data rows: the header and total rows are #VALUE! (as Excel).
        match data {
            Some(d) if at.row >= d.start.row && at.row <= d.end.row => {}
            _ => return Err(CellError::Value),
        }
        r0 = at.row;
        r1 = at.row;
    } else if !items.contains(&StructItem::All) {
        let has = |i: StructItem| items.contains(&i);
        let hdr = t.header_row.then_some(t.range.start.row);
        let tot = t.totals_row.then_some(t.range.end.row);
        let mut lo = u32::MAX;
        let mut hi = 0;
        let mut add = |a: u32, b: u32| {
            lo = lo.min(a);
            hi = hi.max(b);
        };
        if has(StructItem::Headers) {
            match hdr {
                Some(h) => add(h, h),
                // `[#Headers],[#Data]` on a table without a header row is the data rows (as Excel).
                None if has(StructItem::Data) => {}
                None => return Err(CellError::Ref),
            }
        }
        if has(StructItem::Data)
            && let Some(d) = data
        {
            add(d.start.row, d.end.row);
        }
        if has(StructItem::Totals) {
            match tot {
                Some(h) => add(h, h),
                // `[#Data],[#Totals]` on a table without a totals row is the data rows (as Excel).
                None if has(StructItem::Data) => {}
                None => return Err(CellError::Ref),
            }
        }
        if lo > hi {
            return Err(CellError::Ref);
        }
        r0 = lo;
        r1 = hi;
    }
    let (mut c0, mut c1) = (t.range.start.col, t.range.end.col);
    if let Some(a) = &s.col_start {
        let Some(i) = t.column_index(a) else { return Err(CellError::Ref) };
        c0 = t.range.start.col + i as u32;
        c1 = c0;
        if let Some(b) = &s.col_end {
            let Some(j) = t.column_index(b) else { return Err(CellError::Ref) };
            let cj = t.range.start.col + j as u32;
            c0 = c0.min(cj);
            c1 = c1.max(cj);
        }
    }
    Ok(Area { three_d: false, zero_blanks: false, sheet: si, range: RangeRef::new(CellRef::new(r0, c0), CellRef::new(r1, c1)) })
}

/// LAMBDA calls that one formula may have in progress at once, counted the same way on every build.
/// The next call answers `#NUM!`. A countdown from 131, the deepest that `MAX_DEPTH` allows, has 132
/// calls in progress, so it still runs.
const MAX_LAMBDA_CALLS: usize = 140;

/// Tail calls one LAMBDA call may chain. They run in a loop on one native frame, so this only keeps
/// an endless tail recursion finite. Excel computes a tail countdown to 5,459 and answers `#NUM!`
/// for 5,460, which is 5,460 invocations in the chain.
const MAX_TAIL_CALLS: usize = 5460;

/// Native stack, in bytes, that one formula's evaluation may use below its first `eval`. Past it,
/// `eval` answers `#NUM!`. It guards the stack and leaves 128 KiB of a 1 MiB thread for the frames
/// above the formula. A cell that another cell's formula computes on demand shares the budget of the
/// outermost formula ([`Host::stack_top`]).
const STACK_BUDGET: usize = 896 * 1024;

/// The address of a local variable, which shows how far down the native stack this call is.
#[inline(always)]
pub(crate) fn stack_position() -> usize {
    let marker = 0u8;
    std::hint::black_box(&marker) as *const u8 as usize
}

/// What the evaluator needs from its surroundings.
pub trait Host {
    fn workbook(&self) -> &Workbook;
    /// The current value of a cell (evaluating it first if it is dirty).
    fn cell_value(&mut self, sheet: usize, c: CellRef) -> Value;
    fn now_serial(&self) -> f64;
    fn random(&mut self) -> f64;
    /// Called when a volatile or dynamic-reference function is used.
    fn note_volatile(&mut self) {}
    /// Called when a formula uses a linked workbook's name whose definition can't be calculated
    /// from the values saved with the link (no definition, `#REF!`, or sheets, names or tables
    /// the link didn't save). Excel keeps showing the value it saved for such a formula, since
    /// linked values only change when the link is updated; hosts that hold that value use it.
    fn note_unknown_link(&mut self) {}
    /// The spill range of the dynamic array anchored at `anchor` (`None`: it doesn't spill).
    fn spill_range(&mut self, sheet: usize, anchor: CellRef) -> Option<RangeRef> {
        self.workbook().sheet(sheet)?.spill_ranges.get(&anchor).copied()
    }
    /// Values of a block, row-major. Hosts can override with a sparse fast path.
    fn range_values(&mut self, sheet: usize, range: RangeRef) -> Vec<Value> {
        range.iter().map(|c| self.cell_value(sheet, c)).collect()
    }
    /// Finds the smallest rectangle covering the non-empty cells of a block without reading its
    /// full grid. The outer `None` leaves the read to `range_values`. `Some(None)` means all blank.
    fn range_nonempty_bounds(&mut self, _sheet: usize, _range: RangeRef) -> Option<Option<RangeRef>> {
        None
    }
    /// The sheet's used range ([`used_range_of`]). Hosts that keep the workbook unchanged while
    /// evaluating can remember it.
    fn used_range(&mut self, sheet: usize) -> Option<RangeRef> {
        used_range_of(self.workbook(), sheet)
    }
    /// Calls `f` on each stored value of a block, row-major (formula cells evaluated first),
    /// until `f` returns false. `false` when this host can't (callers use `range_values`).
    fn visit_range(&mut self, _sheet: usize, _range: RangeRef, _f: &mut dyn FnMut(&Value) -> bool) -> bool {
        false
    }
    /// The running sum (its total and last addition, for `SUM`'s snap to zero) and count of the
    /// numbers in a block that holds nothing but constants (no formula, error or spilled value), added row-major from `0.0` exactly as `visit_range` would hand
    /// them over. `None`: the block isn't like that, or this host can't tell.
    fn range_sum(&mut self, _sheet: usize, _range: RangeRef) -> Option<(gridcraft_core::arith::RunningSum, u64)> {
        None
    }
    /// While a formula is calculated on demand inside another one: `stack_position()` where the
    /// outermost one started, which the stack budget is counted from.
    fn stack_top(&self) -> Option<usize> {
        None
    }
    /// Called when a formula's evaluation runs past the stack budget.
    fn stack_exhausted(&mut self) {}
    /// The response for WEBSERVICE (`url` is already checked: http or https, at most 2048
    /// characters). `None` when this host has no fetcher or the request fails.
    fn web_get(&mut self, _url: &str) -> Option<String> {
        None
    }
    /// The encoded picture for IMAGE (`url` is already checked: https, at most 2048 characters).
    /// `#BLOCKED!` when this host has no fetcher.
    fn image_get(&mut self, _url: &str) -> Result<Vec<u8>, CellError> {
        Err(CellError::Blocked)
    }
    /// A picture IMAGE produced in the cell at `sheet`/`at`.
    fn set_image(&mut self, _sheet: usize, _at: CellRef, _picture: ImagePicture) {}
}

pub struct Evaluator<'h> {
    pub host: &'h mut dyn Host,
    pub sheet: usize,
    pub at: CellRef,
    env: Vec<(String, Ev)>,
    depth: usize,
    /// LAMBDA calls in progress.
    calls: usize,
    /// `stack_position()` at the outermost `eval`.
    stack_top: usize,
    /// Lambda invocations this cell still has left. Every call spends one charge, so a
    /// compact hostile formula (a LAMBDA that calls itself, nested `MAP`s over big arrays)
    /// runs out of work after the same number of calls that a legitimately wide one could
    /// make, instead of an amount of work that squares with array nesting (#2382).
    fuel: u64,
    /// Work this cell still has left (see [`EVAL_WORK`]), shared by every branch of the formula
    /// and by the formulas it computes on the way (names, computed criteria).
    work: u64,
    /// A spend found too little work left. A spend that leaves exactly nothing is fine, so this
    /// can't be told from `work` alone; a database function checks it after its computed
    /// criteria ran, whose failures it can't otherwise see.
    exhausted: bool,
    /// Computed criteria being evaluated, outermost first: one that is reached again from inside
    /// itself counts as not met instead of repeating its work at every level.
    active_criteria: Vec<(usize, CellRef)>,
    /// Set by `eval_root` just before it evaluates a root `+`/`-`: that operation (and only it)
    /// snaps a near-cancellation to 0. `binary` takes it before evaluating its operands.
    snap_root: bool,
    /// Set just before a REDUCE call that is directly the argument of a scalar parameter; REDUCE
    /// takes it, and a multi-cell reference its LAMBDA returns is then read by implicit
    /// intersection rather than handed on whole.
    scalar_reduce: bool,
    /// Whether the function whose arguments are being read takes a 3-D reference where it takes a
    /// reference (SUM, LET, ...: see `call::accepts_three_d`). Set by `call` for its own
    /// arguments; the reference parameters (`ref_arg`, `ref_param`) read a 3-D reference as
    /// #VALUE! when it is not set.
    three_d_ok: bool,
    /// Defined names whose formulas are being evaluated, outermost first, as (scope, name). A
    /// name reached again from inside its own formula is #NAME? (as Excel). A LAMBDA call starts
    /// a fresh frame at `names_base`, so a recursive lambda bound to a name still recurses.
    names: Vec<(Option<usize>, String)>,
    names_base: usize,
}

struct FnCtx<'a, 'h> {
    ev: &'a mut Evaluator<'h>,
    /// The criteria argument of a database function, when it is a reference.
    criteria: Option<Area>,
    /// The LAMBDA given as the function argument of GROUPBY/PIVOTBY.
    lambda: Option<Arc<Lambda>>,
    capped_text: bool,
}

impl Ctx for FnCtx<'_, '_> {
    fn note_capped_text(&mut self) {
        self.capped_text = true;
    }
    fn date_system(&self) -> gridcraft_core::DateSystem {
        self.ev.host.workbook().date_system
    }
    fn now_serial(&self) -> f64 {
        self.ev.host.now_serial()
    }
    fn random(&mut self) -> f64 {
        self.ev.host.random()
    }
    /// Excel's "formula as criteria": the formula is written for the first record, so its relative
    /// references move down to `record`'s row, and the database's labels name its fields.
    /// Known gap: the shifted references are not dependencies of the calling cell. One that lands
    /// outside both the database and the criteria cell's own precedents (say `=G2<H2` with column H
    /// outside the database) is read here but not tracked, so editing that cell doesn't recalculate
    /// the D-function until something else does.
    fn computed_criterion(&mut self, row: usize, col: usize, db: &Array, record: usize) -> Option<bool> {
        let area = self.criteria?;
        let at = area.range.start.offset(row as i64, col as i64).filter(|c| area.range.contains(*c))?;
        if self.ev.active_criteria.contains(&(area.sheet, at)) {
            return Some(false);
        }
        let expr = self.ev.host.workbook().sheet(area.sheet)?.cell(at)?.formula.as_ref()?.expr_arc()?;
        let shifted = gridcraft_formula::adjust::shift_relative((*expr).clone(), record as i64 - 1, 0);
        let env = (0..db.cols)
            .filter_map(|c| match db.get(0, c) {
                Some(Value::Text(t)) if !t.trim().is_empty() => {
                    Some((t.trim().to_string(), Ev::V(db.get(record, c).cloned().unwrap_or(Value::Empty))))
                }
                _ => None,
            })
            .collect();
        let mut ev = Evaluator {
            host: &mut *self.ev.host,
            sheet: area.sheet,
            at,
            env,
            depth: self.ev.depth,
            calls: self.ev.calls,
            stack_top: self.ev.stack_top,
            fuel: self.ev.fuel,
            work: self.ev.work,
            exhausted: false,
            active_criteria: std::mem::take(&mut self.ev.active_criteria),
            snap_root: false,
            scalar_reduce: false,
            three_d_ok: true,
            names: Vec::new(),
            names_base: 0,
        };
        ev.active_criteria.push((area.sheet, at));
        let v = matches!(ev.value(&shifted).scalar().to_bool(), Ok(true));
        // The child's spend counts against this cell's budget.
        self.ev.fuel = ev.fuel;
        self.ev.work = ev.work;
        self.ev.exhausted |= ev.exhausted;
        let mut active = std::mem::take(&mut ev.active_criteria);
        active.pop();
        self.ev.active_criteria = active;
        Some(v)
    }
    fn web_get(&mut self, url: &str) -> Option<String> {
        self.ev.host.web_get(url)
    }
    fn image_get(&mut self, url: &str) -> Result<Vec<u8>, CellError> {
        self.ev.host.image_get(url)
    }
    fn set_image(&mut self, picture: ImagePicture) {
        let (sheet, at) = (self.ev.sheet, self.ev.at);
        self.ev.host.set_image(sheet, at, picture);
    }
    fn exhausted(&self) -> bool {
        self.ev.exhausted
    }
    fn has_lambda(&self) -> bool {
        self.lambda.is_some()
    }
    /// A LAMBDA must give one value per group; an array result is #CALC!.
    fn call_lambda(&mut self, arg: Value) -> Option<Value> {
        let l = self.lambda.clone()?;
        let [p] = l.params.as_slice() else { return Some(Value::Error(CellError::Value)) };
        let r = self.ev.call_lambda_values(&l, vec![(p.clone(), Ev::V(arg))]);
        Some(match self.ev.deref(r) {
            Value::Array(a) if a.data.len() != 1 => Value::Error(CellError::Calc),
            v => v.scalar(),
        })
    }
}

impl<'h> Evaluator<'h> {
    pub fn new(host: &'h mut dyn Host, sheet: usize, at: CellRef) -> Self {
        Evaluator {
            host,
            sheet,
            at,
            env: Vec::new(),
            depth: 0,
            calls: 0,
            stack_top: 0,
            fuel: LAMBDA_FUEL,
            work: EVAL_WORK,
            exhausted: false,
            active_criteria: Vec::new(),
            snap_root: false,
            scalar_reduce: false,
            three_d_ok: true,
            names: Vec::new(),
            names_base: 0,
        }
    }

    /// Gives this evaluation `work` units instead of [`EVAL_WORK`] (never more than that).
    pub fn with_work(mut self, work: u64) -> Self {
        self.work = work.min(EVAL_WORK);
        self
    }

    /// Whether a spend found too little work left (the formula stopped with `#CALC!`).
    pub fn is_exhausted(&self) -> bool {
        self.exhausted
    }

    /// Spends `units` of this cell's work; `false` (and nothing left) when there isn't enough.
    pub(crate) fn spend(&mut self, units: u64) -> bool {
        match self.work.checked_sub(units) {
            Some(w) => {
                self.work = w;
                true
            }
            None => {
                self.work = 0;
                self.exhausted = true;
                false
            }
        }
    }

    /// Charges the values of an array (one unit per value; one for anything else).
    pub(crate) fn spend_on(&mut self, v: &Value) -> bool {
        match v {
            Value::Array(a) => self.spend(a.data.len() as u64),
            _ => self.spend(1),
        }
    }

    /// Evaluates to a value (references are dereferenced; multi-cell → array).
    pub fn value(&mut self, e: &Expr) -> Value {
        let ev = self.eval(e);
        self.deref(ev)
    }

    /// The value of a whole cell formula: as [`Self::value`], with Excel's snap to zero on a root
    /// `+`/`-` (see [`Self::eval_root`]). A finished number smaller in size than the smallest
    /// normal double is held as 0, as Excel holds it (`=EXP(-720)` is 0).
    pub fn formula_value(&mut self, e: &Expr) -> Value {
        let ev = self.eval_root(e);
        flush_finished(self.deref(ev))
    }

    /// Evaluates the root of a formula, a defined name's body or a LAMBDA's body. When it is a
    /// binary `+` or `-`, a result that cancels to less than 2^-49 of the left operand's binade is
    /// exactly 0, as Excel gives (`=0.1+0.2-0.3` is 0); steps inside it keep the IEEE residue.
    /// Goes through [`Self::eval`], so depth and work are counted as for any expression.
    pub(crate) fn eval_root(&mut self, e: &Expr) -> Ev {
        self.snap_root = matches!(e, Expr::Binary(BinOp::Add | BinOp::Sub, _, _));
        let r = self.eval(e);
        // Cleared again in case `eval` stopped (out of depth or work) before reaching `binary`.
        self.snap_root = false;
        r
    }

    fn resolve_sheet(&self, s: &SheetSel) -> Result<Vec<usize>, CellError> {
        let wb = self.host.workbook();
        match s {
            // A name's bang references are given the using cell's sheet before it is evaluated.
            SheetSel::Current | SheetSel::Bang => Ok(vec![self.sheet]),
            SheetSel::Named(n) => wb.sheet_index(n).map(|i| vec![i]).ok_or(CellError::Ref),
            SheetSel::Span(a, b) => {
                let (i, j) = (wb.sheet_index(a).ok_or(CellError::Ref)?, wb.sheet_index(b).ok_or(CellError::Ref)?);
                Ok((i.min(j)..=i.max(j)).collect())
            }
        }
    }

    pub fn reference_areas(&self, r: &Reference) -> Result<Vec<Area>, CellError> {
        let range = r.range();
        // A span whose ends name the same sheet (`Sheet2:Sheet2!A1`) is a plain reference to Excel:
        // CELL("address") etc. read it (measured, see engine it/cell_address_other_sheet.rs).
        let three_d = matches!(&r.sheet, SheetSel::Span(a, b) if !a.eq_ignore_ascii_case(b));
        Ok(self.resolve_sheet(&r.sheet)?.into_iter().map(|sheet| Area { three_d, zero_blanks: false, sheet, range }).collect())
    }

    /// A reference into a linked workbook (`'[2]Prices'!B2`, `[2]Prices!A:A`): an area that keeps
    /// the position and size written, read from the values saved with the link, as Excel
    /// calculates while the source is closed (see [`LINKED_SHEETS`]). `None` = not a reference
    /// into a linked workbook; `#REF!` = the link didn't save that workbook or sheet, noted to the
    /// host when the link has no saved workbook to look in (see [`Host::note_unknown_link`]).
    fn linked_area(&mut self, r: &Reference) -> Option<Result<Area, CellError>> {
        let SheetSel::Named(name) = &r.sheet else { return None };
        let (book, sheet) = external_sheet(name)?;
        let wb = self.host.workbook();
        let linked = book.checked_sub(1).and_then(|b| Some((b, wb.external_books.get(b)?)));
        if linked.is_some_and(|(_, l)| l.opaque) {
            self.host.note_unknown_link();
            return Some(Err(CellError::Ref));
        }
        let found = linked.and_then(|(b, l)| Some((b, l.sheet_index(sheet)?)));
        Some(
            found
                .and_then(|(b, s)| linked_sheet_number(b, s))
                .map(|sheet| Area { three_d: false, zero_blanks: false, sheet, range: r.range() })
                .ok_or(CellError::Ref),
        )
    }

    /// The saved sheet of a linked workbook that an area's sheet number stands for.
    fn linked_sheet(&self, sheet: usize) -> Option<&ExternalSheet> {
        let (book, s) = linked_parts(sheet)?;
        self.host.workbook().external_books.get(book)?.sheets.get(s)
    }

    /// The value of a cell, in this workbook or in a linked one's saved values.
    fn cell(&mut self, sheet: usize, c: CellRef) -> Value {
        if linked_parts(sheet).is_none() {
            return self.host.cell_value(sheet, c);
        }
        match self.linked_sheet(sheet) {
            Some(s) => linked_value(s, s.value(c)),
            None => Value::Error(CellError::Ref),
        }
    }

    /// Values of a block, row-major, in this workbook or in a linked one's saved values.
    pub(crate) fn block_values(&mut self, sheet: usize, range: RangeRef) -> Vec<Value> {
        if linked_parts(sheet).is_none() {
            return self.host.range_values(sheet, range);
        }
        let Some(s) = self.linked_sheet(sheet) else { return vec![Value::Error(CellError::Ref); range.count() as usize] };
        let w = range.width() as usize;
        let mut out = vec![linked_value(s, Value::Empty); range.height() as usize * w];
        for (c, v) in s.cells_in(range) {
            let i = (c.row - range.start.row) as usize * w + (c.col - range.start.col) as usize;
            if let Some(slot) = out.get_mut(i) {
                *slot = v.clone();
            }
        }
        out
    }

    /// A defined name of a linked workbook (`[1]!Rates`, `[1]Prices!Rates`): what it refers to in
    /// that workbook, read from the values saved with the link. A name the link doesn't define is
    /// `#REF!`; one it defines but whose definition can't be read from the saved values is `#REF!`
    /// noted to the host (see [`Host::note_unknown_link`]). Through a link that isn't to a
    /// workbook (DDE, OLE) only a DDE item saved with its value is known (`[1]!Price`); anything
    /// else is noted the same way.
    fn external_name(&mut self, book: usize, sheet: &str, name: &str) -> Ev {
        let wb = self.host.workbook();
        let Some(b) = book.checked_sub(1).and_then(|i| wb.external_books.get(i)) else { return err(CellError::Ref) };
        if b.opaque {
            if sheet.is_empty()
                && let Some(v) = b.item(name)
            {
                return Ev::V(v.clone());
            }
            self.host.note_unknown_link();
            return err(CellError::Ref);
        }
        let Some(def) = b.name(name, (!sheet.is_empty()).then_some(sheet)) else { return err(CellError::Ref) };
        let scope = def.sheet.and_then(|i| b.sheets.get(i)).map(|s| format!("[{book}]{}", s.name));
        let parsed = gridcraft_formula::parse(&def.refers_to).ok().filter(|e| linked_definition_readable(b, def, e));
        let Some(expr) = parsed else {
            self.host.note_unknown_link();
            return err(CellError::Ref);
        };
        // Everything it names is in the linked workbook: its sheets and names (checked above).
        let expr = expr.map(&mut |e| match e {
            Expr::Ref(mut r) => {
                r.sheet = match r.sheet {
                    SheetSel::Named(s) => SheetSel::Named(format!("[{book}]{s}")),
                    SheetSel::Current => match &scope {
                        Some(s) => SheetSel::Named(s.clone()),
                        None => return Expr::Error(CellError::Ref),
                    },
                    SheetSel::Span(..) | SheetSel::Bang => return Expr::Error(CellError::Ref),
                };
                Expr::Ref(r)
            }
            Expr::Name(n) => Expr::Name(match (n.split_once('!'), &scope) {
                (Some(_), _) => format!("[{book}]{n}"),
                (None, Some(s)) => format!("{s}!{n}"),
                (None, None) => format!("[{book}]!{n}"),
            }),
            Expr::Struct(_) => Expr::Error(CellError::Ref),
            e => e,
        });
        self.eval(&expr)
    }

    /// Dereferences: one cell → its value; a block → an array; several areas → `#VALUE!`.
    ///
    /// A block keeps its full shape (blanks included) when it holds at most `FULL_SIZE_CELLS` cells and does not span whole rows, or when it holds at most `FULL_SIZE_BOUNDED_CELLS` cells (one full column's worth) and does not run to the sheet's last row or column. Every other block (larger, or one that runs to the sheet's edge, such as `A:A`, `1:2` or a single whole row `1:1`) is trimmed to the sheet's used range before its values are read. An array over `MAX_CELLS` is `#NUM!`.
    pub fn deref(&mut self, ev: Ev) -> Value {
        match ev {
            Ev::V(v) => v,
            Ev::CappedText(t) => Value::Text(t),
            Ev::L(_) => Value::Error(CellError::Calc),
            Ev::Refs(m) => self.deref(m.as_values()),
            // A 3-D reference has no value: only the functions that read it take its cells.
            Ev::R(areas) if is_three_d(&areas) => Value::Error(CellError::Ref),
            Ev::R(areas) => match areas.as_slice() {
                [a] => self.area_value(a),
                _ => Value::Error(CellError::Value),
            },
        }
    }

    pub fn area_value(&mut self, a: &Area) -> Value {
        if a.range.is_single() {
            return self.cell(a.sheet, a.range.start);
        }
        // A reference keeps its size, so the array has its shape and its blanks count
        // (`=A1:A10`, `SUMPRODUCT(--(A1:A10=""))`).
        let range = self.read_range(a);
        let (h, w) = (range.height() as usize, range.width() as usize);
        if (h as u64) * (w as u64) > MAX_CELLS {
            return Value::Error(CellError::Num);
        }
        if !self.spend((h as u64) * (w as u64)) {
            return Value::Error(CellError::Calc);
        }
        let data = self.block_values(a.sheet, range);
        Array::new(h, w, data).map(Value::from).unwrap_or(Value::Error(CellError::Value))
    }

    /// The block that reading `a` gives: `a` itself, or when it is large (or runs to the sheet's
    /// edge) the part inside the sheet's used range.
    pub(crate) fn read_range(&mut self, a: &Area) -> RangeRef {
        let cells = u64::from(a.range.height()) * u64::from(a.range.width());
        // `A:A`, `1:1` and `A2:A1048576` run to the edge of the sheet: they stand for "the rest of
        // the column", not for a block of a chosen size.
        let to_edge = a.range.end.row == MAX_ROWS - 1 || a.range.end.col == MAX_COLS - 1;
        // A single whole row is exactly `FULL_SIZE_CELLS` cells, but it is trimmed like `A:A` and
        // `1:2`: read at full width, a whole-row lookup value is 16,384 lookups per formula.
        let full_size = (cells <= FULL_SIZE_CELLS && !a.range.is_full_rows()) || (!to_edge && cells <= FULL_SIZE_BOUNDED_CELLS);
        if full_size { a.range } else { self.trim(a) }
    }

    /// How many cells of `a` reading it leaves out (see `read_range`). They lie past the sheet's
    /// used range, so they are all empty; blank counts (COUNTBLANK, COUNTIF with `""`) add them.
    /// Past a linked sheet that failed to refresh the cells are `#REF!`, not empty: 0 there.
    pub(crate) fn trimmed_blanks(&mut self, a: &Area) -> u64 {
        if a.range.is_single() || self.linked_sheet(a.sheet).is_some_and(|s| s.refresh_error) {
            return 0;
        }
        let read = self.read_range(a);
        let cells = |r: RangeRef| u64::from(r.height()) * u64::from(r.width());
        cells(a.range).saturating_sub(cells(read))
    }

    /// Trims the bottom/right of an area to the sheet's used range (keeps the top-left so
    /// positions stay right).
    pub fn trim(&mut self, a: &Area) -> RangeRef {
        if linked_parts(a.sheet).is_none() && self.host.workbook().sheet(a.sheet).is_none() {
            return a.range;
        }
        // Past the cells a refresh-error sheet saved, everything is `#REF!`, not blank: keep one
        // row and column past them, so `[1]Data!A:A` reads an uncached cell and agrees with
        // `[1]Data!A1:A2`.
        let past = u32::from(self.linked_sheet(a.sheet).is_some_and(|s| s.refresh_error));
        let used = self.host.used_range(a.sheet);
        let (mut r1, mut c1) = (a.range.end.row, a.range.end.col);
        match used {
            Some(u) => {
                r1 = r1.min(u.end.row.saturating_add(past).max(a.range.start.row));
                c1 = c1.min(u.end.col.saturating_add(past).max(a.range.start.col));
            }
            None => {
                r1 = a.range.start.row;
                c1 = a.range.start.col;
            }
        }
        RangeRef::new(a.range.start, CellRef::new(r1, c1))
    }

    pub fn eval(&mut self, e: &Expr) -> Ev {
        let here = stack_position();
        if self.depth == 0 {
            self.stack_top = self.host.stack_top().unwrap_or(here);
        }
        if self.stack_top.abs_diff(here) > STACK_BUDGET {
            self.host.stack_exhausted();
            return err(CellError::Num);
        }
        if !self.spend(1) {
            return err(CellError::Calc);
        }
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            self.depth -= 1;
            return err(CellError::Num);
        }
        let r = self.eval_inner(e);
        self.depth -= 1;
        r
    }

    fn eval_inner(&mut self, e: &Expr) -> Ev {
        match e {
            Expr::Number(n) => Ev::V(Value::number(*n)),
            Expr::Text(t) => Ev::V(Value::Text(t.clone())),
            Expr::Bool(b) => Ev::V(Value::Bool(*b)),
            Expr::Error(x) => err(*x),
            // `[1]Data!#REF!` and `Sheet1!#REF!` keep the sheet they pointed into, and are the `#REF!` they print as.
            Expr::LinkedRefError(_) | Expr::SheetRefError(_) => err(CellError::Ref),
            Expr::Missing => Ev::V(Value::Empty),
            Expr::Paren(x) => self.eval(x),
            Expr::Array(rows) => {
                let h = rows.len();
                let w = rows.first().map_or(0, Vec::len);
                // A ragged literal is an error either way; one wide row and many empty ones must
                // not reserve their rows-times-width product first.
                if rows.iter().any(|row| row.len() != w) {
                    return err(CellError::Value);
                }
                let mut data = Vec::with_capacity(h * w);
                for row in rows {
                    for el in row {
                        let v = self.value(el);
                        data.push(v);
                    }
                }
                Ev::V(Array::new(h, w, data).map(Value::from).unwrap_or(Value::Error(CellError::Value)))
            }
            Expr::Ref(r) => match self.reference_areas(r) {
                Ok(a) => Ev::R(a),
                Err(x) => match self.linked_area(r) {
                    Some(Ok(a)) => Ev::R(vec![a]),
                    Some(Err(e)) => err(e),
                    None => err(x),
                },
            },
            Expr::Name(n) => self.name(n),
            Expr::Struct(s) => self.structured(s),
            Expr::Unary(op, x) => self.unary(*op, x),
            Expr::Binary(op, a, b) => self.binary(*op, a, b),
            Expr::Call(name, args) => self.call(name, args),
            Expr::Invoke(callee, args) => {
                let f = self.eval(callee);
                match f {
                    Ev::L(l) => self.apply_lambda(&l, args),
                    Ev::V(Value::Error(x)) => err(x),
                    _ => err(CellError::Value),
                }
            }
        }
    }

    fn name(&mut self, n: &str) -> Ev {
        if let Some((_, v)) = self.env.iter().rev().find(|(k, _)| gridcraft_formula::same_name(k, n)) {
            if let Ev::Refs(m) = v {
                return m.as_values();
            }
            return v.clone();
        }
        if let Some((book, sheet, bare)) = external_name(n) {
            return self.external_name(book, sheet, bare);
        }
        let wb = self.host.workbook();
        // Sheet-qualified `Sheet1!Name`. The parser stores the sheet unquoted, so it is used as
        // is (`' Sales '` keeps its spaces) and split at the last `!` (`'a!b'!Name`).
        let (scope_sheet, bare) = match n.rsplit_once('!') {
            Some((s, b)) => match wb.sheet_index(s) {
                Some(i) => (i, b),
                None => return err(CellError::Name),
            },
            None => (self.sheet, n),
        };
        if let Some(def) = wb.name(bare, scope_sheet) {
            let text = def.formula.clone();
            let scope = def.scope.unwrap_or(self.sheet);
            // A name reached again while its own formula is still being evaluated (no LAMBDA call
            // in between) refers to itself: #NAME? (as Excel), not a depth error.
            let key = (def.scope, def.name.to_uppercase());
            if self.names.get(self.names_base..).is_some_and(|open| open.contains(&key)) {
                return err(CellError::Name);
            }
            // Each use parses and evaluates the definition again: names that each use the one
            // before twice double the work per name, so it is charged.
            if !self.spend(text.len() as u64) {
                return err(CellError::Calc);
            }
            return match gridcraft_formula::parse_name(&text) {
                Ok(expr) => {
                    // Relative references in a name are relative to A1: used here, they move by
                    // this cell's offset from it.
                    let expr = if gridcraft_formula::adjust::has_relative_refs(&expr) {
                        gridcraft_formula::adjust::shift_relative_wrapping(expr, self.at.row as i64, self.at.col as i64)
                    } else {
                        expr
                    };
                    let saved = self.sheet;
                    // A bang reference (`!$B$2`) reads the sheet of the cell using the name.
                    let expr = match self.host.workbook().sheet(saved) {
                        Some(using) => bang_on(expr, &using.name),
                        None => expr,
                    };
                    // Unqualified references in a name refer to the scope sheet.
                    self.sheet = scope;
                    self.names.push(key);
                    let r = self.eval_root(&expr);
                    self.names.pop();
                    // A name whose formula is an IFERROR/IFNA call gives a value, not a reference
                    // (as Excel): `ISREF(Name)` is FALSE and `Name:A1` is #VALUE!.
                    let r = match r {
                        Ev::R(_) if is_if_error_call(&expr) => Ev::V(self.deref(r)),
                        r => r,
                    };
                    self.sheet = saved;
                    r
                }
                Err(_) => err(CellError::Name),
            };
        }
        // A table name alone means its data body; a sheet-qualified `Sheet1!T` is only a
        // sheet-scoped name lookup (table names are workbook-wide), so it is #NAME?.
        if !n.contains('!')
            && let Some((si, ti)) = wb.table(bare)
            && let Some(t) = wb.sheet(si).and_then(|s| s.tables.get(ti))
            && let Some(d) = t.data_range()
        {
            return Ev::R(vec![Area { three_d: false, zero_blanks: false, sheet: si, range: d }]);
        }
        err(CellError::Name)
    }

    fn structured(&mut self, s: &StructRef) -> Ev {
        match resolve_struct(self.host.workbook(), self.sheet, self.at, s) {
            Ok(a) => Ev::R(vec![a]),
            Err(e) => err(e),
        }
    }

    /// Whether the cell holds a formula.
    fn holds_formula(&self, sheet: usize, c: CellRef) -> bool {
        self.host.workbook().sheet(sheet).and_then(|s| s.cells.get(c)).is_some_and(|cell| cell.formula.is_some())
    }

    fn unary(&mut self, op: UnOp, x: &Expr) -> Ev {
        if let UnOp::Trim(mode) = op {
            return self.trim_ref(mode, x);
        }
        if op == UnOp::Spill {
            return match self.eval(x) {
                Ev::R(areas) => match areas.as_slice() {
                    [a] if a.range.is_single() => match self.host.spill_range(a.sheet, a.range.start) {
                        Some(range) => Ev::R(vec![Area { three_d: false, zero_blanks: false, sheet: a.sheet, range }]),
                        // A formula cell that doesn't spill (one value, an error, a blocked spill)
                        // is its own 1x1 spill range; anything else (a constant, a blank) is #REF!.
                        None if self.holds_formula(a.sheet, a.range.start) => Ev::R(vec![*a]),
                        None => err(CellError::Ref),
                    },
                    _ => err(CellError::Ref),
                },
                Ev::V(Value::Error(e)) => err(e),
                _ => err(CellError::Ref),
            };
        }
        if op == UnOp::At {
            let ev = self.eval(x);
            return match ev {
                Ev::V(v) => Ev::V(v.scalar()),
                ev => self.intersect_ev(ev),
            };
        }
        let v = self.value(x);
        let sys = self.host.workbook().date_system;
        Ev::V(map_unary(
            &v,
            &|n| match op {
                UnOp::Neg => Value::number(-n),
                UnOp::Plus => Value::number(n),
                UnOp::Percent => Value::number(n / 100.0),
                UnOp::At | UnOp::Spill | UnOp::Trim(_) => Value::number(n),
            },
            op == UnOp::Plus,
            sys,
        ))
    }

    /// A reference read at the formula's cell by implicit intersection (`@`); other values pass.
    fn intersect_ev(&mut self, ev: Ev) -> Ev {
        match ev {
            Ev::R(areas) => match areas.as_slice() {
                [a] => match self.implicit_intersect(a) {
                    Some(c) => Ev::V(self.cell(a.sheet, c)),
                    None => err(CellError::Value),
                },
                _ => err(CellError::Value),
            },
            ev => ev,
        }
    }

    fn implicit_intersect(&self, a: &Area) -> Option<CellRef> {
        let r = a.range;
        if r.is_single() {
            return Some(r.start);
        }
        if r.width() == 1 && r.start.row <= self.at.row && self.at.row <= r.end.row {
            return Some(CellRef::new(self.at.row, r.start.col));
        }
        if r.height() == 1 && r.start.col <= self.at.col && self.at.col <= r.end.col {
            return Some(CellRef::new(r.start.row, self.at.col));
        }
        // A 2-D range intersects on both the formula's row and column (observed in Excel, on
        // another sheet too); one that includes the formula's own cell is a circular reference.
        if r.start.row <= self.at.row && self.at.row <= r.end.row && r.start.col <= self.at.col && self.at.col <= r.end.col {
            return Some(self.at);
        }
        None
    }

    fn binary(&mut self, op: BinOp, a: &Expr, b: &Expr) -> Ev {
        let snap = std::mem::take(&mut self.snap_root);
        match op {
            BinOp::Range => {
                let (x, y) = (self.eval(a), self.eval(b));
                let (Ev::R(xa), Ev::R(ya)) = (&x, &y) else {
                    if let Ev::V(Value::Error(e)) = x {
                        return err(e);
                    }
                    if let Ev::V(Value::Error(e)) = y {
                        return err(e);
                    }
                    return err(CellError::Value);
                };
                // A 3-D reference is no corner of a range: `Sheet2:Sheet3!E1:Sheet2:Sheet3!E2` is
                // #VALUE!, `Sheet2:Sheet4!E1:E2:E3` #REF!, as Excel.
                match (is_three_d(xa), is_three_d(ya)) {
                    (true, true) => return err(CellError::Value),
                    (true, false) | (false, true) => return err(CellError::Ref),
                    (false, false) => {}
                }
                let all: Vec<&Area> = xa.iter().chain(ya.iter()).collect();
                let Some(first) = all.first() else { return err(CellError::Ref) };
                if all.iter().any(|ar| ar.sheet != first.sheet) {
                    return err(CellError::Value);
                }
                let mut r = first.range;
                for ar in &all {
                    r = r.union(&ar.range);
                }
                Ev::R(vec![Area { three_d: false, zero_blanks: false, sheet: first.sheet, range: r }])
            }
            BinOp::Union => {
                let (x, y) = (self.eval(a), self.eval(b));
                // A union with a 3-D reference is #NULL! (as Excel), whatever sheets it is on.
                if is_three_d_ev(&x) || is_three_d_ev(&y) {
                    return err(CellError::Null);
                }
                match (x, y) {
                    (Ev::R(mut xa), Ev::R(ya)) => {
                        // A union reused through LET doubles at each step: its areas count.
                        if !self.spend((xa.len() as u64).saturating_add(ya.len() as u64)) {
                            return err(CellError::Calc);
                        }
                        // The operators combine references on one sheet: across sheets Excel's
                        // answer is the value #VALUE!, not a reference (measured).
                        if let (Some(p), Some(q)) = (one_sheet(&xa), one_sheet(&ya))
                            && p != q
                        {
                            return err(CellError::Value);
                        }
                        xa.extend(ya);
                        Ev::R(xa)
                    }
                    (Ev::V(Value::Error(e)), _) | (_, Ev::V(Value::Error(e))) => err(e),
                    _ => err(CellError::Value),
                }
            }
            BinOp::Intersect => {
                let (x, y) = (self.eval(a), self.eval(b));
                // An intersection with a 3-D reference is #VALUE! (as Excel).
                if is_three_d_ev(&x) || is_three_d_ev(&y) {
                    return err(CellError::Value);
                }
                match (x, y) {
                    (Ev::R(xa), Ev::R(ya)) => {
                        // Every pair is looked at, and each may be kept: charged before the loop,
                        // so unions squared through LET can't build an enormous list.
                        if !self.spend((xa.len() as u64).saturating_mul(ya.len() as u64)) {
                            return err(CellError::Calc);
                        }
                        let mut out = Vec::new();
                        for p in &xa {
                            for q in &ya {
                                if p.sheet == q.sheet
                                    && let Some(i) = p.range.intersection(&q.range)
                                {
                                    out.push(Area { three_d: false, zero_blanks: false, sheet: p.sheet, range: i });
                                }
                            }
                        }
                        if out.is_empty() {
                            // Operands on two different sheets are #VALUE!; on one sheet without
                            // overlap, #NULL! (measured).
                            match (one_sheet(&xa), one_sheet(&ya)) {
                                (Some(p), Some(q)) if p != q => err(CellError::Value),
                                _ => err(CellError::Null),
                            }
                        } else {
                            Ev::R(out)
                        }
                    }
                    (Ev::V(Value::Error(e)), _) | (_, Ev::V(Value::Error(e))) => err(e),
                    _ => err(CellError::Value),
                }
            }
            _ => {
                // A long chain such as A1+A2+…+A500 nests to the left: fold it in a loop instead
                // of one level of recursion per operator (past the depth limit it was an error).
                let mut rest = vec![(op, b)];
                let mut left = a;
                while let Expr::Binary(o, l, r) = left
                    && !matches!(o, BinOp::Range | BinOp::Union | BinOp::Intersect)
                {
                    rest.push((*o, r.as_ref()));
                    left = l.as_ref();
                }
                let first = self.eval(left);
                let mut capped = matches!(first, Ev::CappedText(_));
                let mut acc = self.deref(first);
                while let Some((o, r)) = rest.pop() {
                    let right = self.eval(r);
                    let right_capped = matches!(right, Ev::CappedText(_));
                    let y = self.deref(right);
                    // The root operation is the last one folded.
                    let result = binary_values_at(o, &acc, &y, self.host.workbook().date_system, snap && rest.is_empty());
                    capped = o == BinOp::Concat
                        && (capped
                            || right_capped
                            || match &result {
                                // UTF-8 byte length is an upper bound on UTF-16 units. Short
                                // results cannot overflow, so avoid scanning their operands.
                                Value::Text(t) if t.len() >= gridcraft_core::MAX_TEXT_CHARS => {
                                    let units = |v: &Value| match v {
                                        Value::Text(t) => t.encode_utf16().count(),
                                        Value::Number(_) | Value::Bool(_) => v.to_text().map_or(0, |t| t.encode_utf16().count()),
                                        _ => 0,
                                    };
                                    units(&acc).saturating_add(units(&y)) > gridcraft_core::MAX_TEXT_CHARS
                                }
                                _ => false,
                            });
                    acc = result;
                }
                if capped && let Value::Text(t) = acc { Ev::CappedText(t) } else { Ev::V(acc) }
            }
        }
    }

    // ------------------------------------------------------------------ calls

    fn arg_ev(&mut self, args: &[Expr], i: usize) -> Option<Ev> {
        args.get(i).map(|e| self.eval(e))
    }
    fn arg_val(&mut self, args: &[Expr], i: usize) -> Option<Value> {
        args.get(i).map(|e| self.value(e))
    }
    fn arg_num(&mut self, args: &[Expr], i: usize, default: f64) -> Result<f64, CellError> {
        match args.get(i) {
            None | Some(Expr::Missing) => Ok(default),
            Some(e) => {
                let v = self.value(e);
                v.scalar().to_number()
            }
        }
    }
}

trait Pipe: Sized {
    fn pipe<T>(self, f: impl FnOnce(Self) -> T) -> T {
        f(self)
    }
}
impl<T> Pipe for T {}

/// The sheet every area of a reference is on, or `None` when it is empty or spans sheets (a 3-D
/// reference), which the cross-sheet rule for `,` and ` ` leaves to other handling.
fn one_sheet(areas: &[Area]) -> Option<usize> {
    let first = areas.first()?.sheet;
    areas.iter().all(|a| a.sheet == first).then_some(first)
}

/// Whether `x` is text past the cell limit of 32,767 UTF-16 code units. A function may hand such
/// a text to another (`LEN(REGEXREPLACE(..))`), but a formula's result cannot be one.
fn over_cell_limit(x: &Value) -> bool {
    matches!(x, Value::Text(t) if t.len() > gridcraft_core::MAX_TEXT_CHARS && t.encode_utf16().count() > gridcraft_core::MAX_TEXT_CHARS)
}

/// `v` with its subnormal numbers, and those of an array it holds, as 0, and text past the cell
/// limit as #VALUE!.
fn flush_finished(v: Value) -> Value {
    use gridcraft_core::arith::flush_subnormal;
    let tiny = |x: &Value| matches!(x, Value::Number(n) if flush_subnormal(*n) != *n);
    match v {
        Value::Number(n) => Value::Number(flush_subnormal(n)),
        ref t if over_cell_limit(t) => Value::Error(CellError::Value),
        Value::Array(mut a) if a.data.iter().any(|x| tiny(x) || over_cell_limit(x)) => {
            for x in std::sync::Arc::make_mut(&mut a).data.iter_mut() {
                if let Value::Number(n) = x {
                    *n = flush_subnormal(*n);
                } else if over_cell_limit(x) {
                    *x = Value::Error(CellError::Value);
                }
            }
            Value::Array(a)
        }
        other => other,
    }
}

/// `expr` with its bang references (`!$B$2`, [MS-XLSX] 2.2.2.5) on sheet `using`.
fn bang_on(expr: Expr, using: &str) -> Expr {
    expr.map(&mut |e| match e {
        Expr::Ref(Reference { sheet: SheetSel::Bang, kind }) => Expr::Ref(Reference { sheet: SheetSel::Named(using.to_string()), kind }),
        Expr::SheetRefError(SheetSel::Bang) => Expr::Error(CellError::Ref),
        other => other,
    })
}

/// An IFERROR or IFNA call, through parentheses: it gives a value, never a reference (as Excel).
fn is_if_error_call(e: &Expr) -> bool {
    let mut inner = e;
    while let Expr::Paren(x) = inner {
        inner = x;
    }
    matches!(inner, Expr::Call(name, _) if name.eq_ignore_ascii_case("IFERROR") || name.eq_ignore_ascii_case("IFNA"))
}

#[cfg(test)]
mod fuel_tests {
    use super::*;
    use gridcraft_model::Workbook;

    struct Empty {
        wb: Workbook,
    }
    impl Host for Empty {
        fn workbook(&self) -> &Workbook {
            &self.wb
        }
        fn cell_value(&mut self, _sheet: usize, _c: CellRef) -> Value {
            Value::Empty
        }
        fn now_serial(&self) -> f64 {
            0.0
        }
        fn random(&mut self) -> f64 {
            0.0
        }
    }

    fn eval_with(fuel: u64, src: &str) -> Value {
        let mut host = Empty { wb: Workbook::default() };
        let mut ev = Evaluator::new(&mut host, 0, CellRef::new(0, 0));
        ev.fuel = fuel;
        ev.value(&gridcraft_formula::parser::parse(src).unwrap_or_else(|e| panic!("{e}")))
    }

    /// Evaluates `src` in `wb` with `work` units of work, and the work left.
    fn eval_work(wb: Workbook, work: u64, src: &str) -> (Value, u64) {
        let mut host = Empty { wb };
        let mut ev = Evaluator::new(&mut host, 0, CellRef::new(0, 0));
        ev.work = work;
        let v = ev.value(&gridcraft_formula::parser::parse(src).unwrap_or_else(|e| panic!("{e}")));
        (v, ev.work)
    }

    fn is_calc(v: &Value) -> bool {
        matches!(v, Value::Error(CellError::Calc))
    }

    #[test]
    fn ifs_over_arrays_is_charged_per_cell_and_pair() {
        let wb = Workbook::default();
        // A 100 x 100 result from a row and a column, read against 3 pairs: 30,000 units.
        let src = "=ROWS(IFS(SEQUENCE(1,100)>SEQUENCE(100),1,SEQUENCE(1,100)<SEQUENCE(100),2,TRUE,3))";
        let (v, _) = eval_work(wb.clone(), EVAL_WORK, src);
        assert_eq!(v, Value::number(100.0));
        let (v, _) = eval_work(wb, 20_000, src);
        assert!(is_calc(&v), "{v:?}");
    }

    /// Serves the workbook's stored values, for database functions to read.
    struct Stored {
        wb: Workbook,
    }
    impl Host for Stored {
        fn workbook(&self) -> &Workbook {
            &self.wb
        }
        fn cell_value(&mut self, sheet: usize, c: CellRef) -> Value {
            self.wb.sheet(sheet).and_then(|s| s.cell(c)).map_or(Value::Empty, |cell| cell.value.clone())
        }
        fn now_serial(&self) -> f64 {
            0.0
        }
        fn random(&mut self) -> f64 {
            0.0
        }
    }

    /// A computed criterion that runs out of work counts as not met for its record, which the
    /// database function can't see: it must answer #CALC!, not a count that leaves records out.
    #[test]
    fn a_computed_criterion_out_of_work_makes_the_database_function_calc() {
        use gridcraft_model::{Cell, Formula};
        let mut wb = Workbook::new();
        let name = |name: String, formula: String| gridcraft_model::DefinedName { name, scope: None, formula, comment: String::new(), hidden: false };
        wb.names.push(name("Step0".into(), "1".into()));
        for i in 1..=60 {
            wb.names.push(name(format!("Step{i}"), format!("Step{}+Step{}", i - 1, i - 1)));
        }
        let at = |s: &str| CellRef::parse(s).unwrap();
        let sheet = wb.sheet_mut(0).unwrap();
        for (r, (n, age)) in [("name", Value::text("age")), ("a", Value::number(1.0)), ("b", Value::number(2.0))].into_iter().enumerate() {
            sheet.cells.set(at(&format!("A{}", r + 1)), Cell::value(Value::text(n)));
            sheet.cells.set(at(&format!("B{}", r + 1)), Cell::value(age));
        }
        sheet.cells.set(at("D1"), Cell::value(Value::text("Formula")));
        let host_wb = |criterion: &str| {
            let mut wb = wb.clone();
            // A criteria cell is read by its value first (a blank one matches everything): give it
            // the value a recalculation would have stored.
            let mut cell = Cell::formula(Formula::new(criterion));
            cell.value = Value::Bool(true);
            wb.sheet_mut(0).unwrap().cells.set(at("D2"), cell);
            wb
        };
        let run = |criterion: &str| {
            let mut host = Stored { wb: host_wb(criterion) };
            let mut ev = Evaluator::new(&mut host, 0, CellRef::new(9, 9));
            ev.work = 100_000;
            ev.value(&gridcraft_formula::parser::parse("=DCOUNT(A1:B3,\"age\",D1:D2)").unwrap())
        };
        assert_eq!(run("=B2>0"), Value::number(2.0), "a cheap criterion counts every record");
        assert!(is_calc(&run("=Step60>0")), "{:?}", run("=Step60>0"));
    }

    #[test]
    fn names_that_double_at_each_step_run_out_of_work() {
        // Step1 = Step0+Step0, Step2 = Step1+Step1, ...: Step60 would evaluate Step0 2^60 times.
        let mut wb = Workbook::default();
        let name = |name: String, formula: String| gridcraft_model::DefinedName { name, scope: None, formula, comment: String::new(), hidden: false };
        wb.names.push(name("Step0".into(), "1".into()));
        for i in 1..=60 {
            wb.names.push(name(format!("Step{i}"), format!("Step{}+Step{}", i - 1, i - 1)));
        }
        let (v, _) = eval_work(wb.clone(), EVAL_WORK, "=Step5");
        assert_eq!(v, Value::number(32.0));
        let (v, left) = eval_work(wb, 100_000, "=Step60");
        assert!(is_calc(&v), "{v:?}");
        assert_eq!(left, 0);
    }

    #[test]
    fn intersections_of_unions_are_charged_per_pair() {
        let wb = Workbook::default();
        // 4 x 4 pairs, 4 of which meet.
        let src = "=AREAS((A1,B1,C1,D1) (A1,B1,C1,D1))";
        let (v, _) = eval_work(wb.clone(), EVAL_WORK, src);
        assert_eq!(v, Value::number(4.0));
        let (v, _) = eval_work(wb, 20, src);
        assert!(is_calc(&v), "{v:?}");
    }

    #[test]
    fn an_aggregate_inside_every_lambda_call_spends_work() {
        let wb = Workbook::default();
        // 100 calls, each summing the 10,000 values of a captured array: about a million units.
        let src = "=LET(big,SEQUENCE(10000),SUM(MAP(SEQUENCE(100),LAMBDA(x,SUM(big)))))";
        let (v, _) = eval_work(wb.clone(), 2_000_000, src);
        assert_eq!(v, Value::number(100.0 * 50_005_000.0));
        let (v, _) = eval_work(wb, 200_000, src);
        assert!(is_calc(&v), "{v:?}");
    }

    #[test]
    fn lambda_calls_spend_fuel_and_run_out_quietly() {
        // Three applications, one charge each: 3 inside the budget. (A nested MAP wouldn't do
        // here: an inner MAP result is an array, and MAP of array elements is #CALC! on shape,
        // which happens well before the budget does.)
        let r = eval_with(3, "=LAMBDA(x,LAMBDA(y,LAMBDA(z,z+1)(3))(2))(1)");
        assert_eq!(r, Value::number(4.0), "{r:?}");
        // One charge short: the nest bottoms out in #CALC! instead of running unbounded.
        let r = eval_with(2, "=LAMBDA(x,LAMBDA(y,LAMBDA(z,z+1)(3))(2))(1)");
        assert!(matches!(r, Value::Error(CellError::Calc)), "{r:?}");
        // One charge short of a single application: #CALC! with a zero budget.
        let r = eval_with(0, "=LAMBDA(x,x+1)(2)");
        assert!(matches!(r, Value::Error(CellError::Calc)), "{r:?}");
        let r = eval_with(1, "=LAMBDA(x,x+1)(2)");
        assert_eq!(r, Value::number(3.0));
        // A flat helper map keeps working (3 of 3 invokes inside the budget).
        let r = eval_with(3, "=MAP({1,2,3},LAMBDA(x,x*2))");
        assert!(matches!(r, Value::Array(_)) && !matches!(&r, Value::Array(a) if a.data.iter().any(|v| matches!(v, Value::Error(_)))), "{r:?}");
    }
}
