use super::array::{Acc, Agg, broadcast_dim, broadcast_len, map_unary, zip2, zip3};
use super::format::same_kind;
use super::reference_fns::{RefArg, RefArray, lifted_ref_errors};
use super::special::{ev_shape, linked_parts, resized_lookup_result, resized_sum_range, resizes_lookup_result, resizes_sum_range, takes_reference};
use super::{Area, Arg, Array, CellError, Ev, Evaluator, Expr, FnCtx, Lambda, MAX_CELLS, Pipe, Value, compare, err};
use gridcraft_core::{CellRef, RangeRef};
use gridcraft_formula::{BinOp, StructRef};
use std::sync::Arc;

impl<'h> Evaluator<'h> {
    /// `IF` with an array condition: element-wise.
    pub(super) fn if_elementwise(&mut self, arr: &Array, args: &[Expr]) -> Ev {
        let t = self.arg_val(args, 1).unwrap_or(Value::Bool(true));
        let f = if args.len() > 2 { self.arg_val(args, 2).unwrap_or(Value::Bool(false)) } else { Value::Bool(false) };
        Ev::V(zip3(arr, &t, &f, |c, t, f| match c.to_bool() {
            Ok(true) => t.clone(),
            Ok(false) => f.clone(),
            Err(e) => Value::Error(e),
        }))
    }

    pub(super) fn call(&mut self, name: &str, args: &[Expr]) -> Ev {
        // A LAMBDA given a name binds what it is given; a worksheet function takes a 3-D reference
        // only where Excel's list says so.
        let ok = accepts_three_d(name) || !super::is_known_function(name);
        let saved = std::mem::replace(&mut self.three_d_ok, ok);
        let r = self.call_function(name, args);
        self.three_d_ok = saved;
        r
    }

    fn call_function(&mut self, name: &str, args: &[Expr]) -> Ev {
        match name {
            "IF" => self.if_call(args),
            "IFS" => self.ifs_call(args),
            "IFERROR" | "IFNA" => self.if_error_call(name, args),
            "CHOOSE" => self.choose_call(args),
            "SWITCH" => self.switch_call(args),
            "ROW" | "COLUMN" => self.row_column_call(name, args),
            "T" => {
                if args.len() != 1 {
                    return err(CellError::Value);
                }
                let arg = self.ref_arg(&args[0]);
                self.lift_refs(vec![arg], |s, mut evs| match evs.pop() {
                    Some(ev) => s.t_of(ev),
                    None => err(CellError::Value),
                })
            }
            "ROWS" | "COLUMNS" => {
                if args.len() != 1 {
                    return err(CellError::Value);
                }
                let is_rows = name == "ROWS";
                // An omitted LAMBDA parameter has no shape: #VALUE!, as Excel.
                if self.is_omitted_param(&args[0]) {
                    return err(CellError::Value);
                }
                // An array of references is one argument: its own shape, not each element's.
                let arg = match self.first_ref_arg(&args[0]) {
                    RefArg::Many(m) => return Ev::V(Value::number(if is_rows { m.rows } else { m.cols } as f64)),
                    one => one,
                };
                self.lift_refs(vec![arg], |_, mut evs| match evs.pop() {
                    Some(Ev::R(a)) => match a.as_slice() {
                        [a] => Ev::V(Value::number(if is_rows { a.range.height() } else { a.range.width() } as f64)),
                        _ => err(CellError::Ref),
                    },
                    Some(Ev::V(Value::Array(arr))) => Ev::V(Value::number(if is_rows { arr.rows } else { arr.cols } as f64)),
                    Some(Ev::V(Value::Error(e))) => err(e),
                    Some(Ev::V(_) | Ev::CappedText(_)) => Ev::V(Value::Number(1.0)),
                    Some(Ev::L(_) | Ev::Refs(_)) | None => err(CellError::Value),
                })
            }
            // N of OFFSET/INDIRECT with array arguments: one result per reference.
            "N" if args.len() == 1 && makes_reference_array(&args[0]) => {
                let arg = self.ref_arg(&args[0]);
                self.lift_refs(vec![arg], |s, mut evs| match evs.pop() {
                    Some(ev) => s.builtin_evaluated(name, args, ev),
                    None => err(CellError::Value),
                })
            }
            // COUNTBLANK and PHONETIC take a reference: one result per reference of an array of
            // them, one #VALUE! per element of a computed array.
            "COUNTBLANK" | "PHONETIC" if args.len() == 1 => {
                let arg = self.ref_param(&args[0]);
                self.lift_refs(vec![arg], |s, mut evs| match evs.pop() {
                    Some(ev) => {
                        if let Some(refused) = s.refused_reference(name, 0, &ev, &args[0]) {
                            return refused;
                        }
                        // A 3-D reference, refused by `ref_param`.
                        if let Ev::V(Value::Error(e)) = ev {
                            return err(e);
                        }
                        // PHONETIC of a range reads its top-left cell.
                        let ev = match ev {
                            Ev::R(areas) if name == "PHONETIC" => match areas.first() {
                                Some(a) => Ev::R(vec![Area { range: RangeRef::cell(a.range.start), ..*a }]),
                                None => err(CellError::Ref),
                            },
                            ev => ev,
                        };
                        s.builtin_evaluated(name, args, ev)
                    }
                    None => err(CellError::Value),
                })
            }
            "AREAS" => {
                let Some(a) = args.first() else { return err(CellError::Value) };
                // A LET name or LAMBDA parameter bound to an array of references: one count per
                // element (`LAMBDA(x,AREAS(x))(OFFSET(A1,{0,1},0))` is {1,1}, as Excel).
                let arg = if self.is_bound_refs(a) { self.ref_arg(a) } else { self.ref_param(a) };
                self.lift_refs(vec![arg], |_, mut evs| match evs.pop() {
                    Some(Ev::R(a)) => Ev::V(Value::number(a.len() as f64)),
                    Some(Ev::V(Value::Error(e))) => err(e),
                    _ => err(CellError::Value),
                })
            }
            "ISREF" => {
                let Some(a) = args.first() else { return Ev::V(Value::Bool(false)) };
                // IFERROR and IFNA give a value, never a reference (as Excel), though the
                // single-cell reference they keep internally preserves a blank.
                if super::is_if_error_call(a) {
                    return Ev::V(Value::Bool(false));
                }
                match self.first_ref_arg(a) {
                    RefArg::One(ev) => Ev::V(Value::Bool(matches!(ev, Ev::R(_)))),
                    // An array of references is an array, not a reference.
                    RefArg::Many(_) => Ev::V(Value::Bool(false)),
                }
            }
            "ISFORMULA" | "FORMULATEXT" => {
                let Some(a) = args.first() else { return err(CellError::NA) };
                // A union or an intersection is read at its first area, and the result is an
                // array shaped like that area even for one cell (`FORMULATEXT((A1,B2))` is
                // `{#N/A}`), as Excel.
                let mut inner = a;
                while let Expr::Paren(e) = inner {
                    inner = e;
                }
                let intersection = matches!(inner, Expr::Binary(BinOp::Intersect, ..));
                let arg = self.ref_param(a);
                self.lift_refs(vec![arg], |s, mut evs| match evs.pop() {
                    Some(Ev::R(a)) => match a.first() {
                        Some(first) if intersection || a.len() > 1 => match s.formula_info(name, first) {
                            Ev::V(v @ Value::Array(_)) => Ev::V(v),
                            Ev::V(v) => Ev::V(Value::from(Array::row(vec![v]))),
                            ev => ev,
                        },
                        Some(a) => s.formula_info(name, a),
                        None => err(CellError::NA),
                    },
                    Some(Ev::V(Value::Error(e))) if !matches!(e, CellError::NA) => err(e),
                    _ => err(CellError::NA),
                })
            }
            "SHEET" | "SHEETS" => self.sheet_call(name, args),
            "OFFSET" => self.offset(args),
            "INDIRECT" => self.indirect(args),
            // A file's `_xlfn.ANCHORARRAY(<expression>)` whose argument isn't a plain reference (the
            // parser turns `ANCHORARRAY(A1)` into `A1#`): the spill operator applied to whatever
            // reference the expression gives. The anchor isn't known before evaluation, so the
            // formula recalculates every time, like OFFSET.
            "ANCHORARRAY" => {
                self.host.note_volatile();
                match args {
                    [x] => self.unary(super::UnOp::Spill, x),
                    _ => err(CellError::Value),
                }
            }
            "INDEX" => self.index(args),
            "DROP" => self.drop_ref(args),
            "TAKE" => self.take_ref(args),
            "TRANSPOSE" | "WRAPROWS" | "WRAPCOLS" => self.single_blank_shape(name, args),
            "XLOOKUP" => self.xlookup(args),
            "CELL" => self.cell_info(args),
            "TRIMRANGE" => self.trimrange(args),
            "GETPIVOTDATA" => self.getpivotdata(args),
            "SUBTOTAL" | "AGGREGATE" => self.subtotal(name, args),
            "TEXT" => {
                if args.len() != 2 {
                    return err(CellError::Value);
                }
                let source = self.arg_ev(args, 0).unwrap_or(Ev::V(Value::Empty));
                let v = if matches!(source, Ev::CappedText(_)) { Value::Error(CellError::Value) } else { self.deref(source) };
                let f = self.arg_val(args, 1).unwrap_or_default();
                let sys = self.host.workbook().date_system;
                let one = |v: &Value, f: &Value| -> Value {
                    if let Value::Error(e) = v {
                        return Value::Error(*e);
                    }
                    let code = match f.to_text() {
                        Ok(c) => c,
                        Err(e) => return Value::Error(e),
                    };
                    match gridcraft_numfmt::text_function(v, &code, sys) {
                        Ok(s) => Value::text(s),
                        Err(e) => Value::Error(e),
                    }
                };
                Ev::V(zip2(&v, &f, one))
            }
            "LET" => self.let_(args),
            "LAMBDA" => {
                if args.is_empty() {
                    return err(CellError::Value);
                }
                let mut params = Vec::new();
                let mut required = 0;
                for p in &args[..args.len() - 1] {
                    match p {
                        Expr::Name(n) if n.starts_with('[') && n.ends_with(']') => {
                            params.push(n.trim_start_matches('[').trim_end_matches(']').to_string())
                        }
                        Expr::Name(n) => {
                            params.push(n.clone());
                            required = params.len();
                        }
                        // An optional parameter `[y]` parses as a structured reference with no table.
                        Expr::Struct(StructRef { table, specifiers, col_start: Some(n), col_end: None })
                            if table.is_empty() && specifiers.is_empty() =>
                        {
                            params.push(n.clone())
                        }
                        _ => return err(CellError::Value),
                    }
                }
                let Some(body) = args.last() else { return err(CellError::Value) };
                Ev::L(Arc::new(Lambda { params, required, body: body.clone(), env: self.env.clone() }))
            }
            "ISOMITTED" => {
                let r = args.first().is_some_and(|a| self.is_omitted_param(a));
                Ev::V(Value::Bool(r))
            }
            "MAP" | "REDUCE" | "SCAN" | "BYROW" | "BYCOL" | "MAKEARRAY" => self.higher_order(name, args),
            "GROUPBY" | "PIVOTBY" => {
                // The aggregation may be a function given by name (`SUM`), or several stacked
                // (`HSTACK(SUM,MAX)`): pass their names.
                let i = if name == "GROUPBY" { 2 } else { 3 };
                match args.get(i).and_then(|a| self.functions_by_name(a)) {
                    Some(f) => {
                        let mut args = args.to_vec();
                        if let Some(a) = args.get_mut(i) {
                            *a = f;
                        }
                        self.builtin(name, &args)
                    }
                    None => self.builtin(name, args),
                }
            }
            // A LAMBDA that is not called is a value of its own kind (TYPE 128), not an error.
            "TYPE" | "ERROR.TYPE" | "ISERROR" | "ISERR" if args.len() == 1 => match self.eval_param(name, 0, &args[0]) {
                Ev::L(_) => match name {
                    "TYPE" => Ev::V(Value::Number(128.0)),
                    "ERROR.TYPE" => err(CellError::NA),
                    _ => Ev::V(Value::Bool(false)),
                },
                Ev::CappedText(_) if name == "ERROR.TYPE" => Ev::V(Value::Number(CellError::Value.code() as f64)),
                // A 3-D reference has no value: these test the #REF! it reads as (TYPE 16), as Excel.
                Ev::R(areas) if super::is_three_d(&areas) => self.builtin_evaluated(name, args, err(CellError::Ref)),
                // A union has no one value: these test the #VALUE! it reads as (TYPE 16), as Excel.
                Ev::R(areas) if areas.len() > 1 => self.builtin_evaluated(name, args, err(CellError::Value)),
                ev => self.builtin_evaluated(name, args, ev),
            },
            "NOW" | "TODAY" | "RAND" | "RANDBETWEEN" | "RANDARRAY" => {
                self.host.note_volatile();
                self.builtin(name, args)
            }
            _ => self.builtin(name, args),
        }
    }

    /// Whether `e` names a LAMBDA parameter left out of the call (or given as an empty position).
    fn is_omitted_param(&self, e: &Expr) -> bool {
        matches!(e, Expr::Name(n) if self.env.iter().rev().find(|(k, _)| gridcraft_formula::same_name(k, n)).is_some_and(|(_, v)| matches!(v, Ev::V(Value::Empty))))
    }

    /// A range argument of the *IF(S) functions. IF with an array condition gives an array of
    /// values, not of references (as Excel), even when its branches are references: `#VALUE!`
    /// per element there (`SUMIF(IF({TRUE;FALSE},A1:A2,B1:B2),">1")` is `{#VALUE!;#VALUE!}`).
    fn criteria_range_arg(&mut self, a: &Expr) -> RefArg {
        let mut inner = a;
        while let Expr::Paren(x) = inner {
            inner = x;
        }
        if let Expr::Call(name, args) = inner
            && name.eq_ignore_ascii_case("IF")
            && let (Ev::V(Value::Array(result)), true) = self.if_parts(args)
        {
            return RefArg::Many(super::reference_fns::RefArray::refused_values(&result));
        }
        self.ref_param(a)
    }

    fn if_call(&mut self, args: &[Expr]) -> Ev {
        self.if_parts(args).0
    }

    /// IF's result, and whether its condition was an array (the result then is values,
    /// element by element).
    fn if_parts(&mut self, args: &[Expr]) -> (Ev, bool) {
        if args.is_empty() || args.len() > 3 {
            return (err(CellError::Value), false);
        }
        let condition = self.arg_val(args, 0).unwrap_or_default();
        if let Value::Array(array) = &condition {
            let when_true = self.arg_val(args, 1).unwrap_or(Value::Bool(true));
            let when_false = if args.len() > 2 { self.arg_val(args, 2).unwrap_or(Value::Bool(false)) } else { Value::Bool(false) };
            let result = zip3(array, &when_true, &when_false, |condition, when_true, when_false| match condition.to_bool() {
                Ok(true) => when_true.clone(),
                Ok(false) => when_false.clone(),
                Err(error) => Value::Error(error),
            });
            return (Ev::V(result), true);
        }
        let result = match condition.to_bool() {
            Ok(true) => match args.get(1) {
                Some(Expr::Missing) => Ev::V(Value::Empty),
                Some(expression) => self.eval(expression),
                None => Ev::V(Value::Bool(true)),
            },
            Ok(false) => match args.get(2) {
                Some(Expr::Missing) => Ev::V(Value::Empty),
                Some(expression) => self.eval(expression),
                None => Ev::V(Value::Bool(false)),
            },
            Err(error) => err(error),
        };
        (result, false)
    }

    /// `IFS`: the value of the first TRUE condition, `#N/A` when none is. Once a condition is an
    /// array, the rest is evaluated element by element, as `IF` is: each element takes the value
    /// of the first pair whose condition is TRUE there, or that condition's error.
    fn ifs_call(&mut self, args: &[Expr]) -> Ev {
        if args.len() < 2 || !args.len().is_multiple_of(2) {
            return err(CellError::Value);
        }
        let pairs = args.as_chunks::<2>().0;
        for (i, [c, v]) in pairs.iter().enumerate() {
            match self.value(c) {
                Value::Array(a) if a.data.len() > 1 => {
                    let first = (Value::Array(a), self.chosen_value(v));
                    return self.ifs_elementwise(first, pairs.get(i + 1..).unwrap_or_default());
                }
                cv => match cv.scalar().to_bool() {
                    Ok(true) => return self.chosen_result(v),
                    Ok(false) => {}
                    // A computed 1x1 array condition keeps its shape, as Excel (`IFS(SEQUENCE(1)/0,1)`).
                    Err(e) if matches!(cv, Value::Array(_)) => return Ev::V(Array::filled(1, 1, Value::Error(e)).into()),
                    Err(e) => return err(e),
                },
            }
        }
        err(CellError::NA)
    }

    /// The array path of [`Self::ifs_call`], from the first array condition (with its value) on.
    fn ifs_elementwise(&mut self, first: (Value, Value), rest: &[[Expr; 2]]) -> Ev {
        let mut pairs = vec![first];
        for [c, v] in rest {
            let c = self.value(c);
            let v = self.chosen_value(v);
            pairs.push((c, v));
        }
        let dims = |v: &Value| if let Value::Array(a) = v { (a.rows, a.cols) } else { (1, 1) };
        let (mut rows, mut cols) = (1, 1);
        for (c, v) in &pairs {
            for (r, k) in [dims(c), dims(v)] {
                rows = broadcast_dim(rows, r);
                cols = broadcast_dim(cols, k);
            }
        }
        let Some(n) = broadcast_len(rows, cols) else { return err(CellError::Num) };
        // Each result cell may read every pair.
        if !self.spend((n as u64).saturating_mul(pairs.len() as u64)) {
            return err(CellError::Calc);
        }
        let get = |v: &Value, r: usize, c: usize| if let Value::Array(a) = v { a.get_broadcast(r, c) } else { v.clone() };
        let mut data = Vec::with_capacity(n);
        for r in 0..rows {
            for c in 0..cols {
                let mut out = Value::Error(CellError::NA);
                for (cond, value) in &pairs {
                    match get(cond, r, c).to_bool() {
                        Ok(true) => {
                            out = get(value, r, c);
                            break;
                        }
                        Ok(false) => {}
                        Err(e) => {
                            out = Value::Error(e);
                            break;
                        }
                    }
                }
                data.push(out);
            }
        }
        Ev::V(Value::from(Array { rows, cols, data, blanks: None }))
    }

    /// The value of a chosen result, for an element-wise pick: an omitted one is 0.
    fn chosen_value(&mut self, result: &Expr) -> Value {
        match result {
            Expr::Missing => Value::Number(0.0),
            result => self.value(result),
        }
    }

    fn if_error_call(&mut self, name: &str, args: &[Expr]) -> Ev {
        if args.len() != 2 {
            return err(CellError::Value);
        }
        let value = match self.arg_ev(args, 0).unwrap_or(Ev::V(Value::Empty)) {
            // The blank elements a shaping function laid out (`HSTACK(A1,1)`) become 0, as Excel.
            Ev::V(Value::Array(a)) if a.blanks.is_some() => Ev::V(blank_elements_as_zero(&a)),
            // A union has no one value: it reads as #VALUE!, which IFERROR catches and IFNA
            // doesn't (as Excel).
            Ev::R(areas) if areas.len() > 1 => err(CellError::Value),
            v => v,
        };
        let na_only = name == "IFNA";
        let catches = |error: CellError| !na_only || error == CellError::NA;
        let result = match &value {
            // A scalar error hands back the fallback as it is (`IFERROR(NA(),J1:J3)` keeps a blank).
            Ev::V(Value::Error(error)) if catches(*error) => return self.eval(&args[1]),
            Ev::V(Value::Array(array)) if array.data.iter().any(|item| item.as_error().is_some_and(catches)) => {
                let alternate = self.arg_val(args, 1).unwrap_or_default();
                Ev::V(if_error_elements(array, &alternate, catches))
            }
            Ev::R(_) => self.if_error_reference(value.clone(), args, catches),
            _ => value,
        };
        self.no_blank_elements(result)
    }

    /// An empty element of an IFERROR/IFNA result over an array or a multi-cell range, from the
    /// value or from the fallback, is the number 0 (as Excel). Text "" stays text. A single-cell
    /// reference stays a reference.
    fn no_blank_elements(&mut self, result: Ev) -> Ev {
        let array = match result {
            Ev::V(Value::Array(array)) => array,
            Ev::R(_) => match self.deref(result.clone()) {
                Value::Array(array) => array,
                _ => return result,
            },
            result => return result,
        };
        if !array.data.iter().any(|item| matches!(item, Value::Empty)) {
            return Ev::V(Value::Array(array));
        }
        let data = array.data.iter().cloned().map(Value::empty_to_zero).collect();
        Ev::V(Array::new(array.rows, array.cols, data).map(Value::from).unwrap_or(Value::Error(CellError::Value)))
    }

    fn if_error_reference(&mut self, value: Ev, args: &[Expr], catches: impl Fn(CellError) -> bool + Copy) -> Ev {
        // A TRIMRANGE result that IFERROR turns into values has 0 for its empty cells.
        let zero_blanks = matches!(&value, Ev::R(areas) if areas.iter().any(|a| a.zero_blanks));
        let zeroed = |v: Value| match v {
            Value::Array(a) if zero_blanks => {
                let data = a.data.iter().cloned().map(Value::empty_to_zero).collect();
                Array::new(a.rows, a.cols, data).map(Value::from).unwrap_or(Value::Error(CellError::Value))
            }
            v if zero_blanks => v.empty_to_zero(),
            v => v,
        };
        match zeroed(self.deref(value.clone())) {
            Value::Error(error) if catches(error) => self.eval(&args[1]),
            Value::Array(ref array) if array.data.iter().any(|item| item.as_error().is_some_and(catches)) => {
                let alternate = self.arg_val(args, 1).unwrap_or_default();
                Ev::V(if_error_elements(array, &alternate, catches))
            }
            v if zero_blanks => Ev::V(v),
            _ => value,
        }
    }

    fn choose_call(&mut self, args: &[Expr]) -> Ev {
        if args.len() < 2 {
            return err(CellError::Value);
        }
        let index = self.value(&args[0]);
        if let Value::Array(_) = index {
            let Some(spec) = gridcraft_functions::lookup("CHOOSE") else { return err(CellError::Name) };
            let mut evaluated = vec![Arg::val(index)];
            for argument in &args[1..] {
                evaluated.push(Arg::val(self.value(argument)));
            }
            let mut context = FnCtx { ev: self, criteria: None, lambda: None, capped_text: false };
            return gridcraft_functions::call(spec, &evaluated, &mut context).pipe(Ev::V);
        }
        let index = match index.to_number() {
            Ok(number) => number.trunc() as i64,
            Err(error) => return err(error),
        };
        if index < 1 || index as usize >= args.len() {
            return err(CellError::Value);
        }
        self.eval(&args[index as usize])
    }

    /// The result IFS or SWITCH picked. Unlike IF and CHOOSE, which hand back an empty value for an
    /// omitted argument, these two return the number 0 (`=IFS(TRUE,)&"x"` is `0x` in Excel).
    fn chosen_result(&mut self, result: &Expr) -> Ev {
        match result {
            Expr::Missing => Ev::V(Value::Number(0.0)),
            result => self.eval(result),
        }
    }

    fn switch_call(&mut self, args: &[Expr]) -> Ev {
        if args.len() < 3 {
            return err(CellError::Value);
        }
        let value = match self.arg_val(args, 0).unwrap_or_default() {
            Value::Array(array) if array.data.len() > 1 => return self.switch_elementwise(&array, &args[1..]),
            // A computed 1x1 array holding an error stays a 1x1 array, as Excel.
            Value::Array(array) if matches!(array.data.first(), Some(Value::Error(_))) => return Ev::V(Value::Array(array)),
            value => value.scalar(),
        };
        if let Value::Error(error) = value {
            return err(error);
        }
        let choices = &args[1..];
        for pair in choices.as_chunks::<2>().0 {
            let (candidate, result) = (&pair[0], &pair[1]);
            // A case value that is an error is the result once SWITCH reaches it.
            let candidate = self.value(candidate).scalar();
            if let Value::Error(error) = candidate {
                return err(error);
            }
            if switch_matches(&value, &candidate) {
                return self.chosen_result(result);
            }
        }
        if let Some(default) = choices.get(choices.len().saturating_sub(1)).filter(|_| choices.len() % 2 == 1) {
            self.chosen_result(default)
        } else {
            err(CellError::NA)
        }
    }

    /// The array path of [`Self::switch_call`]: each element of the expression is switched on its
    /// own, giving an array of the expression's shape.
    fn switch_elementwise(&mut self, array: &Array, choices: &[Expr]) -> Ev {
        let pairs: Vec<(Value, Value)> = choices
            .as_chunks::<2>()
            .0
            .iter()
            .map(|[candidate, result]| {
                let candidate = self.value(candidate).scalar();
                (candidate, self.chosen_value(result))
            })
            .collect();
        let default = match choices.len() % 2 {
            1 => choices.last().map(|d| self.chosen_value(d)),
            _ => None,
        };
        // The output is the broadcast of `expr` with every array-valued result and default: a
        // dimension of 1 repeats, a shorter one reads #N/A outside it.
        let (mut rows, mut cols) = (array.rows, array.cols);
        for result in pairs.iter().map(|(_, r)| r).chain(default.iter()) {
            if let Value::Array(a) = result {
                rows = rows.max(a.rows);
                cols = cols.max(a.cols);
            }
        }
        let cells = (rows as u64).saturating_mul(cols as u64);
        if !self.spend(cells.saturating_mul(pairs.len() as u64 + 1)) {
            return err(CellError::Calc);
        }
        let pick = |result: &Value, r: usize, c: usize| match result {
            Value::Array(a) => a.get_broadcast(r, c),
            v => v.clone(),
        };
        let mut data = Vec::with_capacity(usize::try_from(cells).unwrap_or(0));
        for r in 0..rows {
            for c in 0..cols {
                let value = array.get_broadcast(r, c);
                let mut out = None;
                if let Value::Error(error) = value {
                    out = Some(Value::Error(error));
                }
                for (candidate, result) in &pairs {
                    if out.is_some() {
                        break;
                    }
                    if let Value::Error(error) = candidate {
                        out = Some(Value::Error(*error));
                    } else if switch_matches(&value, candidate) {
                        out = Some(pick(result, r, c));
                    }
                }
                data.push(out.unwrap_or_else(|| default.as_ref().map_or(Value::Error(CellError::NA), |d| pick(d, r, c))));
            }
        }
        Array::new(rows, cols, data).map_or_else(|| err(CellError::Value), |a| Ev::V(a.into()))
    }

    /// `T(value)`: text as it is, anything else empty text. A reference to more than one cell is
    /// read at its top-left cell, not by implicit intersection (`T(A1:C1)` in row 5 is `""` when
    /// A1 is a number, where `@A1:C1` would be `#VALUE!`). A union is read at its first area's
    /// top-left cell, as N reads it.
    fn t_of(&mut self, ev: Ev) -> Ev {
        // Text longer than 255 characters (counted like LEN) is refused: a cell's text gives empty
        // text, a computed text #VALUE! (measured).
        let is_ref = matches!(ev, Ev::R(_));
        let value = match ev {
            Ev::R(areas) => match areas.as_slice() {
                [area] if area.range.is_single() => self.deref(Ev::R(areas)).scalar(),
                [area, ..] => self.host.cell_value(area.sheet, area.range.start),
                [] => self.deref(Ev::R(areas)).scalar(),
            },
            // A computed array (not a reference) is converted element by element, like N.
            ev => match self.deref(ev) {
                Value::Array(arr) => {
                    let data = arr.data.iter().map(|v| t_value(v.clone())).collect();
                    return Ev::V(Value::from(Array { rows: arr.rows, cols: arr.cols, data, blanks: None }));
                }
                v => v,
            },
        };
        match t_value(value) {
            Value::Error(e) => err(e),
            Value::Text(t) if t.encode_utf16().count() > 255 => {
                if is_ref {
                    Ev::V(Value::Text("".into()))
                } else {
                    err(CellError::Value)
                }
            }
            v => Ev::V(v),
        }
    }

    /// ISFORMULA or FORMULATEXT of one reference: one result per cell of a multi-cell range.
    fn formula_info(&mut self, name: &str, a: &Area) -> Ev {
        let cells = a.range.count();
        if cells > MAX_CELLS {
            return err(CellError::Num);
        }
        if cells > 1 && !self.spend(cells) {
            return err(CellError::Calc);
        }
        let wb = self.host.workbook();
        let sheet = wb.sheet(a.sheet);
        let one = |c: CellRef| {
            let f = sheet.and_then(|s| s.cell(c)).and_then(|cell| cell.formula.as_ref());
            // A formula formatted Hidden on a protected sheet stays hidden from FORMULATEXT too.
            let hidden = sheet.is_some_and(|s| s.is_protected() && wb.styles.get(s.style_id(c)).protection.hidden);
            if name == "ISFORMULA" {
                Value::Bool(f.is_some())
            } else {
                match f {
                    Some(f) if !hidden => Value::text(format!("={}", f.text)),
                    _ => Value::Error(CellError::NA),
                }
            }
        };
        if cells == 1 {
            return Ev::V(one(a.range.start));
        }
        let r = a.range;
        let data = (r.start.row..=r.end.row).flat_map(|row| (r.start.col..=r.end.col).map(move |col| CellRef::new(row, col))).map(one).collect();
        Array::new(r.height() as usize, r.width() as usize, data).map_or(err(CellError::Value), |x| Ev::V(Value::from(x)))
    }

    fn row_column_call(&mut self, name: &str, args: &[Expr]) -> Ev {
        let is_row = name == "ROW";
        if args.is_empty() || matches!(args.first(), Some(Expr::Missing)) {
            return Ev::V(Value::number(if is_row { self.at.row + 1 } else { self.at.col + 1 } as f64));
        }
        // ROW/COLUMN of a lifted INDEX, even one kept as a reference (`ROW(INDEX(A1:A3,{2}))`),
        // is #VALUE! per element; an array of references gives one result per reference (its
        // first row or column), a computed array one #VALUE! per element (as Excel).
        // A LET name or LAMBDA parameter bound to an array of references: one row (column)
        // number per element.
        let arg = if self.is_bound_refs(&args[0]) {
            self.ref_arg(&args[0])
        } else {
            match self.index_ref_arg(&args[0]) {
                Some((ev, Some(shape))) => return lifted_ref_errors(&ev, shape),
                Some((Ev::V(Value::Array(a)), None)) => RefArg::Many(RefArray::not_references(&a)),
                Some((ev, None)) => RefArg::One(ev),
                None => self.ref_param(&args[0]),
            }
        };
        self.lift_refs(vec![arg], |s, mut evs| match evs.pop() {
            Some(ev) => s.row_column_of(is_row, ev),
            None => err(CellError::Value),
        })
    }

    fn row_column_of(&mut self, is_row: bool, ev: Ev) -> Ev {
        let areas = match ev {
            Ev::R(areas) => areas,
            Ev::V(Value::Error(error)) => return err(error),
            _ => return err(CellError::Value),
        };
        // A union has no one row or column.
        let [area] = areas.as_slice() else { return err(CellError::Ref) };
        let range = self.trim_lines(area, is_row);
        if is_row {
            let values: Vec<Value> = (range.start.row..=range.end.row).map(|row| Value::number(row as f64 + 1.0)).collect();
            if values.len() == 1 { Ev::V(values.into_iter().next().unwrap_or_default()) } else { Ev::V(Array::column(values).into()) }
        } else {
            let values: Vec<Value> = (range.start.col..=range.end.col).map(|col| Value::number(col as f64 + 1.0)).collect();
            if values.len() == 1 { Ev::V(values.into_iter().next().unwrap_or_default()) } else { Ev::V(Array::row(values).into()) }
        }
    }

    fn sheet_call(&mut self, name: &str, args: &[Expr]) -> Ev {
        let is_sheet = name == "SHEET";
        if args.is_empty() {
            let count = if is_sheet { self.sheet + 1 } else { self.host.workbook().sheets.len() };
            return Ev::V(Value::number(count as f64));
        }
        match self.eval(&args[0]) {
            Ev::R(areas) if is_sheet => match areas.first() {
                // A sheet of a linked workbook has no number in this one.
                Some(area) if linked_parts(area.sheet).is_some() => err(CellError::NA),
                Some(area) => Ev::V(Value::number(area.sheet as f64 + 1.0)),
                None => err(CellError::Ref),
            },
            Ev::R(areas) => {
                let mut sheets: Vec<usize> = areas.iter().map(|area| area.sheet).collect();
                sheets.dedup();
                Ev::V(Value::number(sheets.len() as f64))
            }
            Ev::V(Value::Text(name)) if is_sheet => {
                self.host.workbook().sheet_index(&name).map_or(err(CellError::NA), |index| Ev::V(Value::number(index as f64 + 1.0)))
            }
            _ => err(CellError::NA),
        }
    }

    pub(super) fn builtin(&mut self, name: &str, args: &[Expr]) -> Ev {
        let Some(spec) = gridcraft_functions::lookup(name) else {
            // A defined name holding a LAMBDA, or a LET-bound lambda.
            return match self.name(name) {
                Ev::L(l) => self.apply_lambda(&l, args),
                Ev::V(Value::Error(x)) => err(x),
                _ => err(CellError::Name),
            };
        };
        if args.len() < spec.min_args || args.len() > spec.max_args {
            return err(CellError::Value);
        }
        if let Some(kind) = Agg::of(spec.name) {
            return self.aggregate(kind, args);
        }
        if let Some(is_range) = criteria_ranges(spec.name) {
            return self.criteria_call(spec, args, is_range);
        }
        if matches!(spec.name, "RANK" | "RANK.EQ" | "RANK.AVG") && args.get(1).is_some_and(|a| !is_array_constant(a)) {
            return self.rank_of_refs(spec, args);
        }
        let mut state = ArgState::default();
        let mut evaluated = Vec::with_capacity(args.len());
        for (i, a) in args.iter().enumerate() {
            // The number-list functions read an array of references one top-left cell per
            // element, as SUM does.
            // AND/OR/XOR of an array of references is #N/A.
            let mut ev = if walks_reference_arrays(spec.name) {
                self.walked_ref_arg(a)
            } else if matches!(spec.name, "AND" | "OR" | "XOR") {
                match self.ref_arg(a) {
                    RefArg::One(ev) => ev,
                    RefArg::Many(_) => return err(CellError::NA),
                }
            } else if spec.name == "SUMPRODUCT" && makes_reference_array(a) {
                match self.ref_arg(a) {
                    RefArg::One(ev) => ev,
                    RefArg::Many(m) => m.as_non_numbers(),
                }
            } else if first_reference_param(spec.name, i)
                && let Some(ev) = self.xlookup_ref_param(a)
            {
                ev
            } else {
                self.eval_param(spec.name, i, a)
            };
            // A 3-D reference is read only where Excel takes one; a reference parameter refuses it
            // (#VALUE!), anywhere else it is a value use (#REF!).
            let three_d = super::is_three_d_ev(&ev);
            if three_d && !accepts_three_d_arg(spec.name, i) {
                if refuses_three_d_arg(spec.name, i) {
                    return err(CellError::Value);
                }
                ev = err(CellError::Ref);
            }
            if let Ev::R(areas) = &ev
                && areas.len() > 1
                && !three_d
                && let Some(e) = union_error(spec.name, i)
            {
                if spec.name == "FILTER"
                    && let Some(include) = args.get(1)
                    && let Value::Error(first) = self.value(include)
                {
                    return err(first);
                }
                return err(e);
            }
            if let Some(refused) = self.refused_reference(spec.name, i, &ev, a) {
                return refused;
            }
            let mut arg = self.builtin_arg(spec, args.len(), i, ev, matches!(a, Expr::Missing), &mut state);
            arg.from_literal = is_array_constant(a);
            evaluated.push(arg);
        }
        let (criteria, lambda) = (state.criteria, state.lambda);
        let result = self.call_builtin_result(spec, &evaluated, criteria, lambda);
        if state.capped_text
            && matches!(name, "TRIM" | "CONCATENATE")
            && let Ev::V(Value::Text(t)) = result
        {
            Ev::CappedText(t)
        } else {
            result
        }
    }

    /// RANK, RANK.EQ and RANK.AVG whose `ref` is an array of references (OFFSET or INDIRECT with
    /// array arguments): the number is ranked within each reference in turn, giving an array in
    /// the references' shape. The number and order are evaluated once.
    fn rank_of_refs(&mut self, spec: &gridcraft_functions::FnSpec, args: &[Expr]) -> Ev {
        let refs =
            args.iter().enumerate().map(|(i, a)| if i == 1 { self.ref_param(a) } else { RefArg::One(self.eval_param(spec.name, i, a)) }).collect();
        let missing: Vec<bool> = args.iter().map(|a| matches!(a, Expr::Missing)).collect();
        self.lift_refs(refs, |s, evs| {
            let mut state = ArgState::default();
            let n = evs.len();
            let evaluated: Vec<Arg> = evs
                .into_iter()
                .enumerate()
                .map(|(i, ev)| s.builtin_arg(spec, n, i, ev, missing.get(i).copied().unwrap_or(false), &mut state))
                .collect();
            s.call_builtin_result(spec, &evaluated, None, None)
        })
    }

    /// A one-argument worksheet function whose argument `args[0]` is already evaluated to `ev`.
    /// Evaluates argument `i` of the worksheet function `name`. A REDUCE given directly to a
    /// scalar parameter learns so, as its final result is then consumed as one value.
    fn eval_param(&mut self, name: &str, i: usize, a: &Expr) -> Ev {
        if matches!(name, "SUMPRODUCT" | "SUMX2MY2" | "SUMXMY2")
            && let Some(x) = unary_plus_operand(a)
        {
            return self.plus_keeping_empty_cell(x);
        }
        let mut inner = a;
        while let Expr::Paren(x) = inner {
            inner = x;
        }
        let reduce = matches!(inner, Expr::Call(n, _) if n == "REDUCE");
        if reduce && gridcraft_functions::lookup(name).is_some_and(|spec| spec.is_scalar_arg(i)) {
            self.scalar_reduce = true;
        }
        let ev = self.eval(a);
        self.scalar_reduce = false;
        ev
    }

    /// `+x` as an argument of SUMPRODUCT, SUMX2MY2 or SUMXMY2: a reference to one empty cell stays
    /// that reference, which those functions reject (`SUMPRODUCT(+D6)` is `#VALUE!` in Excel);
    /// anything else is `+x`'s value.
    fn plus_keeping_empty_cell(&mut self, x: &Expr) -> Ev {
        let ev = self.eval(x);
        let v = self.deref(ev.clone());
        if v == Value::Empty && matches!(&ev, Ev::R(areas) if matches!(areas.as_slice(), [a] if a.range.is_single())) {
            return ev;
        }
        let sys = self.host.workbook().date_system;
        Ev::V(map_unary(&v, &Value::number, true, sys))
    }

    fn builtin_evaluated(&mut self, name: &str, args: &[Expr], ev: Ev) -> Ev {
        let Some(spec) = gridcraft_functions::lookup(name) else { return err(CellError::Name) };
        if args.len() < spec.min_args || args.len() > spec.max_args {
            return err(CellError::Value);
        }
        let mut state = ArgState::default();
        let missing = matches!(args.first(), Some(Expr::Missing));
        let arg = self.builtin_arg(spec, args.len(), 0, ev, missing, &mut state);
        let (criteria, lambda) = (state.criteria, state.lambda);
        Ev::V(self.call_builtin(spec, &[arg], criteria, lambda))
    }

    /// Range parameters of the *IF(S) family take only references, and not references into a
    /// linked workbook: Excel answers `#VALUE!` (or the cell's error) while the source workbook is
    /// closed. A written error (`#REF!` left by a deleted range, here or in a linked workbook:
    /// `[1]Data!#REF!`) is that error. `None`: the argument is taken.
    fn refused_reference(&mut self, name: &str, i: usize, ev: &Ev, a: &Expr) -> Option<Ev> {
        let linked = matches!(ev, Ev::R(areas) if areas.iter().any(|x| linked_parts(x.sheet).is_some()));
        if !(takes_reference(name, i) && (linked || matches!(a, Expr::Error(_) | Expr::LinkedRefError(_) | Expr::SheetRefError(_)))) {
            return None;
        }
        Some(err(match self.deref(ev.clone()) {
            Value::Error(e) => e,
            _ => CellError::Value,
        }))
    }

    /// One evaluated argument of a worksheet function, read into the value the function gets.
    fn builtin_arg(&mut self, spec: &gridcraft_functions::FnSpec, n_args: usize, i: usize, mut ev: Ev, missing: bool, state: &mut ArgState) -> Arg {
        let name = spec.name;
        state.capped_text |= matches!(ev, Ev::CappedText(_));
        let lambda_at = match name {
            "GROUPBY" => Some(2),
            "PIVOTBY" => Some(3),
            _ => None,
        };
        if lambda_at == Some(i)
            && let Ev::L(l) = &ev
        {
            state.lambda = Some(l.clone());
            ev = Ev::V(Value::Empty);
        }
        if spec.category == gridcraft_functions::Category::Database
            && i == 2
            && let Ev::R(areas) = &ev
            && let [area] = areas.as_slice()
        {
            state.criteria = Some(*area);
        }
        if resizes_sum_range(name, n_args) {
            if i == 0 {
                state.criteria_shape = ev_shape(&ev);
            } else if i == 2
                && let (Some((h, w)), Ev::R(areas)) = (state.criteria_shape, &ev)
                && let [area] = areas.as_slice()
            {
                ev = Ev::R(vec![Area { three_d: false, zero_blanks: false, sheet: area.sheet, range: resized_sum_range(area.range, h, w) }]);
            }
        }
        if resizes_lookup_result(name, n_args) {
            if i == 1 {
                state.criteria_shape = ev_shape(&ev);
            } else if i == 2
                && let (Some((h, w)), Ev::R(areas)) = (state.criteria_shape, &ev)
                && let [area] = areas.as_slice()
                && let Some(range) = resized_lookup_result(area.range, h, w)
            {
                ev = Ev::R(vec![Area { three_d: false, zero_blanks: area.zero_blanks, sheet: area.sheet, range }]);
            }
        }
        let from_ref = matches!(ev, Ev::R(_));
        let multi_area = matches!(&ev, Ev::R(areas) if areas.len() > 1);
        let trimmed_blanks = match &ev {
            Ev::R(areas) => match areas.as_slice() {
                [area] => self.trimmed_blanks(area),
                _ => 0,
            },
            _ => 0,
        };
        let mut area_values = Vec::new();
        let value = match ev {
            Ev::R(areas) if areas.len() > 1 => {
                // Multi-area references (unions): flatten into one row for aggregates, and keep
                // each area's own value for functions that lay the areas out one by one.
                let mut vals = Vec::new();
                for ar in &areas {
                    let v = self.area_value(ar);
                    match &v {
                        Value::Array(a) => vals.extend(a.data.iter().cloned()),
                        v => vals.push(v.clone()),
                    }
                    area_values.push(v);
                }
                Value::from(Array::row(vals))
            }
            // A 3-D reference of one sheet (`Sheet2:Sheet2!E1`), where it is taken.
            Ev::R(areas) if super::is_three_d(&areas) => match areas.as_slice() {
                [a] => self.area_value(a),
                _ => Value::Error(CellError::Ref),
            },
            ev => self.deref(ev),
        };
        // Only an argument left out (`f(a,,b)`) is omitted; one that computes a blank is given.
        let blank_value = !from_ref && value == Value::Empty && lambda_at != Some(i) && !missing;
        Arg { value, from_ref, blank_value, trimmed_blanks, multi_area, areas: area_values, from_literal: false }
    }

    /// Calls a worksheet function with its evaluated arguments.
    fn call_builtin(&mut self, spec: &gridcraft_functions::FnSpec, evaluated: &[Arg], criteria: Option<Area>, lambda: Option<Arc<Lambda>>) -> Value {
        let result = self.call_builtin_result(spec, evaluated, criteria, lambda);
        self.deref(result)
    }

    fn call_builtin_result(
        &mut self,
        spec: &gridcraft_functions::FnSpec,
        evaluated: &[Arg],
        criteria: Option<Area>,
        lambda: Option<Arc<Lambda>>,
    ) -> Ev {
        // The function may go through every value it is given (a SUM inside each call of a
        // LAMBDA over a large array): the values count against the cell's work.
        let values = evaluated.iter().fold(0u64, |n, a| n.saturating_add(if let Value::Array(x) = &a.value { x.data.len() as u64 } else { 1 }));
        if !self.spend(values) {
            return err(CellError::Calc);
        }
        let database = criteria.is_some();
        let mut ctx = FnCtx { ev: self, criteria, lambda, capped_text: false };
        let v = gridcraft_functions::call(spec, evaluated, &mut ctx);
        let capped_text = ctx.capped_text;
        // A computed criterion that ran out of work counted as not met: the result leaves
        // records out.
        if database && self.exhausted {
            return err(CellError::Calc);
        }
        if capped_text && let Value::Text(t) = v { Ev::CappedText(t) } else { Ev::V(v) }
    }

    /// SUMIF, COUNTIF, AVERAGEIF and the *IFS functions. A range given as `INDIRECT` or `OFFSET`
    /// with array arguments is an array of references: the function is called once per reference and the
    /// results form an array of that shape (several such ranges broadcast together; a position one
    /// of them lacks is `#N/A`, a text that isn't a reference is `#REF!` in its position).
    fn criteria_call(&mut self, spec: &gridcraft_functions::FnSpec, args: &[Expr], is_range: fn(usize) -> bool) -> Ev {
        let mut evs = Vec::with_capacity(args.len());
        let (mut rows, mut cols, mut lifted) = (1, 1, false);
        for (i, a) in args.iter().enumerate() {
            let arg = if is_range(i) { self.criteria_range_arg(a) } else { RefArg::One(self.eval(a)) };
            if let RefArg::Many(r) = &arg {
                (rows, cols) = if lifted { (broadcast_dim(rows, r.rows), broadcast_dim(cols, r.cols)) } else { (r.rows, r.cols) };
                lifted = true;
            }
            evs.push(arg);
        }
        if !lifted {
            let mut one = Vec::with_capacity(evs.len());
            for (i, arg) in evs.into_iter().enumerate() {
                let RefArg::One(ev) = arg else { return err(CellError::Value) };
                if let Some(a) = args.get(i)
                    && let Some(refused) = self.refused_reference(spec.name, i, &ev, a)
                {
                    return refused;
                }
                one.push(ev);
            }
            let evaluated = self.criteria_args(spec, args, one);
            return Ev::V(self.call_builtin(spec, &evaluated, None, None));
        }
        let Some(n) = broadcast_len(rows, cols) else { return err(CellError::Num) };
        let mut out = Vec::with_capacity(n);
        for r in 0..rows {
            for c in 0..cols {
                let mut state = ArgState::default();
                let mut evaluated = Vec::with_capacity(evs.len());
                let mut failed = None;
                for (i, arg) in evs.iter().enumerate() {
                    let ev = match arg {
                        RefArg::One(ev) => ev.clone(),
                        RefArg::Many(m) => {
                            let ev = m.get_broadcast(r, c);
                            if let Ev::V(Value::Error(e)) = ev {
                                failed = Some(e);
                                break;
                            }
                            ev
                        }
                    };
                    let missing = args.get(i).is_some_and(|a| matches!(a, Expr::Missing));
                    let mut arg = self.builtin_arg(spec, args.len(), i, ev, missing, &mut state);
                    arg.from_literal = args.get(i).is_some_and(is_array_constant);
                    evaluated.push(arg);
                }
                out.push(match failed {
                    Some(e) => Value::Error(e),
                    None => self.call_builtin(spec, &evaluated, None, None),
                });
            }
        }
        Array::new(rows, cols, out).map_or(err(CellError::Value), |a| Ev::V(Value::from(a)))
    }

    /// The arguments of SUMIF, SUMIFS, COUNTIFS, AVERAGEIF(S), MAXIFS and MINIFS, with their
    /// ranges read the way Excel reads them: the first criteria range in full, each later criteria
    /// range only where the pairs before it matched, and the sum (average, max, min) range only
    /// where every pair matched. Reading the other cells could calculate a formula that refers
    /// back to this one: a circular reference Excel doesn't report. The cells not read are blank
    /// for the function library, which never looks at them (it selects the same cells or fewer),
    /// so results, errors and array lifting are unchanged. The dependency graph still covers the
    /// whole ranges, so edits recalculate the formula. COUNTIF, SUMIF without a sum range, and
    /// ranges that aren't single-area references are read in full.
    fn criteria_args(&mut self, spec: &gridcraft_functions::FnSpec, args: &[Expr], mut evs: Vec<Ev>) -> Vec<Arg> {
        let n = evs.len();
        // The criteria ranges (each followed by its criteria) and the range the function adds up.
        let (pairs, target): (Vec<usize>, Option<usize>) = match spec.name {
            "SUMIF" | "AVERAGEIF" if n == 3 => (vec![0], Some(2)),
            "COUNTIFS" if n >= 4 && n.is_multiple_of(2) => ((0..n).step_by(2).collect(), None),
            "SUMIFS" | "AVERAGEIFS" | "MAXIFS" | "MINIFS" if n >= 3 && !n.is_multiple_of(2) => ((1..n).step_by(2).collect(), Some(0)),
            _ => (Vec::new(), None),
        };
        let resize = resizes_sum_range(spec.name, n);
        if resize
            && let Some((h, w)) = evs.first().and_then(ev_shape)
            && let Some(Ev::R(areas)) = evs.get_mut(2)
            && let [area] = areas.as_mut_slice()
        {
            area.range = resized_sum_range(area.range, h, w);
        }
        // The ranges in reading order with the block each one reads.
        let mut ranges: Vec<(usize, Area, RangeRef)> = Vec::new();
        for &i in pairs.iter().chain(target.iter()) {
            let one = match evs.get(i) {
                Some(Ev::R(areas)) => match areas.as_slice() {
                    [area] if linked_parts(area.sheet).is_none() => {
                        let extent = self.read_range(area);
                        (u64::from(extent.height()) * u64::from(extent.width()) <= MAX_CELLS).then_some((i, *area, extent))
                    }
                    _ => None,
                },
                _ => None,
            };
            match one {
                Some(r) => ranges.push(r),
                None => {
                    ranges.clear();
                    break;
                }
            }
        }
        let mut state = ArgState::default();
        let mut evaluated: Vec<Arg> = Vec::with_capacity(n);
        for (i, ev) in evs.into_iter().enumerate() {
            let arg = if let Some(&(_, area, _)) = ranges.iter().find(|(r, _, _)| *r == i) {
                // Blank counts (COUNTIFS with `""`) add the cells reading the range leaves out.
                let trimmed_blanks = self.trimmed_blanks(&area);
                Arg {
                    value: Value::Empty,
                    from_ref: true,
                    blank_value: false,
                    trimmed_blanks,
                    multi_area: false,
                    areas: Vec::new(),
                    from_literal: false,
                }
            } else {
                let missing = args.get(i).is_some_and(|a| matches!(a, Expr::Missing));
                self.builtin_arg(spec, n, i, ev, missing, &mut state)
            };
            evaluated.push(arg);
        }
        let Some(&(_, _, first)) = ranges.first() else { return evaluated };
        let (h, w) = (first.height() as usize, first.width() as usize);
        // Ranges of different sizes make the function `#VALUE!` without reading any cell.
        // SUMIF's sum range has the criteria range's size, cut off at the sheet's edge.
        let sized = ranges.iter().all(|(i, _, r)| (resize && Some(*i) == target) || (r.height() as usize, r.width() as usize) == (h, w));
        let single_pair = pairs.len() == 1;
        // Criteria arrays of different lengths are lifted together and the shorter one reads
        // `#N/A` where it ends, which selects the `#N/A` cells there.
        let criteria_values: Vec<&Value> = pairs.iter().filter_map(|&i| evaluated.get(i + 1)).map(|a| &a.value).collect();
        let pads_na = gridcraft_functions::lifting_pads_na(&criteria_values);
        let mut selected = vec![sized; h.saturating_mul(w)];
        for (k, &(i, area, extent)) in ranges.iter().enumerate() {
            let (rh, rw) = (extent.height() as usize, extent.width() as usize);
            let cells = rh.saturating_mul(rw);
            // Charged in full, as reading the whole range is.
            if cells > 1 && !self.spend(cells as u64) {
                break;
            }
            let data = if sized && (k == 0 || selected.iter().all(|s| *s)) {
                self.block_values(area.sheet, extent)
            } else {
                let mut data = vec![Value::Empty; cells];
                if sized {
                    for r in 0..rh.min(h) {
                        for c in 0..rw.min(w) {
                            if selected.get(r * w + c).copied().unwrap_or(false)
                                && let Some(slot) = data.get_mut(r * rw + c)
                            {
                                let cell = CellRef::new(extent.start.row.saturating_add(r as u32), extent.start.col.saturating_add(c as u32));
                                *slot = self.cell(area.sheet, cell);
                            }
                        }
                    }
                }
                data
            };
            // A criteria range given as a multi-cell reference is not a list of criteria the
            // filter can follow: every cell stays selected.
            if sized
                && Some(i) != target
                && let Some(criteria) = evaluated.get(i + 1)
                && !(criteria.from_ref && matches!(criteria.value, Value::Array(_)))
            {
                let filter = gridcraft_functions::CriteriaFilter::new(&criteria.value, single_pair, pads_na);
                for (s, v) in selected.iter_mut().zip(data.iter()) {
                    if *s && !filter.selects(v) {
                        *s = false;
                    }
                }
            }
            let value = if cells == 1 {
                data.into_iter().next().unwrap_or_default()
            } else {
                Array::new(rh, rw, data).map(Value::from).unwrap_or(Value::Error(CellError::Value))
            };
            if let Some(slot) = evaluated.get_mut(i) {
                slot.value = value;
            }
        }
        evaluated
    }

    /// Performs aggregation operations without copying its ranges: blocks are folded over the stored
    /// cells, so no array is built and there is no `MAX_CELLS` limit. Arguments are evaluated and read one
    /// after another, as the array path does, so volatile formulas (like `RAND`) see the same order.
    /// Only `SUM`, `COUNT` and `AVG` are supported currently.
    fn aggregate(&mut self, kind: Agg, args: &[Expr]) -> Ev {
        let mut acc = Acc::default();
        // An error of a computed argument (`-A1`, `1/0`) wins over one found inside a reference,
        // as in `gridcraft_functions::computed_error`; otherwise the first error in order.
        let (mut ref_error, mut computed_error) = (None, None);
        for a in args {
            // SUM and AVERAGE read an array of references one top-left cell per element; COUNT
            // reads it as values (`#VALUE!` per element).
            let ev = if kind == Agg::Count { self.first_ref_or_eval(a) } else { self.walked_ref_arg(a) };
            // A range operator on a 3-D reference (`Sheet2:Sheet4!E1:E2:E3`) is #REF!, which even
            // COUNT doesn't skip (as Excel).
            if matches!(ev, Ev::V(Value::Error(CellError::Ref))) && range_of_three_d(a) {
                return ev;
            }
            let (steps, slot) = match ev {
                Ev::R(areas) => (areas.iter().map(|area| self.aggregate_area(kind, area, &mut acc)).collect::<Vec<_>>(), &mut ref_error),
                ev => {
                    let value = self.deref(ev);
                    // An empty value from a formula argument (`COUNT(IF(TRUE,))`) counts as a
                    // number; a blank cell or an omitted argument does not.
                    let blank = kind == Agg::Count && value == Value::Empty && !matches!(a, Expr::Missing);
                    (vec![self.aggregate_value(kind, value, false, blank, &mut acc)], &mut computed_error)
                }
            };
            if slot.is_none() {
                *slot = steps.into_iter().find_map(Result::err);
            }
        }
        computed_error.or(ref_error).unwrap_or_else(|| Ev::V(acc.finish(kind)))
    }

    /// Adds one area to `acc`; `Err` is the result the function ends with.
    fn aggregate_area(&mut self, kind: Agg, a: &Area, acc: &mut Acc) -> Result<(), Ev> {
        if !a.range.is_single() && linked_parts(a.sheet).is_none() {
            // Adding the block's remembered sum to anything but +0.0 would add in another order.
            // COUNT never reads the sum, so it may reuse every block.
            if (kind == Agg::Count || acc.sum.sum.to_bits() == 0)
                && let Some((sum, count)) = self.host.range_sum(a.sheet, a.range)
            {
                acc.sum = sum;
                acc.count = acc.count.saturating_add(count);
                return Ok(());
            }
            // Folded without building an array, but still walked: the part inside the used
            // range counts against the cell's work.
            let r = self.read_range(a);
            if !self.spend(u64::from(r.height()) * u64::from(r.width())) {
                return Err(err(CellError::Calc));
            }
            let mut error = None;
            let walked = self.host.visit_range(a.sheet, a.range, &mut |v| match acc.add_cell(kind, v) {
                Ok(()) => true,
                Err(e) => {
                    error = Some(e);
                    false
                }
            });
            if walked {
                return error.map_or(Ok(()), |e| Err(err(e)));
            }
        }
        let value = self.area_value(a);
        self.aggregate_value(kind, value, true, false, acc)
    }

    /// Adds one argument's value by calling `SUM` and `COUNT` on it, so coercion and error rules
    /// stay in one place (`AVERAGE` of an argument is its `SUM` over its `COUNT`).
    fn aggregate_value(&mut self, kind: Agg, value: Value, from_ref: bool, blank_value: bool, acc: &mut Acc) -> Result<(), Ev> {
        if !from_ref && !self.spend_on(&value) {
            return Err(err(CellError::Calc));
        }
        let (Some(sum), Some(count)) = (gridcraft_functions::lookup("SUM"), gridcraft_functions::lookup("COUNT")) else {
            return Err(err(CellError::Name));
        };
        let args = [Arg { value, from_ref, blank_value, trimmed_blanks: 0, multi_area: false, areas: Vec::new(), from_literal: false }];
        if kind != Agg::Count {
            match gridcraft_functions::call(sum, &args, &mut FnCtx { ev: self, criteria: None, lambda: None, capped_text: false }) {
                Value::Number(n) => acc.sum.add(n),
                other => return Err(Ev::V(other)),
            }
        }
        if kind != Agg::Sum {
            match gridcraft_functions::call(count, &args, &mut FnCtx { ev: self, criteria: None, lambda: None, capped_text: false }) {
                Value::Number(n) => acc.count = acc.count.saturating_add(n as u64),
                other => return Err(Ev::V(other)),
            }
        }
        Ok(())
    }

    /// A worksheet function given by name where a function is expected (`BYROW(A1:C3,SUM)`,
    /// `GROUPBY(A2:A9,B2:B9,SUM)`): its name, unless a LET/LAMBDA variable or a defined name has
    /// that name.
    /// GROUPBY/PIVOTBY's function argument given by name: one function (as its name), or
    /// `HSTACK`/`VSTACK` of functions given by name (as an array of their names, in order).
    fn functions_by_name(&self, e: &Expr) -> Option<Expr> {
        if let Some(f) = self.function_by_name(e) {
            return Some(Expr::Text(f.into()));
        }
        let Expr::Call(n, items) = e else { return None };
        let n = n.to_ascii_uppercase();
        let n = n.strip_prefix("_XLFN.").unwrap_or(&n);
        if !matches!(n, "HSTACK" | "VSTACK") || items.is_empty() {
            return None;
        }
        let mut names = Vec::with_capacity(items.len());
        for item in items {
            names.push(Expr::Text(self.function_by_name(item)?.into()));
        }
        Some(Expr::Array(if n == "HSTACK" { vec![names] } else { names.into_iter().map(|x| vec![x]).collect() }))
    }

    pub(super) fn function_by_name(&self, e: &Expr) -> Option<String> {
        let Expr::Name(n) = e else { return None };
        if self.env.iter().any(|(k, _)| gridcraft_formula::same_name(k, n)) || self.host.workbook().name(n, self.sheet).is_some() {
            return None;
        }
        let u = n.to_ascii_uppercase();
        gridcraft_functions::lookup(&u).map(|_| u)
    }
}

/// What `builtin_arg` carries from one argument to the next.
#[derive(Default)]
struct ArgState {
    capped_text: bool,
    /// SUMIF/AVERAGEIF: the size of the criteria range (argument 1), which the sum range takes;
    /// LOOKUP: the size of the lookup vector, which a short result reference is read up to.
    criteria_shape: Option<(u32, u32)>,
    /// Database functions: the criteria range (argument 2), whose formulas are computed criteria.
    criteria: Option<Area>,
    /// GROUPBY/PIVOTBY: the LAMBDA given as their function.
    lambda: Option<Arc<Lambda>>,
}

/// The error a reference of several areas (a union such as `(A1:A2,A5)`) gives as argument `i`
/// of `name`, a parameter that takes one range or array: a lookup's array or vector is `#N/A`,
/// FILTER's and CHOOSEROWS's array and the known/new values of LINEST, LOGEST, TREND and GROWTH
/// `#REF!`, the others `#VALUE!` (as Excel). FILTER's include, when it is an error, wins over its
/// array's `#REF!`. `None`: the parameter takes a
/// reference list, or a union reaches it as values (a value parameter reads it as `#VALUE!`).
/// Whether `e` is a range operator with a 3-D reference written as one of its operands.
fn range_of_three_d(e: &Expr) -> bool {
    let mut inner = e;
    while let Expr::Paren(x) = inner {
        inner = x;
    }
    let three_d = |x: &Expr| matches!(x, Expr::Ref(r) if matches!(r.sheet, gridcraft_formula::SheetSel::Span(..)));
    matches!(inner, Expr::Binary(BinOp::Range, a, b) if three_d(a) || three_d(b))
}

/// The functions that take a 3-D reference somewhere (see [`accepts_three_d_arg`]), and those
/// that only pass one on (LET, IF, CHOOSE, ...).
pub(super) fn accepts_three_d(name: &str) -> bool {
    matches!(name, "LET" | "IF" | "IFS" | "CHOOSE" | "SWITCH") || (0..3).any(|i| accepts_three_d_arg(name, i))
}

/// Whether argument `i` of worksheet function `name` reads a 3-D reference (`Sheet2:Sheet3!E1`):
/// every cell of every sheet in the span, sheet by sheet. The list is Microsoft's ("Create a 3-D
/// reference to the same cell range on multiple worksheets") with the functions measured to read
/// one as well.
pub(super) fn accepts_three_d_arg(name: &str, i: usize) -> bool {
    match name {
        "SUM" | "AVERAGE" | "AVERAGEA" | "COUNT" | "COUNTA" | "MAX" | "MAXA" | "MIN" | "MINA" | "PRODUCT" | "STDEV" | "STDEVA" | "STDEVP"
        | "STDEVPA" | "STDEV.S" | "STDEV.P" | "VAR" | "VARA" | "VARP" | "VARPA" | "VAR.S" | "VAR.P" | "SUMSQ" | "MEDIAN" | "GEOMEAN" | "HARMEAN"
        | "AVEDEV" | "DEVSQ" | "KURT" | "SKEW" | "AND" | "OR" | "XOR" | "CONCAT" | "VSTACK" | "HSTACK" => true,
        "TOCOL" | "TOROW" | "LARGE" | "SMALL" | "PERCENTILE" | "PERCENTILE.INC" | "PERCENTILE.EXC" | "QUARTILE" | "QUARTILE.INC" | "QUARTILE.EXC"
        | "TRIMMEAN" | "PERCENTRANK" | "PERCENTRANK.INC" | "PERCENTRANK.EXC" => i == 0,
        "RANK" | "RANK.EQ" | "RANK.AVG" => i == 1,
        "NPV" => i >= 1,
        "TEXTJOIN" => i >= 2,
        _ => false,
    }
}

/// Parameters that take a reference (or a lookup range) and refuse a 3-D reference with #VALUE!
/// rather than reading it as a value (#REF!), as Excel.
fn refuses_three_d_arg(name: &str, i: usize) -> bool {
    match name {
        "N" | "GCD" | "LCM" | "FILTER" => true,
        "MATCH" | "XMATCH" | "VLOOKUP" | "HLOOKUP" => i == 1,
        "LOOKUP" => i >= 1,
        "TAKE" | "DROP" | "EXPAND" => i == 0,
        _ => takes_reference(name, i),
    }
}

fn union_error(name: &str, i: usize) -> Option<CellError> {
    match name {
        "MATCH" | "XMATCH" | "VLOOKUP" | "HLOOKUP" if i == 1 => Some(CellError::NA),
        "XLOOKUP" if i == 1 || i == 2 => Some(CellError::NA),
        "LOOKUP" if i >= 1 => Some(CellError::NA),
        "ARRAYTOTEXT" | "TAKE" | "DROP" | "EXPAND" if i == 0 => Some(CellError::Value),
        "FILTER" | "CHOOSEROWS" if i == 0 => Some(CellError::Ref),
        "LINEST" | "LOGEST" if i <= 1 => Some(CellError::Ref),
        "TREND" | "GROWTH" if i <= 2 => Some(CellError::Ref),
        "SORTBY" if i == 0 || i % 2 == 1 => Some(CellError::Value),
        "CORREL" | "PEARSON" | "RSQ" | "SLOPE" | "INTERCEPT" | "STEYX" | "COVARIANCE.P" | "COVARIANCE.S" | "COVAR" | "T.TEST" | "TTEST"
        | "CHISQ.TEST" | "CHITEST" | "F.TEST" | "FTEST"
            if i <= 1 =>
        {
            Some(CellError::Value)
        }
        "FORECAST" | "FORECAST.LINEAR" | "FORECAST.ETS" if i == 1 || i == 2 => Some(CellError::Value),
        "XNPV" if i == 1 => Some(CellError::Value),
        "SERIESSUM" if i == 3 => Some(CellError::Value),
        "SORT" | "UNIQUE" | "TRANSPOSE" | "CONCAT" | "MODE" | "MODE.SNGL" | "MODE.MULT" => Some(CellError::Value),
        "TEXTJOIN" if i >= 2 => Some(CellError::Value),
        "GCD" | "LCM" => Some(CellError::Value),
        "FVSCHEDULE" if i == 1 => Some(CellError::Value),
        "MULTINOMIAL" => Some(CellError::Value),
        _ => None,
    }
}

/// The criteria functions, with which of their arguments are ranges (references).
/// `e` is OFFSET or INDIRECT (in parentheses or not), which give an array of references for
/// array arguments.
/// Number-list functions that take an array of references (OFFSET/INDIRECT with array arguments)
/// as one value per element, its top-left cell. SUM and AVERAGE go through `Agg` instead.
fn walks_reference_arrays(name: &str) -> bool {
    matches!(
        name,
        "MIN"
            | "MAX"
            | "PRODUCT"
            | "SUMSQ"
            | "STDEV"
            | "STDEV.S"
            | "STDEV.P"
            | "STDEVP"
            | "VAR"
            | "VAR.S"
            | "VAR.P"
            | "VARP"
            | "MAXA"
            | "MINA"
            | "AVERAGEA"
            | "GEOMEAN"
            | "DEVSQ"
            | "AVEDEV"
    )
}

/// Parameters (besides the number lists of `walks_reference_arrays`, SUM, AVERAGE, COUNT and the
/// *IF(S) ranges) that take a reference, so XLOOKUP with an array of lookup values gives them the
/// reference of its first match, as Excel (see `xlookup_first_ref`).
fn first_reference_param(name: &str, i: usize) -> bool {
    match name {
        "COUNTA" | "MEDIAN" | "SUMPRODUCT" | "CONCAT" => true,
        "TEXTJOIN" => i >= 2,
        "VLOOKUP" | "HLOOKUP" | "MATCH" => i == 1,
        _ => false,
    }
}

pub(super) fn makes_reference_array(e: &Expr) -> bool {
    let mut inner = e;
    while let Expr::Paren(x) = inner {
        inner = x;
    }
    matches!(inner, Expr::Call(n, _) if n.eq_ignore_ascii_case("OFFSET") || n.eq_ignore_ascii_case("INDIRECT"))
}

fn criteria_ranges(name: &str) -> Option<fn(usize) -> bool> {
    Some(match name {
        "SUMIF" | "AVERAGEIF" => |i| i == 0 || i == 2,
        "COUNTIF" => |i| i == 0,
        "SUMIFS" | "AVERAGEIFS" | "MAXIFS" | "MINIFS" => |i| i == 0 || i % 2 == 1,
        "COUNTIFS" => |i| i % 2 == 0,
        _ => return None,
    })
}

/// `array` with its marked blank elements (see [`Array::blanks`]) as 0, unmarked.
fn blank_elements_as_zero(array: &Array) -> Value {
    let marks = array.blanks.as_deref().unwrap_or(&[]);
    let data = array
        .data
        .iter()
        .enumerate()
        .map(|(i, v)| if marks.get(i).copied().unwrap_or(false) { v.clone().empty_to_zero() } else { v.clone() })
        .collect();
    Array::new(array.rows, array.cols, data).map(Value::from).unwrap_or(Value::Error(CellError::Value))
}

/// IFERROR/IFNA over an array value: each caught error becomes the matching element of the
/// fallback, which broadcasts against the value as in any element-wise operation.
fn if_error_elements(array: &Arc<Array>, alternate: &Value, catches: impl Fn(CellError) -> bool) -> Value {
    if !matches!(alternate, Value::Array(_)) {
        let data = array.data.iter().map(|item| if item.as_error().is_some_and(&catches) { alternate.scalar() } else { item.clone() }).collect();
        return Array::new(array.rows, array.cols, data).map(Value::from).unwrap_or(Value::Error(CellError::Value));
    }
    zip2(
        &Value::Array(Arc::clone(array)),
        alternate,
        |item, fallback| {
            if item.as_error().is_some_and(&catches) { fallback.clone() } else { item.clone() }
        },
    )
}

/// The operand under a unary `+` (through parentheses and repeated `+`), or `None` when `a` is not
/// a unary `+`. Applying `+` again changes nothing, so `++x` is `+x`.
fn unary_plus_operand(a: &Expr) -> Option<&Expr> {
    let mut inner = a;
    let mut plus = false;
    loop {
        match inner {
            Expr::Paren(x) => inner = x,
            Expr::Unary(gridcraft_formula::UnOp::Plus, x) => {
                plus = true;
                inner = x;
            }
            _ => return plus.then_some(inner),
        }
    }
}

/// Whether SWITCH's expression equals a case value: same kind and equal, text without case.
fn switch_matches(value: &Value, candidate: &Value) -> bool {
    compare(value, candidate) == std::cmp::Ordering::Equal && same_kind(value, candidate)
}

/// Whether `a` is an array constant written in the formula (`{"a";"b"}`, possibly in
/// parentheses), rather than an array computed by a function or operator.
pub(super) fn is_array_constant(a: &Expr) -> bool {
    let mut inner = a;
    while let Expr::Paren(x) = inner {
        inner = x;
    }
    matches!(inner, Expr::Array(_))
}

/// T of one value: text stays, an error stays, anything else is empty text.
fn t_value(v: Value) -> Value {
    match v {
        Value::Text(t) => Value::Text(t),
        Value::Error(e) => Value::Error(e),
        _ => Value::text(""),
    }
}
