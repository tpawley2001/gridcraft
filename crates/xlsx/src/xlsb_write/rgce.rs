//! The formula encoder of the .xlsb writer: an expression to [MS-XLSB] 2.5.97 `Rgce` tokens and
//! the `RgbExtra` data their array constants keep, the inverse of the decoder the reader uses
//! (`xls::formula`). Anything without an encoding here (structured references, spill and trim
//! operators, LET and LAMBDA, functions known neither by number nor as `_xlfn.` names, references
//! into other workbooks) is refused as a whole, and the caller keeps the cell's value instead.

use gridcraft_core::CellError;
use gridcraft_formula::{Anchor, BinOp, Expr, RefKind, Reference, SheetSel, UnOp};

use super::Buf;

/// Token bytes Excel and the reader accept in one formula.
pub(super) const MAX_RGCE: usize = 16_384;
/// Array constant bytes at most, so a formula record stays well inside its size field.
const MAX_RGCB: usize = 1 << 20;
/// Expression nesting the reader decodes.
const MAX_DEPTH: usize = 256;
/// Arguments a `PtgFuncVar` counts (seven bits).
const MAX_ARGS: usize = 127;
/// Last row and column of the grid in a `RgceLoc`.
const LAST_ROW: u32 = 0xF_FFFF;
const LAST_COL: u32 = 0x3FFF;

/// Functions that return references, called in a reference context with reference class.
const REF_FUNCTIONS: &[&str] = &["CHOOSE", "IF", "INDEX", "INDIRECT", "OFFSET"];

/// The operand class a token is written with ([MS-XLSB] 2.5.97.88): what its consumer expects.
#[derive(Clone, Copy, PartialEq)]
enum Class {
    Ref,
    Value,
    Array,
}

impl Class {
    fn bits(self) -> u8 {
        match self {
            Class::Ref => 0x20,
            Class::Value => 0x40,
            Class::Array => 0x60,
        }
    }
    /// The class of an operator's operands.
    fn operand(self) -> Class {
        if self == Class::Array { Class::Array } else { Class::Value }
    }
}

/// The workbook tables formulas refer to: the sheets, the defined names (`PtgName` indices), the
/// names of newer functions called through `PtgFuncVar` 255, and the `ExternSheet` entries 3-D
/// references go through.
#[derive(Default)]
pub(super) struct Tables {
    pub sheets: Vec<String>,
    /// The workbook's defined names written, in record order: name and scope sheet.
    pub user: Vec<(String, Option<usize>)>,
    /// `_xlfn.` names of the newer functions called, written after the user's names.
    pub future: Vec<String>,
    /// `XTI` first and last sheet, through the workbook's own supporting link.
    pub xti: Vec<(u32, u32)>,
}

impl Tables {
    fn sheet(&self, name: &str) -> Option<usize> {
        let folded = name.to_lowercase();
        self.sheets.iter().position(|s| s.to_lowercase() == folded)
    }

    fn xti(&mut self, first: usize, last: usize) -> Option<u16> {
        let key = (u32::try_from(first).ok()?, u32::try_from(last).ok()?);
        let i = match self.xti.iter().position(|x| *x == key) {
            Some(i) => i,
            None => {
                self.xti.push(key);
                self.xti.len() - 1
            }
        };
        u16::try_from(i).ok()
    }

    /// The 1-based `PtgName` index of a newer function's `_xlfn.` name.
    fn future(&mut self, name: &str) -> Option<u32> {
        let i = match self.future.iter().position(|n| n == name) {
            Some(i) => i,
            None => {
                self.future.push(name.to_string());
                self.future.len() - 1
            }
        };
        u32::try_from(self.user.len().checked_add(i)?.checked_add(1)?).ok()
    }

    /// The 1-based `PtgName` index of the defined name `name` as a formula at `site` names it.
    fn name(&self, name: &str, site: Site) -> Option<u32> {
        let same = |n: &str| n.to_lowercase() == name.to_lowercase();
        let (sheet, bare) = match name.rsplit_once('!') {
            Some((sheet, bare)) => (Some(self.sheet(&unquote(sheet))?), bare),
            None => (None, name),
        };
        let bare_same = |n: &str| n.to_lowercase() == bare.to_lowercase();
        let slot = match sheet {
            Some(s) => self.user.iter().position(|(n, sc)| bare_same(n) && *sc == Some(s)),
            None => site
                .sheet
                .and_then(|s| self.user.iter().position(|(n, sc)| same(n) && *sc == Some(s)))
                .or_else(|| self.user.iter().position(|(n, sc)| same(n) && sc.is_none())),
        }?;
        u32::try_from(slot.checked_add(1)?).ok()
    }
}

/// A sheet name as a formula quotes it (`'My Sheet'`), unquoted.
fn unquote(s: &str) -> String {
    match s.strip_prefix('\'').and_then(|r| r.strip_suffix('\'')) {
        Some(inner) => inner.replace("''", "'"),
        None => s.to_string(),
    }
}

/// Where a formula lives: a cell of `sheet` (an array formula's anchor when `array`), or a
/// defined name scoped to `sheet` (`None`: the workbook).
#[derive(Clone, Copy)]
pub(super) struct Site {
    pub sheet: Option<usize>,
    pub name: bool,
    pub array: bool,
}

/// A formula's tokens (`rgce`) and the extra data of its array constants (`rgcb`).
#[derive(Default)]
pub(super) struct Encoded {
    pub rgce: Vec<u8>,
    pub rgcb: Vec<u8>,
}

impl Encoded {
    /// `CellParsedFormula` / `NameParsedFormula` / `ArrayParsedFormula`: cce, rgce, cb, rgcb.
    pub(super) fn put(&self, b: &mut Buf) {
        b.u32(self.rgce.len() as u32);
        b.bytes(&self.rgce);
        b.u32(self.rgcb.len() as u32);
        b.bytes(&self.rgcb);
    }
}

/// Encodes `e` at `site`, or `None` when it can't be written; nothing is added to `tables` then.
pub(super) fn encode(e: &Expr, site: Site, tables: &mut Tables) -> Option<Encoded> {
    let (future, xti) = (tables.future.len(), tables.xti.len());
    let top = if site.array {
        Class::Array
    } else if site.name {
        Class::Ref
    } else {
        Class::Value
    };
    let mut enc = Enc { out: Encoded::default(), site, tables };
    let ok = enc.expr(e, top, 0).is_some();
    let out = enc.out;
    if ok && !out.rgce.is_empty() && out.rgce.len() <= MAX_RGCE && out.rgcb.len() <= MAX_RGCB {
        return Some(out);
    }
    tables.future.truncate(future);
    tables.xti.truncate(xti);
    None
}

struct Enc<'a> {
    out: Encoded,
    site: Site,
    tables: &'a mut Tables,
}

impl Enc<'_> {
    fn push(&mut self, bytes: &[u8]) -> Option<()> {
        self.out.rgce.extend_from_slice(bytes);
        (self.out.rgce.len() <= MAX_RGCE).then_some(())
    }

    fn expr(&mut self, e: &Expr, cls: Class, depth: usize) -> Option<()> {
        if depth > MAX_DEPTH {
            return None;
        }
        match e {
            Expr::Number(n) => self.number(*n),
            Expr::Text(s) => {
                let units = text_units(s)?;
                let mut t = vec![0x17];
                t.extend_from_slice(&(units.len() as u16).to_le_bytes());
                units.iter().for_each(|u| t.extend_from_slice(&u.to_le_bytes()));
                self.push(&t)
            }
            Expr::Bool(b) => self.push(&[0x1D, u8::from(*b)]),
            Expr::Error(e) => self.push(&[0x1C, error_code(*e)?]),
            Expr::Missing => self.push(&[0x16]),
            Expr::Array(rows) => self.array(rows, cls),
            Expr::Ref(r) => self.reference(r, cls),
            Expr::Name(n) => {
                let index = self.tables.name(n, self.site)?;
                let mut t = vec![0x03 | cls.bits()];
                t.extend_from_slice(&index.to_le_bytes());
                self.push(&t)
            }
            // Every formula is written without dynamic-array metadata, so Excel evaluates it with
            // implicit intersection: an `@` is that evaluation and needs no token.
            Expr::Unary(UnOp::At, x) => self.expr(x, cls, depth + 1),
            Expr::Unary(op, x) => {
                let ptg = match op {
                    UnOp::Plus => 0x12,
                    UnOp::Neg => 0x13,
                    UnOp::Percent => 0x14,
                    _ => return None,
                };
                self.expr(x, cls.operand(), depth + 1)?;
                self.push(&[ptg])
            }
            Expr::Binary(..) => self.binary(e, cls, depth),
            Expr::Paren(x) => {
                self.expr(x, cls, depth + 1)?;
                self.push(&[0x15])
            }
            Expr::Call(name, args) => self.call(name, args, cls, depth),
            Expr::SheetRefError(sel) => {
                let ixti = self.sheets(sel)?;
                let mut t = vec![0x1C | cls.bits()];
                t.extend_from_slice(&ixti.to_le_bytes());
                t.extend_from_slice(&[0; 6]);
                self.push(&t)
            }
            Expr::Struct(_) | Expr::Invoke(..) | Expr::LinkedRefError(_) => None,
        }
    }

    fn number(&mut self, n: f64) -> Option<()> {
        if !n.is_finite() {
            return None;
        }
        if n.fract() == 0.0 && (0.0..=65535.0).contains(&n) && !(n == 0.0 && n.is_sign_negative()) {
            let mut t = vec![0x1E];
            t.extend_from_slice(&(n as u16).to_le_bytes());
            return self.push(&t);
        }
        let mut t = vec![0x1F];
        t.extend_from_slice(&n.to_le_bytes());
        self.push(&t)
    }

    /// An operator chain: its left spine is walked in a loop, not one recursion per operand.
    fn binary(&mut self, e: &Expr, cls: Class, depth: usize) -> Option<()> {
        let operand = |op: BinOp| if matches!(op, BinOp::Range | BinOp::Union | BinOp::Intersect) { Class::Ref } else { cls.operand() };
        let mut spine = Vec::new();
        let mut node = e;
        while let Expr::Binary(op, a, b) = node {
            spine.push((*op, b.as_ref()));
            node = a;
            if spine.len() > MAX_RGCE {
                return None;
            }
        }
        let (innermost, _) = *spine.last()?;
        self.expr(node, operand(innermost), depth + 1)?;
        for (op, b) in spine.into_iter().rev() {
            self.expr(b, operand(op), depth + 1)?;
            self.push(&[op_token(op)])?;
        }
        Some(())
    }

    fn call(&mut self, name: &str, args: &[Expr], cls: Class, depth: usize) -> Option<()> {
        if name == "LET" || name == "LAMBDA" || args.len() > MAX_ARGS {
            return None;
        }
        let fcls = if cls == Class::Ref && REF_FUNCTIONS.contains(&name) {
            Class::Ref
        } else if cls == Class::Array {
            Class::Array
        } else {
            Class::Value
        };
        let arg = if cls == Class::Array { Class::Array } else { Class::Ref };
        if let Some((tab, fixed)) = crate::xls::formula::function_number(name) {
            for a in args {
                self.expr(a, arg, depth + 1)?;
            }
            let tab = tab.to_le_bytes();
            return match usize::try_from(fixed) {
                Ok(n) if n == args.len() => self.push(&[0x01 | fcls.bits(), tab[0], tab[1]]),
                Ok(_) => None,
                Err(_) => self.push(&[0x02 | fcls.bits(), args.len() as u8, tab[0], tab[1]]),
            };
        }
        // A function newer than the Ftab: its `_xlfn.` name, the arguments, then PtgFuncVar 255.
        let file = crate::tables::file_function_name(name)?;
        if !file.strip_prefix("_xlfn.").is_some_and(|rest| !rest.starts_with("_xl")) || args.len() >= MAX_ARGS {
            return None;
        }
        let index = self.tables.future(&file)?;
        let mut t = vec![0x23];
        t.extend_from_slice(&index.to_le_bytes());
        self.push(&t)?;
        for a in args {
            self.expr(a, arg, depth + 1)?;
        }
        self.push(&[0x02 | fcls.bits(), (args.len() + 1) as u8, 0xFF, 0x00])
    }

    /// The `XTI` of a sheet or a span of sheets of this workbook.
    fn sheets(&mut self, sel: &SheetSel) -> Option<u16> {
        let (first, last) = match sel {
            SheetSel::Named(s) => {
                let i = self.tables.sheet(s)?;
                (i, i)
            }
            SheetSel::Span(a, b) => (self.tables.sheet(a)?, self.tables.sheet(b)?),
            SheetSel::Current | SheetSel::Bang => return None,
        };
        self.tables.xti(first, last)
    }

    fn reference(&mut self, r: &Reference, cls: Class) -> Option<()> {
        let ixti = match &r.sheet {
            // A name's reference without a sheet is on the name's own sheet; a workbook-level
            // name has none, so it can't hold one.
            SheetSel::Current if self.site.name => {
                let s = self.site.sheet?;
                Some(self.tables.xti(s, s)?)
            }
            SheetSel::Current => None,
            sel => Some(self.sheets(sel)?),
        };
        let (area, a, b) = match &r.kind {
            RefKind::Cell(a) => (false, *a, *a),
            RefKind::Range(a, b) => (true, *a, *b),
            RefKind::Rows(r0, abs0, r1, abs1) => {
                (true, Anchor { row: *r0, col: 0, row_abs: *abs0, col_abs: true }, Anchor { row: *r1, col: LAST_COL, row_abs: *abs1, col_abs: true })
            }
            RefKind::Cols(c0, abs0, c1, abs1) => {
                (true, Anchor { row: 0, col: *c0, row_abs: true, col_abs: *abs0 }, Anchor { row: LAST_ROW, col: *c1, row_abs: true, col_abs: *abs1 })
            }
        };
        let base = match (area, ixti.is_some()) {
            (false, false) => 0x04,
            (true, false) => 0x05,
            (false, true) => 0x1A,
            (true, true) => 0x1B,
        };
        let mut t = vec![base | cls.bits()];
        if let Some(ixti) = ixti {
            t.extend_from_slice(&ixti.to_le_bytes());
        }
        if area {
            t.extend_from_slice(&row(a)?.to_le_bytes());
            t.extend_from_slice(&row(b)?.to_le_bytes());
            t.extend_from_slice(&col(a)?.to_le_bytes());
            t.extend_from_slice(&col(b)?.to_le_bytes());
        } else {
            t.extend_from_slice(&row(a)?.to_le_bytes());
            t.extend_from_slice(&col(a)?.to_le_bytes());
        }
        self.push(&t)
    }

    /// `PtgArray` and its `PtgExtraArray` ([MS-XLSB] 2.5.97.41, 2.5.97.93): rows, columns, then
    /// each value in row-major order.
    fn array(&mut self, rows: &[Vec<Expr>], cls: Class) -> Option<()> {
        let cols = rows.first()?.len();
        if cols == 0 || rows.iter().any(|r| r.len() != cols) {
            return None;
        }
        let mut x = Vec::new();
        x.extend_from_slice(&u32::try_from(rows.len()).ok()?.to_le_bytes());
        x.extend_from_slice(&u32::try_from(cols).ok()?.to_le_bytes());
        for v in rows.iter().flatten() {
            match v {
                Expr::Number(n) if n.is_finite() => {
                    x.push(0x00);
                    x.extend_from_slice(&n.to_le_bytes());
                }
                Expr::Unary(UnOp::Neg, n) if matches!(n.as_ref(), Expr::Number(n) if n.is_finite()) => {
                    let Expr::Number(n) = n.as_ref() else { return None };
                    x.push(0x00);
                    x.extend_from_slice(&(-n).to_le_bytes());
                }
                Expr::Text(s) => {
                    let units = text_units(s)?;
                    x.push(0x01);
                    x.extend_from_slice(&(units.len() as u16).to_le_bytes());
                    units.iter().for_each(|u| x.extend_from_slice(&u.to_le_bytes()));
                }
                Expr::Bool(b) => x.extend_from_slice(&[0x02, u8::from(*b)]),
                Expr::Error(e) => x.extend_from_slice(&[0x04, error_code(*e)?, 0, 0, 0]),
                _ => return None,
            }
            if x.len() > MAX_RGCB {
                return None;
            }
        }
        self.out.rgcb.extend_from_slice(&x);
        let class = if cls == Class::Value { Class::Value } else { Class::Array };
        let mut t = vec![class.bits()];
        t.extend_from_slice(&[0; 14]);
        self.push(&t)
    }
}

fn op_token(op: BinOp) -> u8 {
    match op {
        BinOp::Add => 0x03,
        BinOp::Sub => 0x04,
        BinOp::Mul => 0x05,
        BinOp::Div => 0x06,
        BinOp::Pow => 0x07,
        BinOp::Concat => 0x08,
        BinOp::Lt => 0x09,
        BinOp::Le => 0x0A,
        BinOp::Eq => 0x0B,
        BinOp::Ge => 0x0C,
        BinOp::Gt => 0x0D,
        BinOp::Ne => 0x0E,
        BinOp::Intersect => 0x0F,
        BinOp::Union => 0x10,
        BinOp::Range => 0x11,
    }
}

fn row(a: Anchor) -> Option<u32> {
    (a.row <= LAST_ROW).then_some(a.row)
}

/// A `ColRelShort` ([MS-XLSB] 2.5.97.13): the column and its relative flags.
fn col(a: Anchor) -> Option<u16> {
    if a.col > LAST_COL {
        return None;
    }
    let mut v = a.col as u16;
    if !a.col_abs {
        v |= 0x4000;
    }
    if !a.row_abs {
        v |= 0x8000;
    }
    Some(v)
}

/// A string constant's UTF-16 code units: at most 255, as in a cell formula.
fn text_units(s: &str) -> Option<Vec<u16>> {
    let units: Vec<u16> = s.encode_utf16().collect();
    (units.len() <= 255).then_some(units)
}

/// [MS-XLSB] 2.5.97.2 BErr; the errors with no code have none in a formula.
pub(super) fn error_code(e: CellError) -> Option<u8> {
    Some(match e {
        CellError::Null => 0x00,
        CellError::Div0 => 0x07,
        CellError::Value => 0x0F,
        CellError::Ref => 0x17,
        CellError::Name => 0x1D,
        CellError::Num => 0x24,
        CellError::NA => 0x2A,
        CellError::GettingData => 0x2B,
        _ => return None,
    })
}
