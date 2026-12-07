use super::array::{broadcast_dim, broadcast_len};
use super::call::is_array_constant;
use super::format::r1c1_to_a1;
use super::{Area, Arg, Array, CellError, Ev, Evaluator, Expr, FnCtx, MAX_CELLS, Value, err, linked_parts};
use gridcraft_formula::{RefKind, UnOp};

/// OFFSET or INDIRECT with array arguments: one reference (or an error) per element, in the
/// arguments' broadcast shape. Only parameters that take references one by one take it apart (one
/// call per element, see `lift_refs`); anywhere else it is `#VALUE!`. Not a union (`Ev::R` with several areas), which AREAS and INDEX's area number count.
#[derive(Clone, Debug)]
pub struct RefArray {
    pub(super) rows: usize,
    pub(super) cols: usize,
    pub(super) refs: Vec<Ev>,
}

impl RefArray {
    /// The array read where values are needed (`+0`, `--`, a cell): `#VALUE!` per element, or
    /// the element's own error.
    pub(super) fn as_values(&self) -> Ev {
        // One reference, lifted over a 1x1 array (`OFFSET(A1,{2},0)`), is one value a cell can't
        // hold: `#VALUE!`. An error element stays a 1x1 array (`OFFSET(A1,SEQUENCE(1)/0,0)` is
        // `{#DIV/0!}`), as Excel.
        if let ([one], 1, 1) = (self.refs.as_slice(), self.rows, self.cols)
            && !matches!(one, Ev::V(Value::Error(_)))
        {
            return err(CellError::Value);
        }
        let data = self
            .refs
            .iter()
            .map(|ev| match ev {
                Ev::V(Value::Error(e)) => Value::Error(*e),
                _ => Value::Error(CellError::Value),
            })
            .collect();
        Array::new(self.rows, self.cols, data).map_or(err(CellError::Value), |a| Ev::V(Value::from(a)))
    }

    /// The array as SUMPRODUCT reads it: an element that is a reference is no number there (0 in
    /// the products, as Excel: `SUMPRODUCT(OFFSET(A1,{0;1},0,2))` is 0); an error stays.
    pub(super) fn as_non_numbers(&self) -> Ev {
        let data = self
            .refs
            .iter()
            .map(|ev| match ev {
                Ev::V(Value::Error(e)) => Value::Error(*e),
                _ => Value::Empty,
            })
            .collect();
        Array::new(self.rows, self.cols, data).map_or(err(CellError::Value), |a| Ev::V(Value::from(a)))
    }

    /// An array of values given where only references are taken (an *IF(S) range): `#VALUE!`
    /// per element, or the element's own error, as an array of non-references.
    pub(super) fn refused_values(array: &Array) -> RefArray {
        let refs = array
            .data
            .iter()
            .map(|v| match v {
                Value::Error(e) => err(*e),
                _ => err(CellError::Value),
            })
            .collect();
        RefArray { rows: array.rows, cols: array.cols, refs }
    }

    /// The elements read in order as one multi-area reference of their top-left cells, as the
    /// number-list functions (SUM, MIN, AVERAGE, STDEV, ...) read it: each element gives one value,
    /// as a single reference converted to a value does. The first element that is an error
    /// (`#REF!` off the sheet) is the result instead.
    pub(super) fn walked(self) -> Ev {
        let mut areas = Vec::with_capacity(self.refs.len());
        for ev in self.refs {
            match ev {
                Ev::R(a) => match a.first() {
                    Some(first) => areas.push(Area { range: RangeRef::cell(first.range.start), ..*first }),
                    None => return err(CellError::Ref),
                },
                Ev::V(Value::Error(e)) => return err(e),
                _ => return err(CellError::Value),
            }
        }
        Ev::R(areas)
    }

    /// A computed array of values given where a reference is needed: no element is a reference,
    /// so each one is `#VALUE!` (or its own error) once the function is lifted over it.
    pub(super) fn not_references(values: &Array) -> Self {
        let refs = values
            .data
            .iter()
            .map(|v| match v {
                Value::Error(e) => err(*e),
                _ => err(CellError::Value),
            })
            .collect();
        RefArray { rows: values.rows, cols: values.cols, refs }
    }

    /// The selected element (1-based row and column), `#REF!` outside the array.
    pub(super) fn pick(&self, r: usize, c: usize) -> Ev {
        if r == 0 || c == 0 || r > self.rows || c > self.cols {
            return err(CellError::Ref);
        }
        (r - 1)
            .checked_mul(self.cols)
            .and_then(|i| i.checked_add(c - 1))
            .and_then(|i| self.refs.get(i))
            .cloned()
            .unwrap_or_else(|| err(CellError::Ref))
    }

    /// The reference at a broadcast position (`#N/A` outside, as for arrays).
    pub(super) fn get_broadcast(&self, r: usize, c: usize) -> Ev {
        let r = if self.rows == 1 { 0 } else { r };
        let c = if self.cols == 1 { 0 } else { c };
        if r >= self.rows || c >= self.cols {
            return err(CellError::NA);
        }
        r.checked_mul(self.cols).and_then(|i| i.checked_add(c)).and_then(|i| self.refs.get(i)).cloned().unwrap_or_else(|| err(CellError::NA))
    }
}

pub(super) enum RefArg {
    One(Ev),
    Many(RefArray),
}
use gridcraft_core::{CellRef, MAX_COLS, MAX_ROWS, RangeRef};
use std::sync::Arc;

impl<'h> Evaluator<'h> {
    /// The range whose rows (`rows`) or columns ROW()/COLUMN() list: whole columns trimmed to the
    /// used rows for ROW, whole rows to the used columns for COLUMN. `ROW(1:3)` keeps its three
    /// rows on any sheet.
    pub(super) fn trim_lines(&mut self, a: &Area, rows: bool) -> RangeRef {
        let long = if rows { a.range.is_full_cols() } else { a.range.is_full_rows() };
        if long { self.trim(a) } else { a.range }
    }

    /// OFFSET outside a parameter that takes references one by one: an array of references
    /// (array arguments) is read as values there, `#VALUE!` per element (an element's own error
    /// where it is one), never its first reference.
    pub(super) fn offset(&mut self, args: &[Expr]) -> Ev {
        match self.offset_refs(args) {
            RefArg::One(ev) => ev,
            RefArg::Many(m) => m.as_values(),
        }
    }

    /// OFFSET: one reference, or one per element when rows, cols, height or width is an array
    /// (broadcast against each other; `#N/A` where a dimension is missing, `#REF!` for an element
    /// off the sheet).
    fn offset_refs(&mut self, args: &[Expr]) -> RefArg {
        self.host.note_volatile();
        if args.len() < 3 || args.len() > 5 {
            return RefArg::One(err(CellError::Value));
        }
        let base = match self.ref_param(&args[0]) {
            // OFFSET needs the source workbook open: a closed linked one hands it values, not a
            // reference, which is `#VALUE!` as for the *IF(S) range parameters.
            RefArg::One(Ev::R(a)) if a.len() == 1 && linked_parts(a[0].sheet).is_none() => a[0],
            RefArg::One(Ev::V(Value::Error(e))) => return RefArg::One(err(e)),
            // A computed array of values: one `#VALUE!` per element. An array of references as
            // the base is one `#VALUE!`.
            RefArg::Many(m) if !super::call::makes_reference_array(&args[0]) => {
                return RefArg::Many(m);
            }
            _ => return RefArg::One(err(CellError::Value)),
        };
        let defaults = [0.0, 0.0, base.range.height() as f64, base.range.width() as f64];
        let mut vals: [Value; 4] = Default::default();
        for (i, (slot, default)) in vals.iter_mut().zip(defaults).enumerate() {
            *slot = match args.get(i + 1) {
                None | Some(Expr::Missing) => Value::Number(default),
                Some(e) => self.value(e),
            };
        }
        // Any array lifts, a 1x1 one too (`OFFSET(A1,{2},0)` is an array of one reference).
        let lifted = vals.iter().any(|v| matches!(v, Value::Array(_)));
        if !lifted {
            let mut n = [0i64; 4];
            for (slot, v) in n.iter_mut().zip(&vals) {
                match v.scalar().to_number() {
                    Ok(x) => *slot = x.trunc() as i64,
                    // A computed 1x1 array argument keeps its shape, as Excel (`OFFSET(A1,SEQUENCE(1)/0,0)`).
                    Err(e) if matches!(v, Value::Array(_)) => return RefArg::One(Ev::V(Array::filled(1, 1, Value::Error(e)).into())),
                    Err(e) => return RefArg::One(err(e)),
                }
            }
            return RefArg::One(offset_area(base, n));
        }
        let dims = |v: &Value| if let Value::Array(a) = v { (a.rows, a.cols) } else { (1, 1) };
        let (mut rows, mut cols) = (1, 1);
        for v in &vals {
            let (r, c) = dims(v);
            (rows, cols) = (broadcast_dim(rows, r), broadcast_dim(cols, c));
        }
        let Some(len) = broadcast_len(rows, cols) else { return RefArg::One(err(CellError::Num)) };
        let mut refs = Vec::with_capacity(len);
        for r in 0..rows {
            for c in 0..cols {
                let mut n = [0i64; 4];
                let mut failed = None;
                for (slot, v) in n.iter_mut().zip(&vals) {
                    let x = match v {
                        Value::Array(a) => a.get_broadcast(r, c),
                        v => v.clone(),
                    };
                    match x.to_number() {
                        Ok(x) => *slot = x.trunc() as i64,
                        Err(e) => {
                            failed = Some(e);
                            break;
                        }
                    }
                }
                refs.push(match failed {
                    Some(e) => err(e),
                    None => offset_area(base, n),
                });
            }
        }
        RefArg::Many(RefArray { rows, cols, refs })
    }

    /// INDIRECT outside a parameter that takes references one by one: an array of texts (an
    /// array of references) is `#VALUE!` per element there (see `offset`).
    pub(super) fn indirect(&mut self, args: &[Expr]) -> Ev {
        match self.indirect_refs(args) {
            RefArg::One(ev) => ev,
            RefArg::Many(m) => m.as_values(),
        }
    }

    /// The argument of a parameter that takes references one by one (SUBTOTAL's refs, N, the
    /// *IF(S) ranges, ...): `INDIRECT` or `OFFSET` with array arguments gives one reference per
    /// element, anything else is evaluated as usual.
    pub(super) fn ref_arg(&mut self, e: &Expr) -> RefArg {
        self.ref_arg_with(e, false)
    }

    /// `ref_arg` for a parameter where XLOOKUP gives the reference of its first match (the
    /// number lists, ROWS, ISREF, the *IF(S) ranges: see `xlookup_first_ref`).
    pub(super) fn first_ref_arg(&mut self, e: &Expr) -> RefArg {
        self.ref_arg_with(e, true)
    }

    fn ref_arg_with(&mut self, e: &Expr, first_ref: bool) -> RefArg {
        let mut inner = e;
        while let Expr::Paren(x) = inner {
            inner = x;
        }
        let arg = match inner {
            // Called in place, not through `call`: they take no 3-D reference themselves.
            Expr::Call(name, args) if name.eq_ignore_ascii_case("INDIRECT") => self.refusing_three_d(|s| s.indirect_refs(args)),
            Expr::Call(name, args) if name.eq_ignore_ascii_case("OFFSET") => self.refusing_three_d(|s| s.offset_refs(args)),
            // A LET name or LAMBDA parameter bound to an array of references is still one.
            Expr::Name(n) => match self.env.iter().rev().find(|(k, _)| gridcraft_formula::same_name(k, n)) {
                Some((_, Ev::Refs(m))) => RefArg::Many(RefArray::clone(m)),
                _ => RefArg::One(self.eval(e)),
            },
            _ if first_ref => RefArg::One(self.first_ref_or_eval(e)),
            _ => RefArg::One(self.eval(e)),
        };
        // The one shared check of reference parameters: a function that doesn't take a 3-D
        // reference (ROWS, AREAS, CELL, INDEX, SUBTOTAL, ...) is #VALUE! for one, as Excel.
        match arg {
            RefArg::One(ev) if !self.three_d_ok && super::is_three_d_ev(&ev) => RefArg::One(err(CellError::Value)),
            arg => arg,
        }
    }

    /// Runs `f` as a function that takes no 3-D reference.
    fn refusing_three_d<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let saved = std::mem::replace(&mut self.three_d_ok, false);
        let r = f(self);
        self.three_d_ok = saved;
        r
    }

    /// The argument of a parameter that takes a reference: XLOOKUP there gives the reference of
    /// its first match (see `xlookup_first_ref`); anything else is evaluated as usual.
    pub(super) fn first_ref_or_eval(&mut self, e: &Expr) -> Ev {
        self.xlookup_ref_param(e).unwrap_or_else(|| self.eval(e))
    }

    /// `e`'s value in a parameter that takes a reference when `e` is XLOOKUP; `None` (not
    /// evaluated) for anything else.
    pub(super) fn xlookup_ref_param(&mut self, e: &Expr) -> Option<Ev> {
        let mut inner = e;
        while let Expr::Paren(x) = inner {
            inner = x;
        }
        match inner {
            Expr::Call(name, args) if name.eq_ignore_ascii_case("XLOOKUP") => Some(self.xlookup_first_ref(args)),
            _ => None,
        }
    }

    /// The argument of a reference-only parameter (the *IF(S) ranges, SUBTOTAL's refs, COUNTBLANK,
    /// RANK's ref, CELL, ROW, AREAS, FORMULATEXT, ...): as [`Self::ref_arg`], and a computed array
    /// of values (`IF(SEQUENCE(3),A1:A3)`, CHOOSE with an array index) is lifted over too, one
    /// `#VALUE!` per element, even when it is 1x1: a value is not a reference (as Excel). An array
    /// constant written in the formula stays a value. XLOOKUP gives the reference of its first
    /// match (see `xlookup_first_ref`).
    pub(super) fn ref_param(&mut self, e: &Expr) -> RefArg {
        let mut inner = e;
        while let Expr::Paren(x) = inner {
            inner = x;
        }
        let arg = match inner {
            Expr::Call(name, args) if name.eq_ignore_ascii_case("XLOOKUP") => RefArg::One(self.xlookup_first_ref(args)),
            // A lifted INDEX that isn't kept as one reference: #VALUE! per element (as Excel).
            Expr::Call(name, _) if name.eq_ignore_ascii_case("INDEX") => match self.index_ref_arg(inner) {
                Some((ev, Some(shape))) if !matches!(ev, Ev::R(_)) => match lifted_ref_errors(&ev, shape) {
                    Ev::V(Value::Array(a)) => RefArg::Many(RefArray::not_references(&a)),
                    ev => RefArg::One(ev),
                },
                Some((ev, _)) => RefArg::One(ev),
                None => self.ref_arg(e),
            },
            _ => self.ref_arg(e),
        };
        match arg {
            RefArg::One(Ev::V(Value::Array(a))) if !super::call::is_array_constant(e) => RefArg::Many(RefArray::not_references(&a)),
            arg => arg,
        }
    }

    /// An argument of a number-list function (`walks_reference_arrays`): an array of references
    /// is read element by element, each element's top-left cell (`SUM(OFFSET(H1,{0,2},0,2))` is
    /// H1+H3).
    pub(super) fn walked_ref_arg(&mut self, e: &Expr) -> Ev {
        match self.first_ref_arg(e) {
            RefArg::One(ev) => ev,
            RefArg::Many(m) => m.walked(),
        }
    }

    /// INDIRECT: one reference, or one per element when the text is an array (`#REF!` for an
    /// element that isn't a reference text).
    fn indirect_refs(&mut self, args: &[Expr]) -> RefArg {
        self.host.note_volatile();
        if args.is_empty() || args.len() > 2 {
            return RefArg::One(err(CellError::Value));
        }
        let Some(text) = self.arg_val(args, 0) else { return RefArg::One(err(CellError::Value)) };
        let a1 = match args.get(1) {
            None | Some(Expr::Missing) => true,
            Some(e) => {
                let v = self.value(e).scalar();
                // A text flag counts when it is a number or a logical; any other text is #VALUE!.
                let flag = match &v {
                    Value::Text(_) => v.to_bool().or_else(|_| v.to_number().map(|n| n != 0.0)),
                    Value::Error(e) => Err(*e),
                    v => Ok(v.to_bool().unwrap_or(true)),
                };
                match flag {
                    Ok(b) => b,
                    Err(e) => return RefArg::One(err(e)),
                }
            }
        };
        match text {
            Value::Array(arr) => {
                let refs = arr
                    .data
                    .iter()
                    .map(|v| match v.to_text() {
                        Ok(t) => self.indirect_text(t, a1),
                        Err(_) => err(CellError::Ref),
                    })
                    .collect();
                RefArg::Many(RefArray { rows: arr.rows, cols: arr.cols, refs })
            }
            v => RefArg::One(match v.scalar().to_text() {
                Ok(t) => self.indirect_text(t, a1),
                Err(e) => err(e),
            }),
        }
    }

    /// Calls `f` with the evaluated `args`, or, when some of them are arrays of references, once
    /// per element with that element's reference: an array of the results, in the references'
    /// broadcast shape (`#N/A` where one lacks the position, an element's own error where it is
    /// an error).
    pub(super) fn lift_refs(&mut self, args: Vec<RefArg>, mut f: impl FnMut(&mut Self, Vec<Ev>) -> Ev) -> Ev {
        let mut shape = None;
        for a in &args {
            if let RefArg::Many(m) = a {
                shape = Some(match shape {
                    None => (m.rows, m.cols),
                    Some((r, c)) => (broadcast_dim(r, m.rows), broadcast_dim(c, m.cols)),
                });
            }
        }
        let Some((rows, cols)) = shape else {
            let evs = args
                .into_iter()
                .map(|a| match a {
                    RefArg::One(ev) => ev,
                    RefArg::Many(_) => err(CellError::Value),
                })
                .collect();
            return f(self, evs);
        };
        let Some(len) = broadcast_len(rows, cols) else { return err(CellError::Num) };
        let mut out = Vec::with_capacity(len);
        for r in 0..rows {
            for c in 0..cols {
                let mut evs = Vec::with_capacity(args.len());
                let mut failed = None;
                for a in &args {
                    let ev = match a {
                        RefArg::One(ev) => ev.clone(),
                        RefArg::Many(m) => m.get_broadcast(r, c),
                    };
                    if let (RefArg::Many(_), Ev::V(Value::Error(e))) = (a, &ev) {
                        failed = Some(*e);
                        break;
                    }
                    evs.push(ev);
                }
                out.push(match failed {
                    Some(e) => Value::Error(e),
                    None => {
                        let ev = f(self, evs);
                        self.deref(ev).scalar()
                    }
                });
            }
        }
        Array::new(rows, cols, out).map_or(err(CellError::Value), |a| Ev::V(Value::from(a)))
    }

    fn indirect_text(&mut self, text: String, a1: bool) -> Ev {
        // A leading space makes the text no reference (a trailing one is ignored by the parser).
        if text.starts_with(' ') {
            return err(CellError::Ref);
        }
        // With a1 = FALSE, text that isn't R1C1 can still be a name, but never an A1 reference.
        let (text, a1_ok) = if a1 {
            (text, true)
        } else {
            match r1c1_to_a1(&text, self.at) {
                Ok(Some(a1_text)) => (a1_text, true),
                Ok(None) => (text, false),
                Err(e) => return err(e),
            }
        };
        // Spaces may come before a spill reference's `#` (`D1 #`).
        let text = match text.trim_end().strip_suffix('#') {
            Some(head) => format!("{}#", head.trim_end()),
            None => text,
        };
        let mut parsed = gridcraft_formula::parse(&text);
        if !matches!(&parsed, Ok(e) if spill_cell(e).is_some() || matches!(e, Expr::Ref(_) | Expr::Name(_) | Expr::Struct(_))) {
            // INDIRECT text accepts existing sheet names that cell formulas require quoted.
            // Keep quoted and external workbook prefixes on their usual parsing path.
            if let Some((sheet, reference)) = text.rsplit_once('!')
                && !sheet.starts_with('\'')
                && !sheet.contains(['[', ']'])
                && self.host.workbook().sheet_index(sheet).is_some()
            {
                parsed = gridcraft_formula::parse(&format!("'{}'!{reference}", sheet.replace('\'', "''")));
            }
        }
        match parsed {
            Ok(Expr::Ref(_)) if !a1_ok => err(CellError::Ref),
            Ok(ref e) if let Some(x) = spill_cell(e) => {
                if !a1_ok {
                    return err(CellError::Ref);
                }
                // Only a dynamic array's anchor: a formula holding one value or an error is #REF!,
                // though typed `N1#` is that cell.
                match self.eval(x) {
                    Ev::R(a) => match a.as_slice() {
                        [a] if linked_parts(a.sheet).is_none() => match self.host.spill_range(a.sheet, a.range.start) {
                            Some(range) => Ev::R(vec![Area { three_d: false, zero_blanks: false, sheet: a.sheet, range }]),
                            None => err(CellError::Ref),
                        },
                        _ => err(CellError::Ref),
                    },
                    _ => err(CellError::Ref),
                }
            }
            Ok(e @ (Expr::Ref(_) | Expr::Name(_) | Expr::Struct(_))) => match self.eval(&e) {
                // INDIRECT reads another workbook only while it is open (Microsoft's INDIRECT
                // documentation): `#REF!` for a linked one. Nor is 3-D text (or a name holding a
                // 3-D reference) a reference to INDIRECT: `#REF!`, as Excel.
                Ev::R(a) if a.iter().all(|x| linked_parts(x.sheet).is_none() && !x.three_d) => Ev::R(a),
                _ => err(CellError::Ref),
            },
            _ => err(CellError::Ref),
        }
    }

    /// INDEX of an array of references (OFFSET/INDIRECT with array arguments): the selected
    /// element, a reference. A row or column of 0, or an array of positions, would select several
    /// references, which a cell can't hold: `#VALUE!`.
    fn index_of_refs(&mut self, m: &RefArray, args: &[Expr]) -> Ev {
        if args.len() > 3 {
            return err(CellError::Value);
        }
        let mut pos = [1usize; 2];
        for (slot, i) in pos.iter_mut().zip(1..3) {
            let v = match args.get(i) {
                None | Some(Expr::Missing) => Value::Number(if i == 1 { 0.0 } else { 1.0 }),
                Some(e) => self.value(e),
            };
            let n = match v {
                Value::Array(_) => return err(CellError::Value),
                v => match v.to_number() {
                    Ok(n) => n.trunc(),
                    Err(e) => return err(e),
                },
            };
            if n < 0.0 {
                return err(CellError::Value);
            }
            *slot = if n > usize::MAX as f64 { usize::MAX } else { n as usize };
        }
        let [mut r, mut c] = pos;
        // INDEX(refs, n) on one row or one column counts along it.
        if args.len() == 2 {
            if m.rows == 1 {
                (r, c) = (1, r);
            } else if m.cols != 1 {
                return err(CellError::Ref);
            }
        }
        // A row or column of 0 takes the whole of a dimension that has only one element.
        if r == 0 && m.rows == 1 {
            r = 1;
        }
        if c == 0 && m.cols == 1 {
            c = 1;
        }
        if r == 0 || c == 0 {
            return err(CellError::Value);
        }
        m.pick(r, c)
    }

    pub(super) fn index(&mut self, args: &[Expr]) -> Ev {
        self.index_lifted(args).0
    }

    /// INDEX, with the shape it was lifted to when a row or column position is an array (`None`
    /// otherwise). A lifted INDEX of a reference is an array of references: read as values where
    /// a value is needed, `#VALUE!` per element where a reference is (see [`lifted_ref_errors`]).
    /// Only a 1x1 array constant position keeps the reference itself (`ISREF(INDEX(A1:A3,{2}))`
    /// is TRUE, `CELL("address",INDEX(A1:A3,{2}))` is `$A$2`, as Excel).
    pub(super) fn index_lifted(&mut self, args: &[Expr]) -> (Ev, Option<(usize, usize)>) {
        if args.is_empty() || args.len() > 4 {
            return (err(CellError::Value), None);
        }
        let src = match self.ref_arg(&args[0]) {
            RefArg::One(ev) => ev,
            RefArg::Many(m) => return (self.index_of_refs(&m, args), None),
        };
        let mut arg = |i: usize| match args.get(i) {
            None | Some(Expr::Missing) => None,
            Some(e) => Some(self.value(e)),
        };
        let (rows, cols) = (arg(1), arg(2));
        let area_n = match self.arg_num(args, 3, 1.0) {
            Ok(n) => n.trunc() as i64,
            Err(e) => return (err(e), None),
        };
        // An area number below 1 (0, -1, 0.5 once truncated) is #VALUE! in Excel; past the last area, #REF!.
        if area_n < 1 {
            return (err(CellError::Value), None);
        }
        let two = args.len() == 2;
        let num = |v: &Option<Value>| v.as_ref().map_or(Ok(0.0), |v| v.to_number()).map(|n| n.trunc() as i64);
        // Arrays of positions pick a value for each: INDEX(A1:C10,{1;2},{1,3}) is 2×2.
        if let (Some(Value::Array(_)), _) | (_, Some(Value::Array(_))) = (&rows, &cols) {
            let as_array = |v: &Option<Value>| match v {
                Some(Value::Array(a)) => Arc::clone(a),
                Some(v) => Arc::new(Array::scalar(v.clone())),
                None => Arc::new(Array::scalar(Value::Number(0.0))),
            };
            let (ra, ca) = (as_array(&rows), as_array(&cols));
            let (h, w) = (ra.rows.max(ca.rows), ra.cols.max(ca.cols));
            if (h as u64).saturating_mul(w as u64) > MAX_CELLS {
                return (err(CellError::Num), Some((h, w)));
            }
            let written = |i: usize, v: &Option<Value>| !matches!(v, Some(Value::Array(_))) || args.get(i).is_some_and(is_array_constant);
            if (h, w) == (1, 1)
                && matches!(src, Ev::R(_))
                && written(1, &rows)
                && written(2, &cols)
                && let (Ok(row), Ok(col)) = (num(&Some(ra.get_broadcast(0, 0))), num(&Some(ca.get_broadcast(0, 0))))
            {
                let one = self.index_one(src.clone(), row, col, area_n, two);
                if matches!(&one, Ev::R(areas) if matches!(areas.as_slice(), [a] if a.range.is_single())) {
                    return (one, Some((1, 1)));
                }
            }
            let mut out = Vec::with_capacity(h * w);
            for r in 0..h {
                for c in 0..w {
                    let pos = (num(&Some(ra.get_broadcast(r, c))), num(&Some(ca.get_broadcast(r, c))));
                    let v = match pos {
                        // A position that picks several cells is #CALC!. That is decided from the
                        // shape: reading the block first, for every position, let a short formula
                        // read one large range over and over only to discard it.
                        (Ok(row), Ok(col)) if index_picks_several_values(&src, row, col, two) => Value::Error(CellError::Calc),
                        (Ok(row), Ok(col)) => {
                            let one = self.index_one(src.clone(), row, col, area_n, two);
                            let cells = match &one {
                                Ev::R(areas) => match areas.as_slice() {
                                    [a] => self.area_cells(a),
                                    _ => 0,
                                },
                                _ => 0,
                            };
                            if cells > MAX_CELLS {
                                // As reading it would answer.
                                Value::Error(CellError::Num)
                            } else if cells > 1 {
                                Value::Error(CellError::Calc)
                            } else {
                                match self.deref(one) {
                                    Value::Array(a) if a.rows * a.cols > 1 => Value::Error(CellError::Calc),
                                    v => v.scalar(),
                                }
                            }
                        }
                        (Err(e), _) | (_, Err(e)) => Value::Error(e),
                    };
                    out.push(v);
                }
            }
            return (Ev::V(Array::new(h, w, out).map(Value::from).unwrap_or(Value::Error(CellError::Value))), Some((h, w)));
        }
        let (row, col) = match (num(&rows), num(&cols)) {
            (Ok(r), Ok(c)) => (r, c),
            (Err(e), _) | (_, Err(e)) => return (err(e), None),
        };
        (self.index_one(src, row, col, area_n, two), None)
    }

    /// The argument of a parameter that takes a reference: a lifted INDEX (array positions) gives
    /// `ev` with its lifted shape, anything else `None`, evaluated as usual by the caller.
    pub(super) fn index_ref_arg(&mut self, e: &Expr) -> Option<(Ev, Option<(usize, usize)>)> {
        let mut inner = e;
        while let Expr::Paren(x) = inner {
            inner = x;
        }
        match inner {
            Expr::Call(name, args) if name.eq_ignore_ascii_case("INDEX") => Some(self.index_lifted(args)),
            _ => None,
        }
    }

    /// Cells that reading `a` gives: its own size, or for a large block the part inside the
    /// sheet's used range (what [`Evaluator::area_value`] reads).
    fn area_cells(&mut self, a: &Area) -> u64 {
        if a.range.is_single() {
            return 1;
        }
        let r = self.read_range(a);
        u64::from(r.height()) * u64::from(r.width())
    }

    /// INDEX for one row and column position (0 = the whole column or row).
    fn index_one(&mut self, src: Ev, row: i64, col: i64, area_n: i64, two_args: bool) -> Ev {
        if row < 0 || col < 0 {
            return err(CellError::Value);
        }
        match src {
            Ev::R(areas) => {
                let area = usize::try_from((area_n as u64).saturating_sub(1)).ok();
                let Some(a) = area.and_then(|i| areas.get(i)).copied() else { return err(CellError::Ref) };
                let r = a.range;
                // A single row or column with one index picks along it. An area with several rows
                // and columns needs both: `INDEX(A1:C3,2)` is #REF! in Excel (an empty third
                // argument, `INDEX(A1:C3,2,)`, still means the whole row). Arrays differ:
                // `INDEX({1,2;3,4},2)` is the row.
                if two_args && r.height() > 1 && r.width() > 1 {
                    return err(CellError::Ref);
                }
                let (row, col) = if two_args && r.height() == 1 { (1, row) } else { (row, col) };
                if row as u64 > r.height() as u64 || col as u64 > r.width() as u64 {
                    return err(CellError::Ref);
                }
                let (r0, r1) = if row == 0 { (r.start.row, r.end.row) } else { (r.start.row + row as u32 - 1, r.start.row + row as u32 - 1) };
                let (c0, c1) = if col == 0 { (r.start.col, r.end.col) } else { (r.start.col + col as u32 - 1, r.start.col + col as u32 - 1) };
                Ev::R(vec![Area {
                    three_d: false,
                    zero_blanks: false,
                    sheet: a.sheet,
                    range: RangeRef::new(CellRef::new(r0, c0), CellRef::new(r1, c1)),
                }])
            }
            Ev::V(Value::Array(arr)) => {
                // One index into a one-row array, or into a one-column array of values
                // (`{10;20;30}`, `SEQUENCE(3)`), picks a single value along it. A column an array
                // function laid out from a reference with blank cells (`TOCOL(D6:D8)`,
                // `VSTACK(D6,G1)`, `FILTER(D6:D8,...)` over empty D6:D8) keeps the 1x1 array, as
                // measured in Excel.
                let (row, col) = if two_args && arr.rows == 1 {
                    (1, row)
                } else if two_args && arr.cols == 1 && arr.blanks.is_none() && !arr.data.iter().any(|v| matches!(v, Value::Empty)) {
                    (row, 1)
                } else {
                    (row, col)
                };
                if row as usize > arr.rows || col as usize > arr.cols {
                    return err(CellError::Ref);
                }
                // An element a shape function marked as a blank cell (`TOCOL(A1:A3)`) is blank again.
                let at = |r: usize, c: usize| -> Option<Value> {
                    let blank = arr.blanks.as_ref().is_some_and(|m| m.get(r * arr.cols + c).copied().unwrap_or(false));
                    if blank && r < arr.rows && c < arr.cols { Some(Value::Empty) } else { arr.get(r, c).cloned() }
                };
                match (row, col) {
                    (0, 0) => Ev::V(Value::Array(arr)),
                    (0, c) => Ev::V(Array::column((0..arr.rows).map(|r| at(r, c as usize - 1).unwrap_or_default()).collect()).into()),
                    (r, 0) => Ev::V(Array::row((0..arr.cols).map(|c| at(r as usize - 1, c).unwrap_or_default()).collect()).into()),
                    (r, c) => Ev::V(at(r as usize - 1, c as usize - 1).unwrap_or(Value::Error(CellError::Ref))),
                }
            }
            Ev::V(Value::Error(e)) => err(e),
            Ev::CappedText(t) => {
                if row <= 1 && col <= 1 {
                    Ev::V(Value::Text(t))
                } else {
                    err(CellError::Ref)
                }
            }
            Ev::V(v) => {
                if row <= 1 && col <= 1 {
                    Ev::V(v)
                } else {
                    err(CellError::Ref)
                }
            }
            Ev::L(_) | Ev::Refs(_) => err(CellError::Value),
        }
    }

    /// DROP of a single-area reference returns the remaining cells as a reference, as Excel does,
    /// so INDEX of it is a cell (an empty one stays blank, `TYPE` 1). Whole rows or columns,
    /// TRIMRANGE results, unions and counts that aren't plain numbers go to the library function.
    pub(super) fn drop_ref(&mut self, args: &[Expr]) -> Ev {
        if (2..=3).contains(&args.len())
            && let Ev::R(areas) = self.eval(&args[0])
            && let [a] = areas.as_slice()
            && !a.zero_blanks
            && !a.range.is_full_rows()
            && !a.range.is_full_cols()
        {
            let a = *a;
            let mut count = |i: usize| -> Option<Option<i64>> {
                match args.get(i) {
                    None | Some(Expr::Missing) => Some(None),
                    Some(e) => match self.value(e) {
                        Value::Number(n) if n.is_finite() && n.abs() <= 1e15 => Some(Some(n.trunc() as i64)),
                        _ => None,
                    },
                }
            };
            if let (Some(dr), Some(dc)) = (count(1), count(2)) {
                let r = a.range;
                let rows = drop_span(r.start.row, r.height(), dr);
                let cols = drop_span(r.start.col, r.width(), dc);
                return match (rows, cols) {
                    (Some((r0, r1)), Some((c0, c1))) => Ev::R(vec![Area {
                        three_d: false,
                        zero_blanks: false,
                        sheet: a.sheet,
                        range: RangeRef::new(CellRef::new(r0, c0), CellRef::new(r1, c1)),
                    }]),
                    _ => err(CellError::Calc),
                };
            }
        }
        self.builtin("DROP", args)
    }

    /// TAKE of a single-area reference returns the kept cells as a reference, as Excel does, so it
    /// can feed ISREF, CELL or the range operator. The same inputs as [`Self::drop_ref`] go to
    /// the library function.
    pub(super) fn take_ref(&mut self, args: &[Expr]) -> Ev {
        if (2..=3).contains(&args.len())
            && let Ev::R(areas) = self.eval(&args[0])
            && let [a] = areas.as_slice()
            && !a.zero_blanks
            && !a.range.is_full_rows()
            && !a.range.is_full_cols()
        {
            let a = *a;
            let mut count = |i: usize| -> Option<Option<i64>> {
                match args.get(i) {
                    None | Some(Expr::Missing) => Some(None),
                    Some(e) => match self.value(e) {
                        Value::Number(n) if n.is_finite() && n.abs() <= 1e15 => Some(Some(n.trunc() as i64)),
                        _ => None,
                    },
                }
            };
            if let (Some(tr), Some(tc)) = (count(1), count(2)) {
                let r = a.range;
                let rows = take_span(r.start.row, r.height(), tr);
                let cols = take_span(r.start.col, r.width(), tc);
                return match (rows, cols) {
                    (Some((r0, r1)), Some((c0, c1))) => Ev::R(vec![Area {
                        three_d: false,
                        zero_blanks: false,
                        sheet: a.sheet,
                        range: RangeRef::new(CellRef::new(r0, c0), CellRef::new(r1, c1)),
                    }]),
                    _ => err(CellError::Calc),
                };
            }
        }
        self.builtin("TAKE", args)
    }

    /// TRANSPOSE, WRAPROWS and WRAPCOLS of a reference to one empty cell: TRANSPOSE gives the
    /// number 0 and the wrapping functions `#VALUE!`, as in Excel. Everything else (including a
    /// blank inside a larger range or a 1x1 array) goes to the library function.
    pub(super) fn single_blank_shape(&mut self, name: &str, args: &[Expr]) -> Ev {
        let arity = if name == "TRANSPOSE" { args.len() == 1 } else { (2..=3).contains(&args.len()) };
        if arity
            && let Some(first) = args.first()
            && let Ev::R(areas) = self.eval(first)
            && let [a] = areas.as_slice()
            && a.range.is_single()
            && self.area_value(a) == Value::Empty
        {
            return if name == "TRANSPOSE" { Ev::V(Value::number(0.0)) } else { err(CellError::Value) };
        }
        self.builtin(name, args)
    }

    /// XLOOKUP whose result range is a reference returns a reference, as in Excel, so that it can
    /// end a range (`SUM(XLOOKUP(a,…):XLOOKUP(b,…))`) or feed CELL. Everything else (arrays of
    /// lookup values, array arguments, errors) goes to the library function.
    pub(super) fn xlookup(&mut self, args: &[Expr]) -> Ev {
        self.xlookup_with(args, false)
    }

    /// XLOOKUP given to a parameter that takes a reference (SUM's numbers, ROWS, ISREF, the
    /// *IF(S) ranges, VLOOKUP's table, ...): with an array of lookup values and reference
    /// arrays, Excel passes one reference there, the match of the first lookup value
    /// (`SUM(XLOOKUP({3;2},A1:A6,A1:A6))` is 3). Elsewhere the array of matches is unchanged.
    pub(super) fn xlookup_first_ref(&mut self, args: &[Expr]) -> Ev {
        self.xlookup_with(args, true)
    }

    fn xlookup_with(&mut self, args: &[Expr], first_ref: bool) -> Ev {
        if (3..=6).contains(&args.len())
            && let (Ev::R(look), Ev::R(ret)) = (self.eval(&args[1]), self.eval(&args[2]))
            && let ([l], [r]) = (look.as_slice(), ret.as_slice())
            && let Some(spec) = gridcraft_functions::lookup("XMATCH")
        {
            let key = match self.value(&args[0]) {
                Value::Array(keys) if first_ref => keys.data.first().cloned().unwrap_or(Value::Error(CellError::Value)),
                key => key,
            };
            let (l, r) = (*l, *r);
            // A one-cell lookup range is a vector of length 1 either way: it runs along the return
            // range's one-row (vertical) or one-column (horizontal) side.
            let one = l.range.is_single();
            let vertical = l.range.width() == 1 && (l.range.height() > 1 || (one && r.range.height() == 1));
            let horizontal = l.range.height() == 1 && (l.range.width() > 1 || (one && !vertical && r.range.width() == 1));
            let same_len = if vertical { r.range.height() == l.range.height() } else { r.range.width() == l.range.width() };
            if !matches!(key, Value::Array(_)) && (vertical || horizontal) && same_len {
                let mut xargs = vec![Arg::val(key), Arg::reference(self.area_value(&l))];
                // An empty match_mode before a given search_mode is the default (0), not the end.
                let given = |i: usize| args.get(i).is_some_and(|e| !matches!(e, Expr::Missing));
                let last = if given(5) {
                    5
                } else if given(4) {
                    4
                } else {
                    3
                };
                for i in 4..=last {
                    match args.get(i) {
                        Some(Expr::Missing) | None => xargs.push(Arg::val(Value::Number(0.0))),
                        Some(e) => {
                            let value = self.value(e);
                            let blank_value = value == Value::Empty;
                            xargs.push(Arg {
                                value,
                                from_ref: false,
                                blank_value,
                                trimmed_blanks: 0,
                                multi_area: false,
                                areas: Vec::new(),
                                from_literal: false,
                            });
                        }
                    }
                }
                let mut ctx = FnCtx { ev: self, criteria: None, lambda: None, capped_text: false };
                return match gridcraft_functions::call(spec, &xargs, &mut ctx) {
                    Value::Number(p) if p >= 1.0 => {
                        let k = p as u32 - 1;
                        let range = if vertical {
                            RangeRef::new(
                                CellRef::new(r.range.start.row + k, r.range.start.col),
                                CellRef::new(r.range.start.row + k, r.range.end.col),
                            )
                        } else {
                            RangeRef::new(
                                CellRef::new(r.range.start.row, r.range.start.col + k),
                                CellRef::new(r.range.end.row, r.range.start.col + k),
                            )
                        };
                        Ev::R(vec![Area { three_d: false, zero_blanks: false, sheet: r.sheet, range }])
                    }
                    Value::Error(CellError::NA) if args.get(3).is_some_and(|e| !matches!(e, Expr::Missing)) => self.eval(&args[3]),
                    Value::Error(e) => err(e),
                    _ => err(CellError::Value),
                };
            }
        }
        self.builtin("XLOOKUP", args)
    }

    /// CELL: lifted over an info_type array and over an array of references (or a computed
    /// array, one #VALUE! per element) in its reference.
    pub(super) fn cell_info(&mut self, args: &[Expr]) -> Ev {
        let kind = match self.arg_val(args, 0) {
            Some(Value::Array(a)) => RefArg::Many(RefArray { rows: a.rows, cols: a.cols, refs: a.data.iter().cloned().map(Ev::V).collect() }),
            Some(v) => RefArg::One(Ev::V(v)),
            None => return err(CellError::Value),
        };
        let mut lifted = vec![kind];
        if let Some(a) = args.get(1) {
            lifted.push(self.ref_param(a));
        }
        self.lift_refs(lifted, |s, mut evs| {
            let reference = if evs.len() > 1 { evs.pop() } else { None };
            let kind = evs.pop().map_or(Value::Error(CellError::Value), |ev| s.deref(ev).scalar());
            s.cell_info_of(kind, reference)
        })
    }

    fn cell_info_of(&mut self, kind: Value, reference: Option<Ev>) -> Ev {
        let kind = match kind.to_text() {
            Ok(t) => t.to_ascii_lowercase(),
            Err(e) => return err(e),
        };
        let mut later: Vec<Area> = Vec::new();
        let area = match reference {
            Some(Ev::R(a)) => {
                later = a.iter().skip(1).copied().collect();
                a.first().copied()
            }
            // Without a reference, the active sheet's active cell when the sheet calculates, as
            // Excel: what makes the "highlight the active row" rule `CELL("row")=CELL("row",A1)` work.
            None => {
                let wb = self.host.workbook();
                let sheet = wb.active_sheet();
                Some(Area { three_d: false, zero_blanks: false, sheet, range: RangeRef::cell(wb.sheet(sheet).map_or(self.at, |s| s.view_active)) })
            }
            _ => return err(CellError::Value),
        };
        let Some(a) = area else { return err(CellError::Ref) };
        let c = a.range.start;
        let wb = self.host.workbook();
        let sheet = wb.sheet(a.sheet);
        match kind.as_str() {
            // A union lists every area in written order, the first as its top-left cell and the
            // others in full (`$P$2,$P$7:$P$8`), as Excel.
            "address" => {
                let cell = |c: CellRef| format!("${}${}", gridcraft_core::col_to_letters(c.col), c.row + 1);
                // Another sheet's reference is prefixed `[<file>]<sheet>!` once, the pair quoted when
                // the sheet name would need quotes or the file name has anything but ASCII letters,
                // digits, `.` and `_` (a space or hyphen, as measured in Excel). Without a file, just
                // the sheet.
                let mut text = match sheet {
                    Some(s) if a.sheet != self.sheet => {
                        let file = wb.source_path.as_ref().map(|p| p.file_name().unwrap_or_default().to_string_lossy().into_owned());
                        let file_needs_quotes =
                            file.as_deref().is_some_and(|f| !f.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '.' || ch == '_'));
                        let pair = match &file {
                            Some(f) => format!("[{f}]{}", s.name),
                            None => s.name.clone(),
                        };
                        let quoted = if file_needs_quotes || gridcraft_core::sheet_needs_quotes(&s.name) {
                            format!("'{}'", pair.replace('\'', "''"))
                        } else {
                            pair
                        };
                        format!("{quoted}!")
                    }
                    _ => String::new(),
                };
                text.push_str(&cell(c));
                for x in &later {
                    text.push(',');
                    text.push_str(&cell(x.range.start));
                    if !x.range.is_single() {
                        text.push(':');
                        text.push_str(&cell(x.range.end));
                    }
                }
                Ev::V(Value::text(text))
            }
            "row" => Ev::V(Value::number(c.row as f64 + 1.0)),
            "col" => Ev::V(Value::number(c.col as f64 + 1.0)),
            "contents" => Ev::V(self.cell(a.sheet, c)),
            "type" => {
                let v = self.cell(a.sheet, c);
                Ev::V(Value::text(match v {
                    Value::Empty => "b",
                    Value::Text(_) => "l",
                    _ => "v",
                }))
            }
            // Excel returns `{width, is_default}`: the second item is TRUE only for a column with no
            // width of its own that is not hidden. A legacy cell formula shows the first item.
            "width" => {
                let width = sheet.map_or(8.43, |s| gridcraft_model::points_to_chars(s.col_width(c.col) as f64, wb.digit_width())).round();
                let is_default = sheet.is_none_or(|s| s.cols.get(&c.col).is_none_or(|info| info.size.is_none() && !info.hidden));
                match gridcraft_core::Array::new(1, 2, vec![Value::number(width), Value::Bool(is_default)]) {
                    Some(arr) => Ev::V(Value::from(arr)),
                    None => Ev::V(Value::number(width)),
                }
            }
            // Excel's `<folder>/[<file>]<sheet>`, which the classic sheet-name formula splits on
            // the `]`. Empty until the workbook has a file of its own, as in Excel (#1489).
            "filename" => Ev::V(Value::text(match &wb.source_path {
                Some(file) => {
                    let name = file.file_name().unwrap_or_default().to_string_lossy();
                    let on = sheet.map_or("", |s| s.name.as_str());
                    file.parent().unwrap_or(std::path::Path::new("")).join(format!("[{name}]{on}")).to_string_lossy().into_owned()
                }
                None => String::new(),
            })),
            "sheetname" => Ev::V(Value::text(sheet.map(|s| s.name.clone()).unwrap_or_default())),
            "protect" => Ev::V(Value::number(if sheet.is_some_and(|s| wb.styles.get(s.style_id(c)).protection.locked) { 1.0 } else { 0.0 })),
            "format" | "color" => {
                let code = sheet.map(|s| wb.styles.get(s.style_id(c)).num_fmt.as_str().to_string()).unwrap_or_default();
                let fmt = gridcraft_numfmt::NumberFormat::parse(&code);
                Ev::V(if kind == "format" {
                    Value::text(fmt.cell_format_code())
                } else {
                    Value::number(if fmt.negative_color() { 1.0 } else { 0.0 })
                })
            }
            // 1 when the first section is a number section with an escaped `\(` literal.
            "parentheses" => {
                let code = sheet.map(|s| wb.styles.get(s.style_id(c)).num_fmt.as_str().to_string()).unwrap_or_default();
                let fmt = gridcraft_numfmt::NumberFormat::parse(&code);
                Ev::V(Value::number(if fmt.parentheses() { 1.0 } else { 0.0 }))
            }
            // Non-empty text cells report their horizontal alignment; numbers, empty cells and the
            // empty text report "".
            "prefix" => {
                let text = matches!(self.cell(a.sheet, c), Value::Text(t) if !t.is_empty());
                let wb = self.host.workbook();
                let prefix = if text {
                    match wb.sheet(a.sheet).map(|s| wb.styles.get(s.style_id(c)).align.h) {
                        Some(gridcraft_model::HAlign::Center | gridcraft_model::HAlign::CenterAcross) => "^",
                        Some(gridcraft_model::HAlign::Right) => "\"",
                        Some(gridcraft_model::HAlign::Fill) => "\\",
                        _ => "'",
                    }
                } else {
                    ""
                };
                Ev::V(Value::text(prefix))
            }
            _ => err(CellError::Value),
        }
    }

    pub(super) fn subtotal(&mut self, name: &str, args: &[Expr]) -> Ev {
        // SUBTOTAL needs function_num and ref1; AGGREGATE needs function_num, options and ref1.
        let min_args = if name == "AGGREGATE" { 3 } else { 2 };
        if args.len() < min_args {
            return err(CellError::Value);
        }
        let code = match self.arg_num(args, 0, 0.0) {
            Ok(n) => n.trunc() as u32,
            Err(e) => return err(e),
        };
        let (func, options, rest) = if name == "AGGREGATE" {
            // Options outside 0..=7 are #VALUE! (8, 9, -1, -0.5); a fraction inside the range
            // truncates (6.9 -> 6).
            let opt = match self.arg_num(args, 1, 0.0) {
                Ok(n) if (0.0..8.0).contains(&n) => n.trunc() as u32,
                Ok(_) => return err(CellError::Value),
                Err(e) => return err(e),
            };
            (code, opt, &args[2..])
        } else {
            let (f, ignore_hidden) = if code > 100 { (code - 100, true) } else { (code, false) };
            (f, if ignore_hidden { 5 } else { 0 }, &args[1..])
        };
        if !(1..=19).contains(&func) || (name == "SUBTOTAL" && func > 11) {
            return err(CellError::Value);
        }
        let mut k = None;
        let refs = if name == "AGGREGATE" && func >= 14 { &rest[..1.min(rest.len())] } else { rest };
        if name == "AGGREGATE" && func >= 14 {
            // A k read through a reference (cell, name, INDEX, INDIRECT) that holds an error is
            // #VALUE!; a computed error (E1+0, NA()) keeps its own error.
            if let Some(e) = rest.get(1) {
                let ev = self.eval(e);
                let by_ref = matches!(ev, Ev::R(_));
                let v = self.deref(ev);
                if by_ref && v.is_error() {
                    return err(CellError::Value);
                }
                k = Some(v);
            }
        }
        // SUBTOTAL lifts over a computed array too (one #VALUE! per element); AGGREGATE's array
        // form (14-19) takes it as values.
        let refs: Vec<RefArg> = refs.iter().map(|e| if name == "SUBTOTAL" { self.ref_param(e) } else { self.ref_arg(e) }).collect();
        // AGGREGATE's reference form takes references, not an array of them (SUBTOTAL lifts it).
        // Its array form (14-19) does not lift it either.
        if name == "AGGREGATE" && refs.iter().any(|r| matches!(r, RefArg::Many(_))) {
            return err(CellError::Value);
        }
        self.lift_refs(refs, |s, evs| s.subtotal_of(name, func, options, k.as_ref(), evs))
    }

    /// SUBTOTAL or AGGREGATE of evaluated references (`func` and `options` already checked).
    fn subtotal_of(&mut self, name: &str, func: u32, options: u32, k: Option<&Value>, refs: Vec<Ev>) -> Ev {
        let skip_hidden = matches!(options, 1 | 3 | 5 | 7);
        // SUBTOTAL leaves out rows a filter hides whatever the function number (Microsoft's
        // SUBTOTAL documentation); 101-111 also leave out rows hidden by hand.
        let skip_filtered = name == "SUBTOTAL";
        let skip_errors = matches!(options, 2 | 3 | 6 | 7);
        // SUBTOTAL always leaves out nested SUBTOTAL/AGGREGATE cells (101-111 too); AGGREGATE does so for options 0-3.
        let skip_nested = name == "SUBTOTAL" || options <= 3;
        let mut values = Vec::new();
        // Every cell visited (even one skipped as hidden, nested or an error) and every value
        // counts against one budget for the whole call. All arguments are evaluated (references
        // stay lazy) and charged before any cell is read: a value stored in XFD1048576 makes
        // `A:XFD` trim to the whole sheet, ~17 billion cells (#2175).
        enum Input {
            Cells(usize, RangeRef),
            Values(Value),
        }
        let mut inputs = Vec::new();
        let mut budget = MAX_CELLS;
        for ev in refs {
            match ev {
                Ev::R(areas) => {
                    for a in areas {
                        let range = self.trim(&a);
                        budget = match budget.checked_sub(range.count()) {
                            Some(left) => left,
                            None => return err(CellError::Num),
                        };
                        inputs.push(Input::Cells(a.sheet, range));
                    }
                }
                // AGGREGATE 1-13 take references only: a literal or computed value is #VALUE!.
                Ev::CappedText(_) if name == "AGGREGATE" && func < 14 => return err(CellError::Value),
                Ev::CappedText(t) => {
                    budget = match budget.checked_sub(1) {
                        Some(left) => left,
                        None => return err(CellError::Num),
                    };
                    inputs.push(Input::Values(Value::Text(t)));
                }
                Ev::V(v) if name == "AGGREGATE" && func < 14 && !v.is_error() => return err(CellError::Value),
                Ev::V(v) => {
                    let n = match &v {
                        Value::Array(a) => u64::try_from(a.data.len()).unwrap_or(u64::MAX),
                        _ => 1,
                    };
                    budget = match budget.checked_sub(n) {
                        Some(left) => left,
                        None => return err(CellError::Num),
                    };
                    inputs.push(Input::Values(v));
                }
                Ev::L(_) | Ev::Refs(_) => return err(CellError::Value),
            }
        }
        for input in inputs {
            match input {
                Input::Cells(sheet, range) => {
                    for c in range.iter() {
                        let (hidden, nested) = {
                            let wb = self.host.workbook();
                            let s = wb.sheet(sheet);
                            let hidden =
                                s.is_some_and(|s| if skip_hidden { s.is_row_hidden(c.row) } else { skip_filtered && s.is_row_filtered(c.row) });
                            let nested = skip_nested
                                && s.and_then(|s| s.cell(c)).and_then(|cell| cell.formula.as_ref()).is_some_and(|f| calls_subtotal(&f.text));
                            (hidden, nested)
                        };
                        if hidden || nested {
                            continue;
                        }
                        let v = self.host.cell_value(sheet, c);
                        if skip_errors && v.is_error() {
                            continue;
                        }
                        values.push(v);
                    }
                }
                Input::Values(Value::Array(a)) => values.extend(a.data.iter().filter(|v| !(skip_errors && v.is_error())).cloned()),
                Input::Values(v) => values.push(v),
            }
        }
        if let Some(k) = k {
            return Ev::V(gridcraft_functions::aggregate_values_k(func, &values, k));
        }
        Ev::V(gridcraft_functions::aggregate_values(func, &values))
    }
}

/// The reference `[rows, cols, height, width]` away from `base` (OFFSET's single-reference rule):
/// `#REF!` for a zero size or a range off the sheet.
/// A lifted INDEX (`shape`, its value `ev`) where a reference is needed (ROW, COLUMN, CELL, the
/// *IF(S) ranges): an array of references, which those take as `#VALUE!` per element (an element's
/// own error where it is one), as Excel.
pub(super) fn lifted_ref_errors(ev: &Ev, (rows, cols): (usize, usize)) -> Ev {
    let data: Vec<Value> = match ev {
        Ev::V(Value::Array(a)) => a.data.iter().map(|v| Value::Error(v.as_error().unwrap_or(CellError::Value))).collect(),
        Ev::V(Value::Error(e)) => return err(*e),
        _ => vec![Value::Error(CellError::Value); rows.saturating_mul(cols)],
    };
    let (rows, cols) = if let Ev::V(Value::Array(a)) = ev { (a.rows, a.cols) } else { (rows, cols) };
    Array::new(rows, cols, data).map_or(err(CellError::Value), |a| Ev::V(Value::from(a)))
}

fn offset_area(base: Area, [rows, cols, h, w]: [i64; 4]) -> Ev {
    if h == 0 || w == 0 {
        return err(CellError::Ref);
    }
    let r0 = (base.range.start.row as i64).saturating_add(rows);
    let c0 = (base.range.start.col as i64).saturating_add(cols);
    let (r0, r1) = if h > 0 { (r0, r0.saturating_add(h - 1)) } else { (r0.saturating_add(h + 1), r0) };
    let (c0, c1) = if w > 0 { (c0, c0.saturating_add(w - 1)) } else { (c0.saturating_add(w + 1), c0) };
    if r0 < 0 || c0 < 0 || r1 >= MAX_ROWS as i64 || c1 >= MAX_COLS as i64 {
        return err(CellError::Ref);
    }
    Ev::R(vec![Area {
        three_d: false,
        zero_blanks: false,
        sheet: base.sheet,
        range: RangeRef::new(CellRef::new(r0 as u32, c0 as u32), CellRef::new(r1 as u32, c1 as u32)),
    }])
}

#[cfg(test)]
mod calls_subtotal_tests {
    use super::calls_subtotal;

    #[test]
    fn finds_calls_but_not_quoted_text_or_longer_names() {
        for f in
            ["=SUBTOTAL(9,A1)", "=1+aggregate(9,0,A1)", "=\"x\"&SUBTOTAL(9,A1)", "='S\"t'!A1+SUBTOTAL(9,A1)", "=T[[#This Row],[a']]]]+SUBTOTAL(9,A1)"]
        {
            assert!(calls_subtotal(f), "{f}");
        }
        for f in
            ["=IF(\"SUBTOTAL(\"=\"\",0,1)", "=\"a\"\"SUBTOTAL(\"", "='SUBTOTAL(x'!A1", "=XSUBTOTAL(1)", "=_xlfn.MY_AGGREGATE(1)", "=T[SUBTOTAL(]"]
        {
            assert!(!calls_subtotal(f), "{f}");
        }
    }
}

#[cfg(test)]
mod indirect_text_tests {
    use super::*;
    use gridcraft_model::{Sheet, Workbook};

    #[test]
    fn indirect_sheet_prefix_retry_preserves_reference_rules() {
        let mut wb = Workbook::new();
        for name in ["1Month", "1O'Brien", "1!Month"] {
            let mut sheet = Sheet::new(name);
            sheet.set_value(CellRef::new(0, 0), Value::Number(7.0));
            wb.sheets.push(Arc::new(sheet));
        }
        for formula in [
            "=INDIRECT(\"1month!a1\")",
            "=INDIRECT(\"1O'Brien!A1\")",
            "=INDIRECT(\"1!Month!A1\")",
            "=INDIRECT(\"1month!R1C1\",FALSE)",
            "=SUM(INDIRECT(\"1month!R1C1:R2C1\",FALSE))",
            "=INDIRECT(\"1O'Brien!R1C1\",FALSE)",
            "=INDIRECT(\"1!Month!RC\",FALSE)",
            "=INDIRECT(\"'1O''Brien'!A1\")",
        ] {
            assert_eq!(crate::evaluate(&wb, 0, CellRef::new(0, 0), formula), Value::Number(7.0), "{formula}");
        }
        for formula in [
            "=INDIRECT(\"1month!A1\",FALSE)",
            "=INDIRECT(\"[Book]1Month!A1\")",
            "=INDIRECT(\"[Book]1Month!R1C1\",FALSE)",
            "=INDIRECT(\"1Month!A0\")",
            "=INDIRECT(\"'1Month!A1\")",
            "=INDIRECT(\"1Missing!A1\")",
        ] {
            assert_eq!(crate::evaluate(&wb, 0, CellRef::new(0, 0), formula), Value::Error(CellError::Ref), "{formula}");
        }
        assert!(gridcraft_formula::parse("=1Month!A1").is_err());
    }
}

/// Whether a formula calls SUBTOTAL or AGGREGATE: the name followed by `(`, in any case, outside
/// string literals (`""` escapes a quote), quoted sheet names (`''` escapes an apostrophe) and
/// `[...]` brackets (structured references, where `'` escapes the next character), and not the
/// tail of a longer name (`XSUBTOTAL(`).
fn calls_subtotal(formula: &str) -> bool {
    let b = formula.as_bytes();
    let mut i = 0;
    let mut prev_ident = false;
    while let Some(&ch) = b.get(i) {
        match ch {
            b'"' | b'\'' => {
                // Skip to the closing quote; a doubled quote is an escaped one.
                i += 1;
                while let Some(&c) = b.get(i) {
                    i += 1;
                    if c == ch {
                        if b.get(i) == Some(&ch) {
                            i += 1;
                        } else {
                            break;
                        }
                    }
                }
                prev_ident = false;
                continue;
            }
            b'[' => {
                let mut depth = 0usize;
                while let Some(&c) = b.get(i) {
                    i += 1;
                    match c {
                        b'\'' => i += 1,
                        b'[' => depth += 1,
                        b']' => {
                            depth = depth.saturating_sub(1);
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                prev_ident = false;
                continue;
            }
            _ => {}
        }
        if !prev_ident {
            let tail = b.get(i..).unwrap_or_default();
            for name in [&b"SUBTOTAL("[..], &b"AGGREGATE("[..]] {
                if tail.get(..name.len()).is_some_and(|t| t.eq_ignore_ascii_case(name)) {
                    return true;
                }
            }
        }
        prev_ident = ch.is_ascii_alphanumeric() || ch == b'_' || ch == b'.' || ch >= 0x80;
        i += 1;
    }
    false
}

/// Whether INDEX on an array picks a whole row or column of several values at position
/// (`row`, `col`), which the array-of-positions form answers with #CALC!.
fn index_picks_several_values(src: &Ev, row: i64, col: i64, two_args: bool) -> bool {
    let Ev::V(Value::Array(arr)) = src else { return false };
    let (row, col) = if two_args && arr.rows == 1 { (1, row) } else { (row, col) };
    if row < 0 || col < 0 || row as u64 > arr.rows as u64 || col as u64 > arr.cols as u64 {
        return false;
    }
    (row == 0 && arr.rows > 1) || (col == 0 && arr.cols > 1)
}

#[cfg(test)]
mod tests {
    use super::super::Host;
    use super::*;
    use gridcraft_model::Workbook;

    /// A sheet of blanks that counts the blocks it is asked for.
    struct Counting {
        wb: Workbook,
        cells_read: usize,
    }
    impl Host for Counting {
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
        fn range_values(&mut self, _sheet: usize, range: RangeRef) -> Vec<Value> {
            self.cells_read += range.count() as usize;
            vec![Value::Empty; range.count() as usize]
        }
    }

    fn eval(src: &str) -> (Value, usize) {
        let mut host = Counting { wb: Workbook::default(), cells_read: 0 };
        let mut ev = Evaluator::new(&mut host, 0, CellRef::new(0, 0));
        let v = ev.value(&gridcraft_formula::parser::parse(src).unwrap_or_else(|e| panic!("{e}")));
        (v, host.cells_read)
    }

    fn all_calc(v: &Value, n: usize) -> bool {
        matches!(v, Value::Array(a) if a.data.len() == n && a.data.iter().all(|x| *x == Value::Error(CellError::Calc)))
    }

    #[test]
    fn index_positions_that_pick_several_cells_are_calc_without_reading_them() {
        // Each zero row position picks the whole of A1:A50000: #CALC!, decided from the shape. It
        // used to read the 50,000 cells once per position before discarding them.
        let (v, read) = eval("=INDEX(A1:A50000,{0,0,0,0},1)");
        assert!(all_calc(&v, 4), "{v:?}");
        assert_eq!(read, 0);
        // The same for an array source: a whole column of a 3x3 array.
        let (v, _) = eval("=INDEX({1,2,3;4,5,6;7,8,9},{0,0},2)");
        assert!(all_calc(&v, 2), "{v:?}");
        // Single cells are still read.
        let (v, _) = eval("=INDEX({1,2,3;4,5,6;7,8,9},{1,3},2)");
        assert!(matches!(&v, Value::Array(a) if a.data == vec![Value::number(2.0), Value::number(8.0)]), "{v:?}");
    }
}

/// The first and last index TAKE keeps along an axis starting at `start` with `len` cells:
/// `n` > 0 keeps the first `n`, `n` < 0 the last, none keeps all. `None` when `n` is 0.
fn take_span(start: u32, len: u32, n: Option<i64>) -> Option<(u32, u32)> {
    let Some(n) = n else { return (len > 0).then(|| (start, start + len - 1)) };
    let k = u32::try_from(n.unsigned_abs()).unwrap_or(u32::MAX).min(len);
    if k == 0 {
        return None;
    }
    Some(if n > 0 { (start, start + k - 1) } else { (start + len - k, start + len - 1) })
}

/// The first and last index DROP keeps along an axis starting at `start` with `len` cells:
/// `n` > 0 drops from the start, `n` < 0 from the end, none keeps all. `None` when nothing is left.
fn drop_span(start: u32, len: u32, n: Option<i64>) -> Option<(u32, u32)> {
    let k = n.map_or(0, |n| u32::try_from(n.unsigned_abs()).unwrap_or(u32::MAX).min(len));
    let (lo, hi) = if n.is_some_and(|n| n >= 0) { (k, len) } else { (0, len - k) };
    (lo < hi).then(|| (start + lo, start + hi - 1))
}

/// The anchor of `A1#` or `Sheet1!A1#` (a spill reference to one cell, not inside a range).
fn spill_cell(e: &Expr) -> Option<&Expr> {
    match e {
        Expr::Unary(UnOp::Spill, x) if matches!(x.as_ref(), Expr::Ref(r) if matches!(r.kind, RefKind::Cell(_))) => Some(x),
        _ => None,
    }
}
