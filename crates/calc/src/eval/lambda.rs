use super::MAX_LAMBDA_CALLS;
use super::array::{broadcast_len, single};
use super::reference_fns::{RefArg, RefArray};
use super::special::is_special;
use super::{Area, Array, CellError, Ev, Evaluator, Expr, Lambda, MAX_CELLS, MAX_TAIL_CALLS, Tail, Value, err};
use gridcraft_core::{CellRef, RangeRef};
use gridcraft_formula::{BinOp, UnOp};
use std::sync::Arc;

impl<'h> Evaluator<'h> {
    pub fn apply_lambda(&mut self, l: &Lambda, args: &[Expr]) -> Ev {
        match self.bind_args(l, args) {
            Ok(bound) => self.call_lambda_values(l, bound),
            Err(e) => e,
        }
    }

    /// The arguments of a call to `l`, evaluated in the current scope.
    fn bind_args(&mut self, l: &Lambda, args: &[Expr]) -> Result<Vec<(String, Ev)>, Ev> {
        // Too many or too few argument positions is #VALUE!. An explicitly empty position, as in
        // `(1,)`, is `Expr::Missing` and still counts as a position (it binds as omitted). `f()`
        // parses to no arguments, which for a one-parameter lambda can also be read as one empty
        // position, so that call still binds the parameter as omitted (ISOMITTED is TRUE); but a
        // body that is that unsupplied parameter itself is #VALUE! (`LAMBDA(x,x)()`, as Excel).
        // Optional parameters (`[y]`) after the required ones may be left off; they bind as
        // omitted too.
        let mut body = &l.body;
        while let Expr::Paren(inner) = body {
            body = inner;
        }
        let returns_unsupplied = l.required > 0 && matches!((body, l.params.first()), (Expr::Name(n), Some(p)) if gridcraft_formula::same_name(n, p));
        let positions_ok = (l.required.min(l.params.len())..=l.params.len()).contains(&args.len())
            || (args.is_empty() && l.params.len() == 1 && !returns_unsupplied);
        if !positions_ok {
            return Err(err(CellError::Value));
        }
        let mut bound = Vec::with_capacity(l.params.len());
        for (i, p) in l.params.iter().enumerate() {
            let v = match args.get(i) {
                Some(Expr::Missing) | None => Ev::V(Value::Empty),
                Some(e) => self.bound_value(e),
            };
            bound.push((p.clone(), v));
        }
        Ok(bound)
    }

    /// Follows `e` through the positions whose value is the value of a LAMBDA call (`IF` branches,
    /// parentheses), and returns the call with its arguments evaluated instead of making it, so
    /// that `call_lambda_values` can loop. Anything else is evaluated here.
    fn tail_step(&mut self, e: &Expr) -> Tail {
        match e {
            Expr::Paren(x) => self.tail_step(x),
            Expr::Call(name, args) if name == "IF" && (2..=3).contains(&args.len()) => {
                let c = self.arg_val(args, 0).unwrap_or_default();
                if let Value::Array(arr) = &c {
                    return Tail::Done(self.if_elementwise(arr, args));
                }
                match c.to_bool() {
                    Ok(true) => self.tail_step_branch(args.get(1)),
                    Ok(false) => match args.get(2) {
                        Some(_) => self.tail_step_branch(args.get(2)),
                        None => Tail::Done(Ev::V(Value::Bool(false))),
                    },
                    Err(x) => Tail::Done(err(x)),
                }
            }
            Expr::Call(name, args) if gridcraft_functions::lookup(name).is_none() && !is_special(name) => match self.name(name) {
                Ev::L(l) => self.tail_call(l, args),
                Ev::V(Value::Error(x)) => Tail::Done(err(x)),
                _ => Tail::Done(err(CellError::Name)),
            },
            Expr::Invoke(callee, args) => match self.eval(callee) {
                Ev::L(l) => self.tail_call(l, args),
                Ev::V(Value::Error(x)) => Tail::Done(err(x)),
                _ => Tail::Done(err(CellError::Value)),
            },
            _ => Tail::Done(self.eval(e)),
        }
    }

    /// A LAMBDA body: a near-cancelling add or subtract at its root gives exactly 0, as Excel
    /// (through `eval_root`); anything else steps through `tail_step`.
    fn tail_step_body(&mut self, body: &Expr) -> Tail {
        if matches!(body, Expr::Binary(..)) {
            return Tail::Done(self.eval_root(body));
        }
        self.tail_step(body)
    }

    /// An `IF` branch; an omitted one (`IF(c,,1)`) is 0.
    fn tail_step_branch(&mut self, branch: Option<&Expr>) -> Tail {
        match branch {
            Some(Expr::Missing) | None => Tail::Done(Ev::V(Value::Number(0.0))),
            Some(b) => self.tail_step(b),
        }
    }

    fn tail_call(&mut self, l: Arc<Lambda>, args: &[Expr]) -> Tail {
        match self.bind_args(&l, args) {
            Ok(bound) => Tail::Call(l, bound),
            Err(e) => Tail::Done(e),
        }
    }

    pub(super) fn call_lambda_values(&mut self, l: &Lambda, bound: Vec<(String, Ev)>) -> Ev {
        if self.calls >= MAX_LAMBDA_CALLS {
            return err(CellError::Num);
        }
        // #2382: one charge per invocation, so a cell's total work stays bounded however the
        // lambdas nest. Foregrounding the charge here means every path into a body (direct
        // `(2,3)` application, `MAP`/`REDUCE`/`BYROW` helpers, D-function criteria) meters.
        self.fuel = match self.fuel.checked_sub(1) {
            Some(f) => f,
            None => return err(CellError::Calc),
        };
        self.calls += 1;
        // A call starts a fresh frame: a name re-entered through it is recursion, not a
        // self-reference.
        let saved_base = std::mem::replace(&mut self.names_base, self.names.len());
        let saved = std::mem::replace(&mut self.env, l.env.clone());
        self.env.extend(bound);
        // A call in tail position replaces this one instead of nesting under it, so a tail recursion
        // uses no more native stack at 5,000 deep than at 5. Each link still spends fuel.
        let mut tails = 0;
        let mut step = self.tail_step_body(&l.body);
        let r = loop {
            match step {
                Tail::Done(v) => break v,
                Tail::Call(next, bound) => {
                    tails += 1;
                    if tails >= MAX_TAIL_CALLS {
                        break err(CellError::Num);
                    }
                    self.fuel = match self.fuel.checked_sub(1) {
                        Some(f) => f,
                        None => break err(CellError::Calc),
                    };
                    self.env.clear();
                    self.env.extend(next.env.iter().cloned());
                    self.env.extend(bound);
                    step = self.tail_step_body(&next.body);
                }
            }
        };
        self.env = saved;
        self.names_base = saved_base;
        self.calls -= 1;
        r
    }

    pub(super) fn let_(&mut self, args: &[Expr]) -> Ev {
        if args.len() < 3 || args.len().is_multiple_of(2) {
            return err(CellError::Value);
        }
        let base = self.env.len();
        for pair in args[..args.len() - 1].chunks(2) {
            let [Expr::Name(n), v] = pair else {
                self.env.truncate(base);
                return err(CellError::Value);
            };
            let val = self.bound_value(v);
            self.env.push((n.clone(), val));
        }
        let r = match args.last() {
            Some(body) => self.eval(body),
            None => err(CellError::Value),
        };
        self.env.truncate(base);
        r
    }

    /// The value a LET name or LAMBDA parameter is bound to: as evaluated, except that an array
    /// of references (OFFSET or INDIRECT with array arguments) stays one, so SUM, ROW or AREAS
    /// of the name read it as they read the call written in place.
    fn bound_value(&mut self, e: &Expr) -> Ev {
        match self.ref_arg(e) {
            RefArg::One(ev) => ev,
            RefArg::Many(m) => Ev::Refs(Arc::new(m)),
        }
    }

    /// Whether `e` is a LET name or LAMBDA parameter bound to an array of references.
    pub(super) fn is_bound_refs(&self, e: &Expr) -> bool {
        let mut inner = e;
        while let Expr::Paren(x) = inner {
            inner = x;
        }
        matches!(inner, Expr::Name(n) if matches!(self.env.iter().rev().find(|(k, _)| gridcraft_formula::same_name(k, n)), Some((_, Ev::Refs(_)))))
    }

    /// The elements a LAMBDA helper passes from its array argument `e`. A single-area reference
    /// whose cells its value holds one for one passes each element as a reference to its cell,
    /// an array of references each element's own reference; a computed array passes values. One
    /// plain error value (not an array, not a reference) is `Err(Some(e))`; a union (a reference
    /// of several areas, not one array) is `Err(None)`: the whole result is #VALUE! (as Excel).
    fn helper_items(&mut self, e: &Expr) -> Result<HelperItems, Option<CellError>> {
        match self.ref_arg(e) {
            RefArg::Many(m) => {
                let values = map_as_array(self.deref(m.as_values()));
                Ok(HelperItems { values, source: Source::Refs(m), plain: false })
            }
            RefArg::One(Ev::V(Value::Error(e))) => Err(Some(e)),
            RefArg::One(Ev::R(areas)) if areas.len() > 1 => Err(None),
            RefArg::One(ev) => {
                let area = match &ev {
                    Ev::R(areas) => match areas.as_slice() {
                        [one] => Some(*one),
                        _ => None,
                    },
                    _ => None,
                };
                // A number, text or logical that is neither a reference nor an array.
                let plain = matches!(&ev, Ev::V(Value::Number(_) | Value::Text(_) | Value::Bool(_)));
                let values = map_as_array(self.deref(ev));
                let source = match area {
                    Some(a) if a.range.height() as usize == values.rows && a.range.width() as usize == values.cols => Source::Cells(a),
                    _ => Source::Values,
                };
                Ok(HelperItems { values, source, plain })
            }
        }
    }

    /// The function argument of a LAMBDA helper; a function given by name takes `arity`
    /// arguments.
    fn lambda_arg(&mut self, e: Option<&Expr>, arity: usize) -> Option<Arc<Lambda>> {
        if let Some(f) = e.and_then(|x| self.function_by_name(x)) {
            let params: Vec<String> = (0..arity).map(|i| format!("_xleta.{i}")).collect();
            let body = Expr::Call(f, params.iter().map(|p| Expr::Name(p.clone())).collect());
            return Some(Arc::new(Lambda { params, required: arity, body, env: Vec::new() }));
        }
        match e.map(|x| self.eval(x)) {
            Some(Ev::L(l)) => Some(l),
            _ => None,
        }
    }

    /// MAP: one LAMBDA call per position; arrays of different shapes do not broadcast.
    fn map_fn(&mut self, args: &[Expr]) -> Ev {
        if args.len() < 2 {
            return err(CellError::Value);
        }
        let Some(l) = self.lambda_arg(args.last(), args.len() - 1) else { return err(CellError::Value) };
        // The elements of each array: a range's as references to their cells (ISREF is TRUE),
        // an array of references' as their references.
        let mut arrays: Vec<HelperItems> = Vec::with_capacity(args.len() - 1);
        for a in &args[..args.len() - 1] {
            // A reference of several areas (a union) is not one array: the whole result is
            // #VALUE! (as Excel).
            match self.helper_items(a) {
                // A second or later array that is a plain scalar (a number, text, logical or
                // error value that is neither a reference nor an array) makes the whole result
                // #VALUE!; a plain scalar first array is a 1x1 array (as Excel).
                Ok(items) if items.plain && !arrays.is_empty() => return err(CellError::Value),
                Ok(items) => arrays.push(items),
                Err(None) => return err(CellError::Value),
                // A first array that is one plain error value (not an array, not a reference) is
                // the whole result: the LAMBDA is not called (MAP(1/0,f) is #DIV/0!, as Excel).
                Err(Some(e)) if arrays.is_empty() => return err(e),
                Err(Some(_)) => return err(CellError::Value),
            }
        }
        let rows = arrays.iter().map(|a| a.values.rows).max().unwrap_or(1);
        let cols = arrays.iter().map(|a| a.values.cols).max().unwrap_or(1);
        let Some(n) = broadcast_len(rows, cols) else { return err(CellError::Num) };
        // The LAMBDA takes one parameter per array (and optional ones past those).
        if !takes_args(&l, arrays.len()) {
            return err(CellError::Value);
        }
        let mut out = Vec::with_capacity(n);
        for r in 0..rows {
            for c in 0..cols {
                // Arrays of different shapes do not broadcast: a position past the end of
                // any array is #N/A, even for a single row or column (as Excel).
                let given: Option<Vec<Ev>> = arrays.iter().map(|a| a.item(r, c)).collect();
                let Some(given) = given else {
                    out.push(Value::Error(CellError::NA));
                    continue;
                };
                let v = self.call_lambda_values(&l, bind_helper(&l, given));
                let Some(one) = single(self.deref(v)) else { return err(CellError::Calc) };
                out.push(one);
            }
        }
        // A blank the LAMBDA hands back (an empty cell of a mapped range) is a blank
        // element: COUNTA counts it, as for the arrays VSTACK or SORT lay out.
        let marks: Vec<bool> = out.iter().map(|v| matches!(v, Value::Empty)).collect();
        match Array::new(rows, cols, out) {
            Some(mut a) => {
                a.blanks = marks.contains(&true).then_some(marks);
                Ev::V(Value::from(a))
            }
            None => err(CellError::Calc),
        }
    }

    /// REDUCE or SCAN (`is_scan`).
    fn reduce_scan(&mut self, is_scan: bool, args: &[Expr]) -> Ev {
        let scalar = std::mem::take(&mut self.scalar_reduce);
        if args.len() != 3 {
            return err(CellError::Value);
        }
        // The elements of a range are passed as references to their cells; a union is
        // #VALUE! (as Excel).
        let items = match self.helper_items(&args[1]) {
            Ok(items) => items,
            Err(e) => return err(e.unwrap_or(CellError::Value)),
        };
        let (rows, cols, n) = (items.values.rows, items.values.cols, items.values.data.len());
        // An omitted initial value (`REDUCE(,array,f)`) starts from the first element, and
        // the function runs from the second on; SCAN's first result is that element.
        // Otherwise the initial value is passed as evaluated: a reference stays one.
        let seeded = matches!(args[0], Expr::Missing);
        let mut acc = if seeded {
            items.item_at(0).unwrap_or(Ev::V(Value::Empty))
        } else {
            match self.eval(&args[0]) {
                l @ Ev::L(_) => Ev::V(self.deref(l)),
                ev => ev,
            }
        };
        let Some(l) = self.lambda_arg(args.get(2), 2) else { return err(CellError::Value) };
        if !takes_args(&l, 2) {
            return err(CellError::Value);
        }
        let mut scan = Vec::with_capacity(n);
        if seeded && is_scan {
            let v = self.deref(acc);
            let Some(one) = single(v.clone()) else { return err(CellError::Calc) };
            scan.push(one);
            acc = Ev::V(v);
        }
        for i in usize::from(seeded)..n {
            let x = items.item_at(i).unwrap_or(Ev::V(Value::Empty));
            let r = self.call_lambda_values(&l, bind_helper(&l, vec![acc, x]));
            // SCAN's next accumulator is the value it lays out; REDUCE's is the call's
            // result as it came, so a reference (a range, a union) stays one.
            acc = if is_scan {
                let v = self.deref(r);
                let Some(one) = single(v.clone()) else { return err(CellError::Calc) };
                scan.push(one);
                Ev::V(v)
            } else {
                r
            };
        }
        if is_scan {
            Ev::V(Array::new(rows, cols, scan).map(Value::from).unwrap_or(Value::Error(CellError::Calc)))
        } else {
            // REDUCE hands back the final result as it came: an array or reference stays
            // whole for a consumer that takes ranges (SUM), while a scalar parameter reads
            // a returned reference by implicit intersection.
            match acc {
                r @ Ev::R(_) if scalar => self.intersect_ev(r),
                r => r,
            }
        }
    }

    pub(super) fn higher_order(&mut self, name: &str, args: &[Expr]) -> Ev {
        match name {
            "MAP" => self.map_fn(args),
            "REDUCE" | "SCAN" => self.reduce_scan(name == "SCAN", args),
            "BYROW" | "BYCOL" => {
                // A missing function is #CALC! (BYCOL(J1:K5), measured).
                if args.len() == 1 {
                    return err(CellError::Calc);
                }
                if args.len() != 2 {
                    return err(CellError::Value);
                }
                // A union is not one array: the whole result is #VALUE! (as Excel).
                let items = match self.helper_items(&args[0]) {
                    Ok(items) => items,
                    Err(e) => return err(e.unwrap_or(CellError::Value)),
                };
                let arr = items.values.clone();
                let Some(l) = self.lambda_arg(args.get(1), 1) else { return err(CellError::Value) };
                if !takes_args(&l, 1) {
                    return err(CellError::Value);
                }
                let by_row = name == "BYROW";
                // Arithmetic straight on a range's row (column), passed as a reference, fails
                // within that row (column) as #VALUE!; any other result of more than one
                // element, returned or computed, fails the whole helper as #CALC! (as Excel).
                let mut body = &l.body;
                while let Expr::Paren(inner) = body {
                    body = inner;
                }
                let arithmetic_on_range = matches!(items.source, Source::Cells(_))
                    && matches!(
                        body,
                        Expr::Binary(BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Pow, _, _)
                            | Expr::Unary(UnOp::Neg | UnOp::Plus | UnOp::Percent, _)
                    );
                let n = if by_row { arr.rows } else { arr.cols };
                let mut out = Vec::with_capacity(n);
                for i in 0..n {
                    let slice: Vec<Value> = if by_row {
                        (0..arr.cols).map(|c| arr.get(i, c).cloned().unwrap_or_default()).collect()
                    } else {
                        (0..arr.rows).map(|r| arr.get(r, i).cloned().unwrap_or_default()).collect()
                    };
                    // A range's row (column) is passed as a reference to it, as MAP passes
                    // cells; a row (column) of an array of references that is one reference is
                    // passed as that reference.
                    let one_ref = match &items.source {
                        Source::Cells(x) => {
                            let range = if by_row {
                                let row = x.range.start.row.saturating_add(i as u32);
                                RangeRef::new(CellRef::new(row, x.range.start.col), CellRef::new(row, x.range.end.col))
                            } else {
                                let col = x.range.start.col.saturating_add(i as u32);
                                RangeRef::new(CellRef::new(x.range.start.row, col), CellRef::new(x.range.end.row, col))
                            };
                            Some(Ev::R(vec![Area { range, ..*x }]))
                        }
                        Source::Refs(_) if slice.len() == 1 => {
                            if by_row {
                                items.item(i, 0)
                            } else {
                                items.item(0, i)
                            }
                        }
                        _ => None,
                    };
                    let given = match one_ref {
                        Some(ev) => ev,
                        None => Ev::V(if by_row { Array::row(slice) } else { Array::column(slice) }.into()),
                    };
                    let r = self.call_lambda_values(&l, bind_helper(&l, vec![given]));
                    let one = match single(self.deref(r)) {
                        Some(one) => one,
                        None if arithmetic_on_range => Value::Error(CellError::Value),
                        None => return err(CellError::Calc),
                    };
                    out.push(one);
                }
                let a = if by_row { Array::column(out) } else { Array::row(out) };
                Ev::V(a.into())
            }
            "MAKEARRAY" => {
                if args.len() != 3 {
                    return err(CellError::Value);
                }
                let (rows, cols) = match (self.arg_num(args, 0, 0.0), self.arg_num(args, 1, 0.0)) {
                    (Ok(r), Ok(c)) => (r, c),
                    (Err(e), _) | (_, Err(e)) => return err(e),
                };
                // Sizes must be whole numbers: a fractional size is #VALUE!, not rounded down.
                if rows.fract() != 0.0 || cols.fract() != 0.0 {
                    return err(CellError::Value);
                }
                if rows < 1.0 || cols < 1.0 || rows * cols > MAX_CELLS as f64 {
                    return err(CellError::Value);
                }
                let Some(l) = self.lambda_arg(args.get(2), 2) else { return err(CellError::Value) };
                if !takes_args(&l, 2) {
                    return err(CellError::Value);
                }
                let (rows, cols) = (rows as usize, cols as usize);
                let mut out = Vec::with_capacity(rows * cols);
                for r in 0..rows {
                    for c in 0..cols {
                        let given = vec![Ev::V(Value::number(r as f64 + 1.0)), Ev::V(Value::number(c as f64 + 1.0))];
                        let v = self.call_lambda_values(&l, bind_helper(&l, given));
                        // An element that is a multi-area reference is #CALC! (as Excel).
                        if matches!(&v, Ev::R(areas) if areas.len() > 1) {
                            return err(CellError::Calc);
                        }
                        let Some(one) = single(self.deref(v)) else { return err(CellError::Calc) };
                        out.push(one);
                    }
                }
                Ev::V(Array::new(rows, cols, out).map(Value::from).unwrap_or(Value::Error(CellError::Calc)))
            }
            _ => err(CellError::Name),
        }
    }
}

fn map_as_array(v: Value) -> Arc<Array> {
    match v {
        Value::Array(a) => a,
        other => Arc::new(Array::scalar(other)),
    }
}

/// Where a LAMBDA helper's elements come from.
enum Source {
    /// A computed array: its values.
    Values,
    /// A single-area reference whose cells the values hold one for one: each cell's reference.
    Cells(Area),
    /// An array of references (OFFSET or INDIRECT with array arguments): each its own reference.
    Refs(RefArray),
}

/// The array argument of a LAMBDA helper, as values and as what each element is passed as.
struct HelperItems {
    values: Arc<Array>,
    source: Source,
    /// The argument was a plain scalar: neither a reference nor an array.
    plain: bool,
}

impl HelperItems {
    /// The element at row `r`, column `c`, as passed to the LAMBDA; `None` past the end.
    fn item(&self, r: usize, c: usize) -> Option<Ev> {
        let v = self.values.get(r, c)?;
        Some(match &self.source {
            Source::Values => Ev::V(v.clone()),
            Source::Cells(area) => {
                let row = area.range.start.row.saturating_add(u32::try_from(r).ok()?);
                let col = area.range.start.col.saturating_add(u32::try_from(c).ok()?);
                Ev::R(vec![Area { range: RangeRef::cell(CellRef { row, col }), ..*area }])
            }
            Source::Refs(m) if r < m.rows && c < m.cols => {
                r.checked_mul(m.cols).and_then(|i| i.checked_add(c)).and_then(|i| m.refs.get(i)).cloned()?
            }
            Source::Refs(_) => Ev::V(v.clone()),
        })
    }

    /// The `i`th element in row-major order.
    fn item_at(&self, i: usize) -> Option<Ev> {
        let cols = self.values.cols.max(1);
        self.item(i / cols, i % cols)
    }
}

/// Whether `l` takes a helper's `n` arguments: at least `n` parameters, any past those optional.
fn takes_args(l: &Lambda, n: usize) -> bool {
    l.params.len() >= n && l.required <= n
}

/// The parameters of `l` bound to a helper's arguments; optional ones past those bind as omitted.
fn bind_helper(l: &Lambda, given: Vec<Ev>) -> Vec<(String, Ev)> {
    let mut given = given.into_iter();
    l.params.iter().map(|p| (p.clone(), given.next().unwrap_or(Ev::V(Value::Empty)))).collect()
}
