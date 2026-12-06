//! `.xls` links to other workbooks, read from the public [MS-XLS] specification: an external
//! SupBook record (2.4.271) names the linked file (a VirtualPath, 2.5.277) and its sheets; the XCT
//! (2.4.353) and CRN (2.4.65) records after it hold the cells of those sheets as last saved.
//!
//! Each link becomes the SpreadsheetML part the `.xlsx` reader keeps for it (see
//! [`crate::external_link`]), so saving as .xlsx keeps it, and formulas into it read as
//! `[n]Sheet!A1`. As in the other readers, links are kept all together or not at all (`[n]` is a
//! position). The EXTERNNAME records (2.4.105, an ExternDocName body 2.5.100) after a link are the
//! names defined in the linked workbook: formulas use them as `[n]!Name` (`[n]Sheet!Name` when
//! sheet-level) and they are kept in the link part. A link to another program (DDE or OLE, a
//! SupBook whose virtPath is `service \x03 topic` or `progId \x03 path`) has items instead
//! (EXTERNNAME with an ExternOleDdeLink 2.5.107 or ExternDdeLinkNoOper 2.5.105 body): it is kept
//! as a `ddeLink` (ECMA-376 Part 1 §18.14.4) or `oleLink` (§18.14.11) part and formulas name its
//! items as `[n]!Item`. The linked file or program is never opened or contacted.
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::Arc;

use gridcraft_core::{CellError, CellRef};
use gridcraft_model::{PreservedPart, PreservedRel, Workbook};

use super::formula::{ExternalBook, Links, decode_name, error_code};
use super::records::Cursor;
use super::{BUILTIN_NAMES, MAX_NAMES, valid_name};
use crate::external_link::{CT_XML, Cached, Kept, LinkName, MAX_CACHED_CELLS, keep, link_xml, push_cell, sheet_stand_ins};
use crate::write::{NS_REL, XML_DECL};
use crate::xml::{esc_attr, push_esc};
use crate::{IoError, ReadReport};

const NS_MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/";

/// One linked workbook as its records were read.
struct Book {
    /// Its supporting link in [`Links::books`].
    book: usize,
    /// The linked file as a relationship target, or why the link can't be kept.
    target: Result<String, String>,
    sheets: Vec<String>,
    /// Its defined names in record order (PtgNameX indexes them); `None` when one can't be used.
    names: Vec<Option<LinkName>>,
    /// Each name's definition as saved (`rgce`), index-aligned with `names`: decoded once the
    /// links are known ([`Reader::finish`]).
    defs: Vec<Vec<u8>>,
    /// Cached cells: sheet index → row → column → value.
    cache: BTreeMap<u16, BTreeMap<u16, BTreeMap<u8, Cached>>>,
    cells: usize,
    /// A link to another program (DDE or OLE) instead of a workbook.
    program: Option<Program>,
}

/// A link to another program: a DDE service and topic, or an OLE ProgID and the linked file.
struct Program {
    service: String,
    topic: String,
    /// Its items in record order (PtgNameX indexes them).
    items: Vec<Item>,
}

/// One EXTERNNAME item of a DDE or OLE link.
struct Item {
    name: String,
    flags: u16,
    /// The OLE link storage number (`lStgName`); 0 for DDE.
    storage: u32,
    /// The values saved with it: rows, columns and the values row-major.
    values: Option<(usize, usize, Vec<Cached>)>,
}

/// EXTERNNAME flag bits ([MS-XLS] 2.4.105).
const WANT_ADVISE: u16 = 0x0002;
const WANT_PICT: u16 = 0x0004;
const OLE: u16 = 0x0008;
const OLE_LINK: u16 = 0x0010;
const ICON: u16 = 0x8000;
const DDE_WARNING: &str = "links to other programs (DDE or OLE) were not read; formulas using them keep their saved values";

/// The XCT being read: its book (in [`Reader::books`]), sheet and the CRN records still to come.
struct Table {
    book: usize,
    itab: u16,
    left: u16,
}

/// Collects the external SupBook, XCT and CRN records of the workbook globals.
#[derive(Default)]
pub(super) struct Reader {
    books: Vec<Book>,
    table: Option<Table>,
    /// Whether the last SupBook read is one of [`Reader::books`].
    latest: bool,
    /// Whether the last SupBook read is an unused supporting link (path `" "`): its XCT and CRN
    /// records are placeholders with no cells to keep.
    unused: bool,
    cache_warned: bool,
    dde_warned: bool,
}

impl Reader {
    /// A SupBook that is neither this workbook nor add-in functions, after `ctab` and `cch`;
    /// `book` is its index in [`Links::books`]. Returns whether it is a same-sheet supporting
    /// link (virtPath a single U+0000): not a link to another workbook, and with no sheet names.
    pub(super) fn supbook(&mut self, c: &mut Cursor<'_, '_>, book: usize, ctab: u16, cch: u16) -> bool {
        self.table = None;
        self.latest = false;
        self.unused = false;
        let read = |c: &mut Cursor<'_, '_>| -> Result<(String, Vec<String>), IoError> {
            let high = c.u8()? & 1 != 0;
            let path = c.chars(usize::from(cch), high)?;
            if path == "\0" || path == " " || path.starts_with('\u{2}') || is_program(ctab, &path) {
                return Ok((path, vec![]));
            }
            let mut sheets = Vec::with_capacity(usize::from(ctab).min(c.remaining() / 3));
            for _ in 0..ctab {
                sheets.push(c.string()?);
            }
            Ok((path, sheets))
        };
        let (target, sheets, program) = match read(c) {
            // Same-sheet referencing: no rgst follows and nothing is linked.
            Ok((path, _)) if path == "\0" => return true,
            // An unused supporting link: no reference may use it.
            Ok((path, _)) if path == " " => {
                self.unused = true;
                return false;
            }
            // This workbook named by a path: not a link.
            Ok((path, _)) if path.starts_with('\u{2}') => return false,
            Ok((path, _)) if is_program(ctab, &path) => {
                let (service, topic) = path.split_once('\u{3}').unwrap_or_default();
                let program = Program { service: service.to_string(), topic: topic.to_string(), items: Vec::new() };
                (Ok(String::new()), vec![], Some(program))
            }
            Ok((path, sheets)) => {
                let target = virtual_path(&path);
                if target.is_empty() || target.chars().any(|ch| u32::from(ch) < 0x20) {
                    (Err("a linked file's path can't be read".to_string()), sheets, None)
                } else {
                    (Ok(target), sheets, None)
                }
            }
            Err(e) => (Err(format!("a link can't be read ({e})")), vec![], None),
        };
        self.books.push(Book { book, target, sheets, names: Vec::new(), defs: Vec::new(), cache: BTreeMap::new(), cells: 0, program });
        self.latest = true;
        false
    }

    /// EXTERNNAME after the latest SupBook: returns `false` when that SupBook isn't a linked
    /// workbook (the record is then this workbook's or an add-in's). A name that can't be used
    /// still takes its place, so later names keep their index.
    pub(super) fn extern_name(&mut self, c: &mut Cursor<'_, '_>) -> bool {
        if !self.latest {
            return false;
        }
        let Some(b) = self.books.last_mut() else { return false };
        if let Some(p) = b.program.as_mut() {
            if p.items.len() < MAX_NAMES {
                let item = program_item(c, &mut b.cells);
                b.names.push(item.as_ref().filter(|i| !i.name.is_empty()).map(|i| LinkName { name: i.name.clone(), sheet: None, refers_to: None }));
                b.defs.push(vec![]);
                // An item that can't be read keeps its place (as a nameless item, not written).
                p.items.push(item.unwrap_or(Item { name: String::new(), flags: 0, storage: 0, values: None }));
            }
            return true;
        }
        if b.names.len() < MAX_NAMES {
            let (name, def) = doc_name(c, b.sheets.len()).map_or((None, vec![]), |(n, d)| (Some(n), d));
            b.names.push(name);
            b.defs.push(def);
        }
        true
    }

    /// Any other SupBook (this workbook, add-ins): XCT records after it are not a link's.
    pub(super) fn other_supbook(&mut self) {
        self.table = None;
        self.latest = false;
        self.unused = false;
    }

    /// XCT: `ccrn` CRN records of sheet `itab` of the latest linked workbook follow.
    pub(super) fn xct(&mut self, c: &mut Cursor<'_, '_>, report: &mut ReadReport) {
        self.table = None;
        if self.unused {
            return;
        }
        let header = (|| Ok::<_, IoError>((c.u16()? as i16, c.u16()?)))();
        let Ok((ccrn, itab)) = header else {
            self.bad_cache(report);
            return;
        };
        let book = self.books.len().wrapping_sub(1);
        if !self.latest || self.books.get(book).is_none_or(|b| usize::from(itab) >= b.sheets.len()) {
            self.bad_cache(report);
            return;
        }
        self.table = Some(Table { book, itab, left: ccrn.unsigned_abs() });
    }

    /// CRN: one row of cached cells of the current XCT.
    pub(super) fn crn(&mut self, c: &mut Cursor<'_, '_>, report: &mut ReadReport) {
        if self.unused {
            return;
        }
        let Some(t) = self.table.as_mut().filter(|t| t.left > 0) else {
            self.table = None;
            self.bad_cache(report);
            return;
        };
        t.left -= 1;
        let (book, itab) = (t.book, t.itab);
        let Some(b) = self.books.get_mut(book) else { return };
        let ok = (|| -> Option<()> {
            let last = c.u8().ok()?;
            let first = c.u8().ok()?;
            let rw = c.u16().ok()?;
            if last < first {
                return None;
            }
            for col in first..=last {
                let value = ser_ar(c)?;
                if b.cells >= MAX_CACHED_CELLS {
                    return None;
                }
                b.cells += 1;
                b.cache.entry(itab).or_default().entry(rw).or_default().insert(col, value);
            }
            Some(())
        })();
        if ok.is_none() {
            self.table = None;
            self.bad_cache(report);
        }
    }

    fn bad_cache(&mut self, report: &mut ReadReport) {
        if !std::mem::replace(&mut self.cache_warned, true) {
            report.warn("some cached cells of linked workbooks could not be read and were left out");
        }
    }

    /// Keeps the links read (all or none) and lets formulas name them.
    pub(super) fn finish(mut self, links: &mut Links, wb: &mut Workbook, report: &mut ReadReport) {
        // A link to another program that Office can't hold is left out alone; formulas using it
        // keep their saved values.
        let before = self.books.len();
        self.books.retain(|b| b.program.as_ref().is_none_or(Program::fits));
        if self.books.len() < before && !std::mem::replace(&mut self.dde_warned, true) {
            report.warn(DDE_WARNING);
        }
        if let Some(why) = self.books.iter().find_map(|b| b.target.as_ref().err()) {
            report.warn(format!("links to external workbooks were dropped: {why}"));
            return;
        }
        // Formulas name the linked workbooks from here on (`keep` adds their names): the names'
        // definitions decode through them.
        for (i, b) in self.books.iter().enumerate() {
            if let Some(s) = links.books.get_mut(b.book) {
                s.external = Some(ExternalBook { number: i + 1, sheets: b.sheets.clone(), names: vec![] });
            }
        }
        let mut books = self.books;
        for (i, b) in books.iter_mut().enumerate() {
            for (name, def) in b.names.iter_mut().zip(&b.defs) {
                if let Some(n) = name.as_mut().filter(|n| n.refers_to.is_none()) {
                    n.refers_to = definition(def, links, i + 1);
                }
            }
        }
        let mut kept = Vec::with_capacity(books.len());
        for (i, b) in books.into_iter().enumerate() {
            let Ok(target) = b.target else { return };
            let n = i + 1;
            if let Some(p) = &b.program {
                let (xml, rels) = p.part_xml();
                let name = format!("xl/externalLinks/externalLink{n}.xml");
                let part =
                    PreservedPart { name: name.clone(), content_type: CT_XML.into(), data: Arc::from(xml.as_bytes()), rels, ..Default::default() };
                let rel = PreservedRel { id: format!("rIdExternalLink{n}"), rel_type: format!("{REL}externalLink"), target: name, external: false };
                kept.push(Kept { book: b.book, sheets: vec![], names: b.names, part, rel });
                continue;
            }
            let mut tables = String::new();
            for (itab, rows) in &b.cache {
                let _ = write!(tables, "<sheetData sheetId=\"{itab}\">");
                for (rw, cols) in rows {
                    let _ = write!(tables, "<row r=\"{}\">", u32::from(*rw) + 1);
                    for (col, value) in cols {
                        push_cell(&mut tables, CellRef::new(u32::from(*rw), u32::from(*col)), value);
                    }
                    tables.push_str("</row>");
                }
                tables.push_str("</sheetData>");
            }
            let sheets = sheet_stand_ins(&b.sheets);
            let xml = link_xml("rId1", &sheets, Some(&b.names), &tables);
            let name = format!("xl/externalLinks/externalLink{n}.xml");
            let path = PreservedRel { id: "rId1".into(), rel_type: format!("{REL}externalLinkPath"), target, external: true };
            let part = PreservedPart {
                name: name.clone(),
                content_type: CT_XML.into(),
                data: Arc::from(xml.as_bytes()),
                rels: vec![path],
                ..Default::default()
            };
            let rel = PreservedRel { id: format!("rIdExternalLink{n}"), rel_type: format!("{REL}externalLink"), target: name, external: false };
            kept.push(Kept { book: b.book, sheets, names: b.names, part, rel });
        }
        keep(kept, links, wb, report);
    }
}

/// Whether a SupBook names another program (DDE/OLE, `service \x03 topic`) rather than a
/// workbook: no sheets and a U+0003 separator, but not an encoded file path, which starts with
/// U+0001 and also uses U+0003 between directories ([MS-XLS] 2.5.277).
fn is_program(ctab: u16, path: &str) -> bool {
    ctab == 0 && !path.starts_with('\u{1}') && path.contains('\u{3}')
}

impl Program {
    /// OLE when an item is an OLE link (`fOleLink`, or a link storage); DDE otherwise.
    fn is_ole(&self) -> bool {
        self.items.iter().any(|i| i.flags & OLE_LINK != 0 || i.storage != 0)
    }

    /// Whether Office can hold it ([MS-OI29500] 2.1.840, 2.1.844): a DDE service of 1 to 255
    /// characters, a topic of at most 255, both together under 255 and at most one `[`..`]` pair
    /// in them; an OLE ProgID of 1 to 255 characters and a linked file (an encoded VirtualPath
    /// decoded). No control characters.
    fn fits(&self) -> bool {
        let (s, t) = (self.service.chars().count(), self.topic.chars().count());
        let clean = |x: &str| !x.chars().any(char::is_control);
        if !(1..=255).contains(&s) || !clean(&self.service) {
            return false;
        }
        if self.is_ole() {
            // The linked file, as an encoded VirtualPath spells it.
            let path = virtual_path(&self.topic);
            return !path.is_empty() && clean(&path);
        }
        if !clean(&self.topic) {
            return false;
        }
        let both = || self.service.chars().chain(self.topic.chars());
        t <= 255 && s + t < 255 && both().filter(|&c| c == '[').count() <= 1 && both().filter(|&c| c == ']').count() <= 1
    }

    /// The `externalLink` part holding it and the part's relationships (the linked file of an
    /// OLE link). Items without a name are left out, and so is an item whose name repeats an
    /// earlier item's name ignoring case: Excel matches item names ignoring case and repairs a
    /// file whose link holds two such items. The first one in record order is kept; formulas
    /// that name a later one still resolve to it.
    fn part_xml(&self) -> (String, Vec<PreservedRel>) {
        let mut xml = format!("{XML_DECL}<externalLink xmlns=\"{NS_MAIN}\" xmlns:r=\"{NS_REL}\">");
        let mut seen = std::collections::HashSet::new();
        let items = self.items.iter().filter(|i| !i.name.is_empty() && seen.insert(i.name.to_lowercase()));
        let flag = |xml: &mut String, i: &Item, bit: u16, attr: &str| {
            if i.flags & bit != 0 {
                let _ = write!(xml, " {attr}=\"1\"");
            }
        };
        if self.is_ole() {
            let target = crate::external::link_target(&virtual_path(&self.topic));
            let _ = write!(xml, "<oleLink r:id=\"rId1\" progId=\"{}\">", esc_attr(&self.service));
            let mut any = false;
            for i in items {
                xml.push_str(if any { "" } else { "<oleItems>" });
                any = true;
                let _ = write!(xml, "<oleItem name=\"{}\"", esc_attr(&i.name));
                flag(&mut xml, i, ICON, "icon");
                flag(&mut xml, i, WANT_ADVISE, "advise");
                flag(&mut xml, i, WANT_PICT, "preferPic");
                xml.push_str("/>");
            }
            xml.push_str(if any { "</oleItems></oleLink></externalLink>" } else { "</oleLink></externalLink>" });
            let rel = PreservedRel { id: "rId1".into(), rel_type: format!("{REL}oleObject"), target, external: true };
            return (xml, vec![rel]);
        }
        let _ = write!(xml, "<ddeLink ddeService=\"{}\" ddeTopic=\"{}\">", esc_attr(&self.service), esc_attr(&self.topic));
        let mut any = false;
        for i in items {
            xml.push_str(if any { "" } else { "<ddeItems>" });
            any = true;
            let _ = write!(xml, "<ddeItem name=\"{}\"", esc_attr(&i.name));
            flag(&mut xml, i, OLE, "ole");
            flag(&mut xml, i, WANT_ADVISE, "advise");
            flag(&mut xml, i, WANT_PICT, "preferPic");
            let Some((rows, cols, values)) = &i.values else {
                xml.push_str("/>");
                continue;
            };
            xml.push_str("><values");
            if (*rows, *cols) != (1, 1) {
                let _ = write!(xml, " rows=\"{rows}\" cols=\"{cols}\"");
            }
            xml.push('>');
            for v in values {
                push_dde_value(&mut xml, v);
            }
            xml.push_str("</values></ddeItem>");
        }
        xml.push_str(if any { "</ddeItems></ddeLink></externalLink>" } else { "</ddeLink></externalLink>" });
        (xml, vec![])
    }
}

/// One saved DDE value (ECMA-376 Part 1 §18.14.17 `value`): a number by default; a number that
/// is NaN or infinite is kept as the error `#NUM!`.
fn push_dde_value(xml: &mut String, v: &Cached) {
    match v {
        Cached::Blank => xml.push_str("<value t=\"nil\"/>"),
        Cached::Number(n) if n.is_finite() => {
            let _ = write!(xml, "<value><val>{n}</val></value>");
        }
        Cached::Number(_) => {
            let _ = write!(xml, "<value t=\"e\"><val>{}</val></value>", CellError::Num.as_str());
        }
        Cached::Bool(b) => {
            let _ = write!(xml, "<value t=\"b\"><val>{}</val></value>", u8::from(*b));
        }
        Cached::Error(e) => {
            let _ = write!(xml, "<value t=\"e\"><val>{}</val></value>", crate::xml::plain_error_text(*e));
        }
        Cached::Text(t) => {
            xml.push_str("<value t=\"str\"><val>");
            push_esc(xml, t);
            xml.push_str("</val></value>");
        }
    }
}

/// EXTERNNAME ([MS-XLS] 2.4.105) of a DDE or OLE link: flags, then an ExternOleDdeLink body
/// (2.5.107: `lStgName`, the item's name, and optionally its saved values as a MOper 2.5.183)
/// or, with fOle, an ExternDdeLinkNoOper body (2.5.105: four reserved bytes and the name).
/// `None` when the name can't be read; saved values that can't be read are left out. `cells`
/// counts the values kept from the link, up to [`MAX_CACHED_CELLS`].
fn program_item(c: &mut Cursor<'_, '_>, cells: &mut usize) -> Option<Item> {
    let flags = c.u16().ok()?;
    let storage = c.u32().ok()?;
    let name = c.short_string().ok()?;
    if flags & OLE != 0 {
        return Some(Item { name, flags, storage: 0, values: None });
    }
    let values = (c.remaining() > 0)
        .then(|| {
            let cols = usize::from(c.u8().ok()?) + 1;
            let rows = usize::from(c.u16().ok()?) + 1;
            let count = rows.checked_mul(cols)?;
            // Every value takes at least three bytes.
            if count > c.remaining() / 3 || cells.saturating_add(count) > MAX_CACHED_CELLS {
                return None;
            }
            let mut values = Vec::with_capacity(count);
            for _ in 0..count {
                values.push(ser_ar(c)?);
            }
            *cells += count;
            Some((rows, cols, values))
        })
        .flatten();
    Some(Item { name, flags, storage, values })
}

/// EXTERNNAME ([MS-XLS] 2.4.105) with an ExternDocName body (2.5.100): flags, `ixals` (0 for a
/// workbook-level name, else 1 + the index of its sheet among the link's `sheets`), two reserved
/// bytes, the name, then its definition (`cce` and tokens). `None` when the name is empty,
/// truncated, not a legal name, or scoped to a sheet the link doesn't have.
fn doc_name(c: &mut Cursor<'_, '_>, sheets: usize) -> Option<(LinkName, Vec<u8>)> {
    let flags = c.u16().ok()?;
    let ixals = usize::from(c.u16().ok()?);
    c.skip(2).ok()?;
    let raw = c.short_string().ok()?;
    let name = match raw.chars().next().map(u32::from) {
        // fBuiltIn: a one-character code for a built-in name.
        Some(code) if flags & 1 != 0 && raw.chars().count() == 1 && code <= 0x0D => {
            format!("_xlnm.{}", BUILTIN_NAMES.get(usize::try_from(code).ok()?)?)
        }
        _ => raw,
    };
    if !valid_name(&name) {
        return None;
    }
    let sheet = match ixals.checked_sub(1) {
        Some(s) if s >= sheets => return None,
        s => s,
    };
    // A missing or truncated definition leaves the name without one. One PtgErr (`=#REF!`) is
    // read here; references into the linked workbook once its sheets are known (`definition`).
    let def = (|| {
        let cce = usize::from(c.u16().ok()?);
        c.bytes(cce).ok()
    })()
    .unwrap_or_default();
    let refers_to = match def.as_slice() {
        [0x1C, code] => error_code(*code).map(|e| e.as_str().to_string()),
        _ => None,
    };
    Some((LinkName { name, sheet, refers_to }, def))
}

/// The definition `rgce` of a name of linked workbook `number`, in that workbook's own terms
/// (`Costs!$A$1:$B$9`): its references (PtgRef3d, PtgArea3d) name the link's sheets through
/// EXTERNSHEET. `None` when it is empty, can't be decoded, or reads anything but that workbook.
fn definition(rgce: &[u8], links: &Links, number: usize) -> Option<String> {
    use gridcraft_formula::{Expr, SheetSel};
    if rgce.is_empty() {
        return None;
    }
    let expr = decode_name(rgce, &[], links, None, None).ok()?;
    let prefix = format!("[{number}]");
    let own = |s: &mut String| match s.strip_prefix(&prefix) {
        Some(rest) if !rest.is_empty() => {
            *s = rest.to_string();
            true
        }
        _ => false,
    };
    let mut foreign = false;
    let expr = expr.map(&mut |e| match e {
        Expr::Ref(mut r) => {
            foreign |= match &mut r.sheet {
                SheetSel::Named(a) | SheetSel::Span(a, _) => !own(a),
                SheetSel::Current | SheetSel::Bang => true,
            };
            Expr::Ref(r)
        }
        Expr::Name(n) => {
            foreign = true;
            Expr::Name(n)
        }
        other => other,
    });
    (!foreign).then(|| gridcraft_formula::print(&expr))
}

/// SerAr ([MS-XLS] 2.5.192): one cached value; `None` when truncated or of an unknown type.
fn ser_ar(c: &mut Cursor<'_, '_>) -> Option<Cached> {
    Some(match c.u8().ok()? {
        0x00 => {
            c.skip(8).ok()?;
            Cached::Blank
        }
        0x01 => Cached::Number(c.f64().ok()?),
        0x02 => Cached::Text(c.string().ok()?),
        0x04 => {
            let b = c.u8().ok()? != 0;
            c.skip(7).ok()?;
            Cached::Bool(b)
        }
        0x10 => {
            let e = error_code(c.u8().ok()?)?;
            c.skip(7).ok()?;
            Cached::Error(e)
        }
        _ => return None,
    })
}

/// VirtualPath ([MS-XLS] 2.5.277) as a file path: an encoded path (starting with 0x01) spells
/// drives, separators and parent folders with control characters; any other is the path as is.
fn virtual_path(raw: &str) -> String {
    let Some(rest) = raw.strip_prefix('\u{1}') else { return raw.to_string() };
    let mut out = String::with_capacity(rest.len() + 4);
    let sep = |out: &mut String| {
        if !out.ends_with('\\') {
            out.push('\\');
        }
    };
    let mut chars = rest.chars();
    while let Some(ch) = chars.next() {
        match ch {
            // A volume: a drive letter, or `@` for a UNC path whose server and share follow.
            '\u{1}' => match chars.next() {
                Some('@') => out.push_str(r"\\"),
                Some(drive) => {
                    out.push(drive);
                    out.push_str(":\\");
                }
                None => {}
            },
            // The root of the current drive, and a folder separator.
            '\u{2}' | '\u{3}' => sep(&mut out),
            '\u{4}' => out.push_str(r"..\"),
            // A UNC volume: its length, then its characters.
            '\u{5}' => {
                let n = chars.next().map_or(0, u32::from);
                out.push_str(r"\\");
                for _ in 0..n {
                    match chars.next() {
                        Some(v) => out.push(v),
                        None => break,
                    }
                }
            }
            // The startup, alternate startup and library folders.
            '\u{6}' | '\u{7}' | '\u{8}' => {}
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use gridcraft_core::CellRef;

    use super::{Reader, push_dde_value, virtual_path};
    use crate::external_link::Cached;
    use gridcraft_core::CellError;

    #[test]
    fn a_dde_value_excel_refuses_as_plain_text_is_saved_as_value() {
        let mut xml = String::new();
        push_dde_value(&mut xml, &Cached::Error(CellError::Connect));
        push_dde_value(&mut xml, &Cached::Error(CellError::Div0));
        assert!(!xml.contains("#CONNECT!") && xml.contains("<val>#VALUE!</val>"), "{xml}");
        assert!(xml.contains("<val>#DIV/0!</val>"), "{xml}");
    }
    use crate::ReadReport;
    use crate::xls::formula::{Links, Mode, SupBook, Xti, decode};
    use crate::xls::records::Cursor;

    /// Reads one SupBook body (after `ctab` and `cch`) and keeps what can be kept.
    fn finish(ctab: u16, path: &str, rest: &[u8]) -> (Links, gridcraft_model::Workbook, ReadReport) {
        let body = [&[0u8][..], path.as_bytes(), rest].concat();
        let parts = [&body[..]];
        let (mut links, mut wb, mut report, mut r) = (Links::default(), gridcraft_model::Workbook::new(), ReadReport::default(), Reader::default());
        links.books.push(SupBook::default());
        r.supbook(&mut Cursor::new(&parts), 0, ctab, path.len() as u16);
        r.finish(&mut links, &mut wb, &mut report);
        (links, wb, report)
    }

    #[test]
    fn dde_links_office_cant_hold_are_skipped_with_one_warning() {
        let (links, wb, report) = finish(0, "\u{3}topic", &[]);
        assert!(links.books[0].external.is_none() && wb.preserved.is_none());
        assert!(report.warnings.iter().any(|w| w.contains("DDE")), "{:?}", report.warnings);
        let (links, wb, report) = finish(0, "Server\u{3}[a]b[c]", &[]);
        assert!(links.books[0].external.is_none() && wb.preserved.is_none());
        assert!(report.warnings.iter().any(|w| w.contains("DDE")), "{:?}", report.warnings);
        let (links, wb, report) = finish(0, "Server\u{3}topic", &[]);
        assert!(links.books[0].external.is_some() && wb.preserved.is_some());
        assert!(!report.warnings.iter().any(|w| w.contains("DDE")), "{:?}", report.warnings);
    }

    #[test]
    fn a_path_with_control_characters_drops_the_links() {
        let (links, wb, report) = finish(1, "a\u{9}b.xls", &[1, 0, 0, b'S']);
        assert!(links.books[0].external.is_none() && wb.preserved.is_none());
        assert!(report.warnings.iter().any(|w| w.contains("were dropped")), "{:?}", report.warnings);
        let (links, wb, _) = finish(1, "ab.xls", &[1, 0, 0, b'S']);
        assert_eq!(links.books[0].external.as_ref().map(|e| (e.number, e.sheets.clone())), Some((1, vec!["S".to_string()])));
        assert!(wb.preserved.is_some());
    }

    /// EXTERNNAME body: flags, ixals, reserved, an 8-bit name, `cce` and tokens.
    fn doc_name_record(flags: u16, ixals: u16, name: &[u8], rgce: &[u8]) -> Vec<u8> {
        let head = [flags.to_le_bytes(), ixals.to_le_bytes(), [0, 0]].concat();
        [&head[..], &[name.len() as u8, 0], name, &(rgce.len() as u16).to_le_bytes(), rgce].concat()
    }

    #[test]
    fn names_of_a_linked_workbook_decode_through_ptg_name_x() {
        let body = [&[0u8][..], b"b.xls", &[1, 0, 0, b'S']].concat();
        let (mut links, mut wb, mut report, mut r) = (Links::default(), gridcraft_model::Workbook::new(), ReadReport::default(), Reader::default());
        links.books.push(SupBook { internal: true, ..SupBook::default() });
        links.books.push(SupBook::default());
        r.supbook(&mut Cursor::new(&[&body[..]]), 1, 1, 5);
        for rec in [
            doc_name_record(0, 0, b"Rate", &[0x1C, 0x17]),
            doc_name_record(0, 1, b"Limit", &[]),
            doc_name_record(1, 0, &[6], &[]),
            doc_name_record(0, 2, b"Past", &[]),
            doc_name_record(0, 0, b"A1", &[]),
        ] {
            assert!(r.extern_name(&mut Cursor::new(&[&rec[..]])));
        }
        r.finish(&mut links, &mut wb, &mut report);
        links.xti.push(Xti { book: 1, first: -2, last: -2 });
        let text = |rgce: &[u8]| decode(rgce, &[], CellRef::new(0, 0), Mode::Cell, &links).map(|e| gridcraft_formula::print(&e));
        let namex = |i: u32| [&[0x39u8][..], &0u16.to_le_bytes(), &i.to_le_bytes()].concat();
        // SUM through PtgFuncVar.
        assert_eq!(text(&[&namex(1)[..], &[0x22, 1, 4, 0]].concat()).ok().as_deref(), Some("SUM([1]!Rate)"));
        assert_eq!(text(&namex(2)).ok().as_deref(), Some("[1]S!Limit"));
        assert_eq!(text(&namex(3)).ok().as_deref(), Some("[1]!_xlnm.Print_Area"));
        // Scoped past the sheet list, not a legal name, past the end: refused.
        assert!(text(&namex(4)).is_err() && text(&namex(5)).is_err() && text(&namex(6)).is_err());
        let xml = std::str::from_utf8(&wb.preserved.as_ref().unwrap().parts[0].data).unwrap().to_string();
        assert!(xml.contains(r#"<definedNames><definedName name="Rate" refersTo="=#REF!"/><definedName name="Limit" sheetId="0"/><definedName name="_xlnm.Print_Area"/></definedNames>"#), "{xml}");
    }

    #[test]
    fn an_ole_link_to_an_encoded_path_targets_the_decoded_file() {
        let path = "Word.Document.8\u{3}\u{1}\u{1}C\u{3}docs\u{3}memo.doc";
        let body = [&[0u8][..], path.as_bytes()].concat();
        let (mut links, mut wb, mut report, mut r) = (Links::default(), gridcraft_model::Workbook::new(), ReadReport::default(), Reader::default());
        links.books.push(SupBook::default());
        r.supbook(&mut Cursor::new(&[&body[..]]), 0, 0, path.len() as u16);
        // fOleLink, lStgName 1, `!OLE_LINK1`.
        let item = [&0x0010u16.to_le_bytes()[..], &1u32.to_le_bytes(), &[10, 0], b"!OLE_LINK1"].concat();
        assert!(r.extern_name(&mut Cursor::new(&[&item[..]])));
        r.finish(&mut links, &mut wb, &mut report);
        let part = &wb.preserved.as_ref().unwrap().parts[0];
        assert!(std::str::from_utf8(&part.data).unwrap().contains("<oleLink"));
        let target = &part.rels[0].target;
        assert!(target.starts_with("file:///C:") && target.ends_with("memo.doc") && !target.chars().any(char::is_control), "{target}");
    }

    #[test]
    fn virtual_paths_decode() {
        assert_eq!(virtual_path("other.xls"), "other.xls");
        assert_eq!(virtual_path("\u{1}\u{1}C\u{3}data\u{3}a.xls"), r"C:\data\a.xls");
        assert_eq!(virtual_path("\u{1}\u{1}@srv\u{3}share\u{3}a.xls"), r"\\srv\share\a.xls");
        assert_eq!(virtual_path("\u{1}\u{2}top\u{3}a.xls"), r"\top\a.xls");
        assert_eq!(virtual_path("\u{1}\u{4}\u{4}a.xls"), r"..\..\a.xls");
        assert_eq!(virtual_path("\u{1}\u{5}\u{3}srv\u{3}a.xls"), r"\\srv\a.xls");
        assert_eq!(virtual_path("\u{1}\u{6}a.xls"), "a.xls");
        // Truncated markers never panic.
        assert_eq!(virtual_path("\u{1}\u{1}"), "");
        assert_eq!(virtual_path("\u{1}\u{5}\u{9}ab"), r"\\ab");
    }
}
