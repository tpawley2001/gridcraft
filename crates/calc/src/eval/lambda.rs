use super::MAX_LAMBDA_CALLS;
use super::array::{broadcast_len, single};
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
                Some(e) => self.eval(e),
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
            let val = self.eval(v);
            self.env.push((n.clone(), val));
        }
        let r = match args.last() {
            Some(body) => self.eval(body),
            None => err(CellError::Value),
        };
        self.env.truncate(base);
        r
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
        // Each array with, for a single-area reference whose cells it holds one for one,
        // that area: its elements are passed as references to their cells (ISREF is TRUE).
        let mut arrays: Vec<(Arc<Array>, Option<Area>)> = Vec::with_capacity(args.len() - 1);
        for a in &args[..args.len() - 1] {
            let ev = self.eval(a);
            // A reference of several areas (a union) is not one array: the whole result is
            // #VALUE! (as Excel).
            if matches!(&ev, Ev::R(areas) if areas.len() > 1) {
                return err(CellError::Value);
            }
            // A first array that is one plain error value (not an array, not a reference) is
            // the whole result: the LAMBDA is not called (MAP(1/0,f) is #DIV/0!, as Excel).
            if arrays.is_empty()
                && let Ev::V(Value::Error(e)) = ev
            {
                return err(e);
            }
            let area = match &ev {
                Ev::R(areas) => match areas.as_slice() {
                    [one] => Some(*one),
                    _ => None,
                },
                _ => None,
            };
            let arr = map_as_array(self.deref(ev));
            let area = area.filter(|x| x.range.height() as usize == arr.rows && x.range.width() as usize == arr.cols);
            arrays.push((arr, area));
        }
        let rows = arrays.iter().map(|(a, _)| a.rows).max().unwrap_or(1);
        let cols = arrays.iter().map(|(a, _)| a.cols).max().unwrap_or(1);
        let Some(n) = broadcast_len(rows, cols) else { return err(CellError::Num) };
        // The LAMBDA takes one parameter per array.
        if l.params.len() != arrays.len() {
            return err(CellError::Value);
        }
        let mut out = Vec::with_capacity(n);
        for r in 0..rows {
            for c in 0..cols {
                // Arrays of different shapes do not broadcast: a position past the end of
                // any array is #N/A, even for a single row or column (as Excel).
                let mut bound = Vec::with_capacity(arrays.len());
                let mut missing = false;
                for (p, (a, area)) in l.params.iter().zip(arrays.iter()) {
                    let v = match (a.get(r, c), area) {
                        (None, _) => {
                            missing = true;
                            break;
                        }
                        (Some(_), Some(area)) => {
                            let cell = CellRef { row: area.range.start.row + r as u32, col: area.range.start.col + c as u32 };
                            Ev::R(vec![Area { zero_blanks: area.zero_blanks, sheet: area.sheet, range: RangeRef::cell(cell) }])
                        }
                        (Some(v), None) => Ev::V(v.clone()),
                    };
                    bound.push((p.clone(), v));
                }
                if missing {
                    out.push(Value::Error(CellError::NA));
                    continue;
                }
                let v = self.call_lambda_values(&l, bound);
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

    /// The array argument of SCAN, REDUCE, BYROW or BYCOL. One plain error value (not an array,
    /// not a reference) is the helper's whole result, without calling the LAMBDA; a 1x1 array or
    /// a single-cell reference holding an error is an ordinary one-element array (as Excel).
    fn helper_array(&mut self, e: &Expr) -> Result<Value, CellError> {
        match self.eval(e) {
            Ev::V(Value::Error(e)) => Err(e),
            ev => Ok(self.deref(ev)),
        }
    }

    pub(super) fn higher_order(&mut self, name: &str, args: &[Expr]) -> Ev {
        let as_array = |v: Value| -> Arc<Array> {
            match v {
                Value::Array(a) => a,
                other => Arc::new(Array::scalar(other)),
            }
        };
        match name {
            "MAP" => self.map_fn(args),
            "REDUCE" | "SCAN" => {
                let scalar = std::mem::take(&mut self.scalar_reduce);
                if args.len() != 3 {
                    return err(CellError::Value);
                }
                let arr = match self.helper_array(&args[1]) {
                    Ok(v) => as_array(v),
                    Err(e) => return err(e),
                };
                // An omitted initial value (`REDUCE(,array,f)`) starts from the first element, and
                // the function runs from the second on; SCAN's first result is that element.
                let seeded = matches!(args[0], Expr::Missing);
                let mut acc = if seeded { arr.data.first().cloned().unwrap_or_default() } else { self.value(&args[0]) };
                let Some(l) = self.lambda_arg(args.get(2), 2) else { return err(CellError::Value) };
                if l.params.len() != 2 {
                    return err(CellError::Value);
                }
                let mut scan = Vec::with_capacity(arr.data.len());
                // REDUCE hands back the final call's result as it came: an array or reference
                // stays whole for a consumer that takes ranges (SUM), while a scalar parameter
                // reads a returned reference by implicit intersection.
                let mut last = None;
                if seeded {
                    let Some(one) = single(acc.clone()) else { return err(CellError::Calc) };
                    scan.push(one);
                }
                for v in arr.data.iter().skip(usize::from(seeded)) {
                    let bound = vec![(l.params[0].clone(), Ev::V(acc.clone())), (l.params[1].clone(), Ev::V(v.clone()))];
                    let r = self.call_lambda_values(&l, bound);
                    acc = self.deref(r.clone());
                    last = Some(r);
                    if name == "SCAN" {
                        let Some(one) = single(acc.clone()) else { return err(CellError::Calc) };
                        scan.push(one);
                    }
                }
                if name == "SCAN" {
                    Ev::V(Array::new(arr.rows, arr.cols, scan).map(Value::from).unwrap_or(Value::Error(CellError::Calc)))
                } else {
                    match last {
                        Some(r @ Ev::R(_)) if scalar => self.intersect_ev(r),
                        Some(r) => r,
                        None => Ev::V(acc),
                    }
                }
            }
            "BYROW" | "BYCOL" => {
                // A missing function is #CALC! (BYCOL(J1:K5), measured).
                if args.len() == 1 {
                    return err(CellError::Calc);
                }
                if args.len() != 2 {
                    return err(CellError::Value);
                }
                // One plain error value is the whole result (see `helper_array`). A single-area
                // reference whose cells the array holds one for one: each row (column) is passed
                // as a reference to it, as MAP passes cells.
                let source = match self.eval(&args[0]) {
                    // A union is not one array: the whole result is #VALUE! (as Excel).
                    Ev::R(areas) if areas.len() > 1 => return err(CellError::Value),
                    Ev::V(Value::Error(e)) => return err(e),
                    ev => ev,
                };
                let area = match &source {
                    Ev::R(areas) => match areas.as_slice() {
                        [one] => Some(*one),
                        _ => None,
                    },
                    _ => None,
                };
                let arr = as_array(self.deref(source));
                let area = area.filter(|x| x.range.height() as usize == arr.rows && x.range.width() as usize == arr.cols);
                let Some(l) = self.lambda_arg(args.get(1), 1) else { return err(CellError::Value) };
                let Some(p) = l.params.first().cloned() else { return err(CellError::Value) };
                if l.params.len() != 1 {
                    return err(CellError::Value);
                }
                let by_row = name == "BYROW";
                let mut body = &l.body;
                while let Expr::Paren(inner) = body {
                    body = inner;
                }
                let arithmetic = matches!(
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
                    let bound = match area {
                        Some(x) => {
                            let range = if by_row {
                                let row = x.range.start.row.saturating_add(i as u32);
                                RangeRef::new(CellRef::new(row, x.range.start.col), CellRef::new(row, x.range.end.col))
                            } else {
                                let col = x.range.start.col.saturating_add(i as u32);
                                RangeRef::new(CellRef::new(x.range.start.row, col), CellRef::new(x.range.end.row, col))
                            };
                            Ev::R(vec![Area { range, ..x }])
                        }
                        None => Ev::V((if by_row { Array::row(slice) } else { Array::column(slice) }).into()),
                    };
                    let r = self.call_lambda_values(&l, vec![(p.clone(), bound)]);
                    let one = match single(self.deref(r)) {
                        Some(one) => one,
                        // A multi-value arithmetic result fails within this row/column;
                        // a directly returned array or reference still fails the whole helper.
                        None if arithmetic => Value::Error(CellError::Value),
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
                if l.params.len() != 2 {
                    return err(CellError::Value);
                }
                let (rows, cols) = (rows as usize, cols as usize);
                let mut out = Vec::with_capacity(rows * cols);
                for r in 0..rows {
                    for c in 0..cols {
                        let bound = vec![
                            (l.params[0].clone(), Ev::V(Value::number(r as f64 + 1.0))),
                            (l.params[1].clone(), Ev::V(Value::number(c as f64 + 1.0))),
                        ];
                        let v = self.call_lambda_values(&l, bound);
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
