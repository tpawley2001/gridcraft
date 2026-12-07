//! Writing a workbook as an Excel Binary Workbook (`.xlsb`, [MS-XLSB]): an OPC package (ECMA-376
//! Part 2) whose workbook, worksheet, styles and shared-string parts are BIFF12 record streams
//! ([MS-XLSB] 2.1.4: a record type and size, each a variable-length integer of 7-bit groups, then
//! the data). It writes values, formulas (see [`rgce`]), styles, defined names, sheet layout and
//! print setup; what it does not write yet is listed by [`losses`] and left out.

mod rgce;
mod styles;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::sync::Arc;

use gridcraft_core::{CellError, CellRef, MAX_COLS, MAX_ROWS, RangeRef, Value};
use gridcraft_formula::quote_sheet;
use gridcraft_model::{Cell, LineInfo, Orientation, PageOrder, Sheet, SheetViewMode, Visibility, Workbook};

use crate::IoError;
use crate::tables::{paper_id, px_to_col_width, px_to_pt};
use rgce::{Encoded, Site, Tables};

const CT_MAIN: &str = "application/vnd.ms-excel.sheet.binary.macroEnabled.main";
const CT_WORKSHEET: &str = "application/vnd.ms-excel.worksheet";
const CT_STYLES: &str = "application/vnd.ms-excel.styles";
const CT_STRINGS: &str = "application/vnd.ms-excel.sharedStrings";
const CT_METADATA: &str = "application/vnd.ms-excel.sheetMetadata";
const CT_THEME: &str = "application/vnd.openxmlformats-officedocument.theme+xml";

// Record types ([MS-XLSB] 2.3), as the reader names them.
const ROW_HDR: u16 = 0;
const CELL_BLANK: u16 = 1;
const CELL_RK: u16 = 2;
const CELL_ERROR: u16 = 3;
const CELL_BOOL: u16 = 4;
const CELL_REAL: u16 = 5;
const CELL_ISST: u16 = 7;
const FMLA_STRING: u16 = 8;
const FMLA_NUM: u16 = 9;
const FMLA_BOOL: u16 = 10;
const FMLA_ERROR: u16 = 11;
const SST_ITEM: u16 = 19;
const CELL_META: u16 = 49;
const NAME: u16 = 39;
const COL_INFO: u16 = 60;
const FILE_VERSION: u16 = 128;
const BEGIN_SHEET: u16 = 129;
const END_SHEET: u16 = 130;
const BEGIN_BOOK: u16 = 131;
const END_BOOK: u16 = 132;
const BEGIN_WS_VIEWS: u16 = 133;
const END_WS_VIEWS: u16 = 134;
const BEGIN_BOOK_VIEWS: u16 = 135;
const END_BOOK_VIEWS: u16 = 136;
const BEGIN_WS_VIEW: u16 = 137;
const END_WS_VIEW: u16 = 138;
const BEGIN_BUNDLE_SHS: u16 = 143;
const END_BUNDLE_SHS: u16 = 144;
const BEGIN_SHEET_DATA: u16 = 145;
const END_SHEET_DATA: u16 = 146;
const WS_PROP: u16 = 147;
const WS_DIM: u16 = 148;
const PANE: u16 = 151;
const SEL: u16 = 152;
const WB_PROP: u16 = 153;
const BUNDLE_SH: u16 = 156;
const CALC_PROP: u16 = 157;
const BOOK_VIEW: u16 = 158;
const BEGIN_SST: u16 = 159;
const END_SST: u16 = 160;
const MERGE_CELL: u16 = 176;
const BEGIN_MERGE_CELLS: u16 = 177;
const END_MERGE_CELLS: u16 = 178;
const BEGIN_EXTERNALS: u16 = 353;
const END_EXTERNALS: u16 = 354;
const SUP_SELF: u16 = 357;
const EXTERN_SHEET: u16 = 362;
const BEGIN_COL_INFOS: u16 = 390;
const END_COL_INFOS: u16 = 391;
const BEGIN_RW_BRK: u16 = 392;
const END_RW_BRK: u16 = 393;
const BEGIN_COL_BRK: u16 = 394;
const END_COL_BRK: u16 = 395;
const BRK: u16 = 396;
const ARR_FMLA: u16 = 426;
const MARGINS: u16 = 476;
const PRINT_OPTIONS: u16 = 477;
const PAGE_SETUP: u16 = 478;
const BEGIN_HEADER_FOOTER: u16 = 479;
const END_HEADER_FOOTER: u16 = 480;
const WS_FMT_INFO: u16 = 485;

/// The largest record data a record size field holds (four 7-bit groups).
const MAX_RECORD: usize = (1 << 28) - 1;
/// Characters in a cell's text, as in Excel.
const MAX_CELL_TEXT: usize = 32_767;

/// Record data being built: little-endian fields and [MS-XLSB] strings.
#[derive(Default)]
pub(crate) struct Buf(Vec<u8>);

impl Buf {
    fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    fn u16(&mut self, v: u16) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn f64(&mut self, v: f64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn bytes(&mut self, v: &[u8]) {
        self.0.extend_from_slice(v);
    }
    /// `XLWideString`: a count of UTF-16 code units, then the units; at most `max` of them, cut
    /// at a character boundary.
    fn wide(&mut self, s: &str, max: usize) {
        let units = utf16_capped(s, max);
        self.u32(units.len() as u32);
        units.iter().for_each(|u| self.u16(*u));
    }
    /// `XLNullableWideString`: `None` (and the empty string) are the null string.
    fn nullable(&mut self, s: Option<&str>, max: usize) {
        match s.filter(|s| !s.is_empty()) {
            Some(s) => self.wide(s, max),
            None => self.u32(u32::MAX),
        }
    }
}

/// `s` as UTF-16, at most `max` units, never splitting a surrogate pair.
fn utf16_capped(s: &str, max: usize) -> Vec<u16> {
    let mut out = Vec::new();
    for c in s.chars() {
        let mut pair = [0u16; 2];
        let units = c.encode_utf16(&mut pair);
        if out.len() + units.len() > max {
            break;
        }
        out.extend_from_slice(units);
    }
    out
}

/// `s` cut to at most `max` UTF-16 units at a character boundary.
fn text_capped(s: &str, max: usize) -> &str {
    let mut units = 0;
    for (i, c) in s.char_indices() {
        units += c.len_utf16();
        if units > max {
            return s.get(..i).unwrap_or_default();
        }
    }
    s
}

/// A part's record stream.
#[derive(Default)]
pub(crate) struct Part(Vec<u8>);

impl Part {
    fn rec_bytes(&mut self, id: u16, data: &[u8]) -> Result<(), IoError> {
        if data.len() > MAX_RECORD {
            return Err(IoError::TooLarge("an .xlsb record is too large".into()));
        }
        if id < 0x80 {
            self.0.push(id as u8);
        } else {
            self.0.push((id & 0x7F) as u8 | 0x80);
            self.0.push(((id >> 7) & 0x7F) as u8);
        }
        let mut size = data.len();
        loop {
            let byte = (size & 0x7F) as u8;
            size >>= 7;
            if size == 0 {
                self.0.push(byte);
                break;
            }
            self.0.push(byte | 0x80);
        }
        self.0.extend_from_slice(data);
        Ok(())
    }
    fn rec(&mut self, id: u16, b: &Buf) -> Result<(), IoError> {
        self.rec_bytes(id, &b.0)
    }
    fn empty(&mut self, id: u16) -> Result<(), IoError> {
        self.rec_bytes(id, &[])
    }
    /// A collection's begin record holding its count.
    fn list(&mut self, id: u16, count: usize) -> Result<(), IoError> {
        self.rec_bytes(id, &(count as u32).to_le_bytes())
    }
    fn into_bytes(self) -> Vec<u8> {
        self.0
    }
}

/// Kinds of content the writer leaves out, in the order they are listed.
#[derive(Clone, Copy)]
enum Loss {
    Tables,
    CondFormats,
    Validations,
    Filters,
    Drawings,
    Controls,
    Sparklines,
    Slicers,
    Pivots,
    Comments,
    Hyperlinks,
    Protection,
    SplitPanes,
    Formulas,
    Names,
    Python,
    DataTables,
    Links,
    OtherSheets,
    Vba,
    Password,
    Phonetics,
    Checkboxes,
    Scenarios,
    Kept,
}

const LOSS_TEXT: [&str; 25] = [
    "Tables",
    "Conditional formatting",
    "Data validation",
    "AutoFilter and sort settings",
    "Charts and pictures",
    "Form controls and embedded objects",
    "Sparklines",
    "Slicers",
    "PivotTables",
    "Comments/notes",
    "Hyperlinks",
    "Sheet and workbook protection",
    "Split panes",
    "Some formulas (saved as their values)",
    "Some defined names",
    "Python cells (saved as their values)",
    "Data tables (saved as their values)",
    "Links to other workbooks",
    "Chart sheets, macro sheets and dialog sheets",
    "VBA project",
    "Password to open (saved without encryption)",
    "Phonetic guides",
    "Checkboxes",
    "Scenarios",
    "Other content kept from the opened file",
];

#[derive(Default)]
struct Losses([bool; LOSS_TEXT.len()]);

impl Losses {
    fn add(&mut self, l: Loss) {
        if let Some(slot) = self.0.get_mut(l as usize) {
            *slot = true;
        }
    }
    fn when(&mut self, cond: bool, l: Loss) {
        if cond {
            self.add(l);
        }
    }
    fn messages(&self) -> Vec<String> {
        self.0.iter().zip(LOSS_TEXT).filter(|(on, _)| **on).map(|(_, t)| t.to_string()).collect()
    }
}

/// What the workbook holds beyond cells, styles, names, layout and print setup.
fn content_losses(wb: &Workbook, l: &mut Losses) {
    let kept = |p: &Option<Arc<gridcraft_model::preserved::Preserved>>| p.as_ref().is_some_and(|p| holds_user_content(p));
    for s in &wb.sheets {
        l.when(!s.tables.is_empty(), Loss::Tables);
        l.when(!s.cond_formats.is_empty(), Loss::CondFormats);
        l.when(!s.validations.is_empty(), Loss::Validations);
        l.when(s.autofilter.is_some() || s.sort_state.is_some(), Loss::Filters);
        l.when(
            !s.charts.is_empty() || !s.images.is_empty() || !s.shapes.is_empty() || !s.diagram_frames.is_empty() || !s.cell_pictures.is_empty(),
            Loss::Drawings,
        );
        l.when(!s.controls.is_empty() || !s.embedded_objects.is_empty(), Loss::Controls);
        l.when(!s.sparklines.is_empty(), Loss::Sparklines);
        l.when(!s.slicers.is_empty(), Loss::Slicers);
        l.when(!s.pivots.is_empty(), Loss::Pivots);
        l.when(!s.comments.is_empty(), Loss::Comments);
        l.when(!s.hyperlinks.is_empty(), Loss::Hyperlinks);
        l.when(s.protection.is_some() || s.inactive_protection.is_some() || !s.edit_ranges.is_empty(), Loss::Protection);
        l.when(s.split.is_some(), Loss::SplitPanes);
        l.when(!s.data_tables.is_empty(), Loss::DataTables);
        l.when(s.phonetic_props.is_some(), Loss::Phonetics);
        l.when(s.scenarios.is_some(), Loss::Scenarios);
        l.when(kept(&s.preserved) || !s.cell_mdx.is_empty(), Loss::Kept);
    }
    l.when(wb.protected_structure || wb.structure_password.is_some() || wb.write_reservation.is_some(), Loss::Protection);
    l.when(!wb.external_books.is_empty(), Loss::Links);
    l.when(!wb.chart_sheets.is_empty() || !wb.macro_sheets.is_empty() || !wb.dialog_sheets.is_empty(), Loss::OtherSheets);
    l.when(wb.vba_project.is_some(), Loss::Vba);
    l.when(wb.open_password.is_some(), Loss::Password);
    l.when(!wb.phonetics.is_empty(), Loss::Phonetics);
    l.when(kept(&wb.preserved) || wb.mdx_metadata.is_some(), Loss::Kept);
}

/// Whether kept content holds anything a user would miss. Every workbook read from an `.xlsx`
/// keeps its `fileVersion` element (the saving application's name and build), which this writer
/// replaces with its own BrtFileVersion, so that alone is not a loss.
fn holds_user_content(p: &gridcraft_model::preserved::Preserved) -> bool {
    let bookkeeping = |e: &gridcraft_model::preserved::PreservedXml| e.slot == "fileVersion";
    if p.elements.iter().all(bookkeeping) {
        let rest = gridcraft_model::preserved::Preserved { elements: Vec::new(), ..p.clone() };
        return !rest.is_empty();
    }
    true
}

/// One line per kind of content [`write`] leaves out.
pub(crate) fn losses(wb: &Workbook) -> Vec<String> {
    match build(wb) {
        Ok((_, l)) => l.messages(),
        Err(_) => {
            let mut l = Losses::default();
            content_losses(wb, &mut l);
            l.messages()
        }
    }
}

/// The `.xlsb` package of `wb`.
pub(crate) fn write(wb: &Workbook) -> Result<Vec<u8>, IoError> {
    let (parts, _) = build(wb)?;
    let mut zip = crate::package::ZipOut::new();
    for (name, data) in &parts {
        zip.add(name, data)?;
    }
    zip.finish()
}

/// Package parts: name and bytes.
type Parts = Vec<(String, Vec<u8>)>;

/// The package parts, in the order they are stored, and what was left out.
fn build(wb: &Workbook) -> Result<(Parts, Losses), IoError> {
    if wb.sheets.is_empty() {
        return Err(IoError::Format("a workbook needs at least one sheet".into()));
    }
    let mut losses = Losses::default();
    content_losses(wb, &mut losses);
    let mut tables = Tables { sheets: wb.sheets.iter().map(|s| s.name.clone()).collect(), ..Tables::default() };
    let names = user_names(wb, &mut tables, &mut losses);
    let mut styles = styles::Styles::new(wb);
    losses.when(styles.checkbox, Loss::Checkboxes);
    let mut sst = Sst::default();
    let mut sheets = Vec::with_capacity(wb.sheets.len());
    let mut cache = crate::array_formula::NameCache::default();
    let mut dynamic_arrays = false;
    for (si, sheet) in wb.sheets.iter().enumerate() {
        let mut w = SheetWriter {
            wb,
            si,
            sheet,
            tables: &mut tables,
            styles: &mut styles,
            sst: &mut sst,
            losses: &mut losses,
            cache: &mut cache,
            dynamic_arrays: &mut dynamic_arrays,
        };
        sheets.push(w.write()?);
    }
    let builtin = print_names(wb, &mut tables);
    let book = workbook(wb, &tables, &names, &builtin)?;

    let mut parts: Parts = Vec::new();
    let mut overrides: Vec<(String, &str)> = vec![("xl/workbook.bin".into(), CT_MAIN)];
    let mut book_rels = crate::write::Rels::default();
    let mut sheet_rels = Vec::with_capacity(sheets.len());
    for (i, data) in sheets.into_iter().enumerate() {
        let name = format!("worksheets/sheet{}.bin", i + 1);
        sheet_rels.push(book_rels.add("worksheet", &name));
        overrides.push((format!("xl/{name}"), CT_WORKSHEET));
        parts.push((format!("xl/{name}"), data));
    }
    book_rels.add("styles", "styles.bin");
    overrides.push(("xl/styles.bin".into(), CT_STYLES));
    parts.push(("xl/styles.bin".into(), styles.write()?));
    book_rels.add("theme", "theme/theme1.xml");
    overrides.push(("xl/theme/theme1.xml".into(), CT_THEME));
    parts.push(("xl/theme/theme1.xml".into(), crate::theme::write_theme(&wb.theme).into_bytes()));
    if !sst.list.is_empty() {
        book_rels.add("sharedStrings", "sharedStrings.bin");
        overrides.push(("xl/sharedStrings.bin".into(), CT_STRINGS));
        parts.push(("xl/sharedStrings.bin".into(), sst.write()?));
    }
    if dynamic_arrays {
        book_rels.add("sheetMetadata", "metadata.bin");
        overrides.push(("xl/metadata.bin".into(), CT_METADATA));
        parts.push(("xl/metadata.bin".into(), metadata()?));
    }
    let (core, app) = crate::write::doc_props_xml(wb);
    overrides.push(("docProps/core.xml".into(), crate::write::CT_CORE_PROPS));
    overrides.push(("docProps/app.xml".into(), crate::write::CT_APP_PROPS));
    let mut root = crate::write::Rels::default();
    root.add("officeDocument", "xl/workbook.bin");
    root.add("core-properties", "docProps/core.xml");
    root.add("extended-properties", "docProps/app.xml");

    let mut ct = format!("{}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">", crate::write::XML_DECL);
    ct.push_str("<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>");
    ct.push_str("<Default Extension=\"xml\" ContentType=\"application/xml\"/>");
    for (part, t) in &overrides {
        let _ = write!(ct, "<Override PartName=\"/{part}\" ContentType=\"{t}\"/>");
    }
    ct.push_str("</Types>");

    // Content types, the relationships and the workbook first, document properties last.
    let mut out = vec![
        ("[Content_Types].xml".to_string(), ct.into_bytes()),
        ("_rels/.rels".to_string(), root.xml().into_bytes()),
        ("xl/_rels/workbook.bin.rels".to_string(), book_rels.xml().into_bytes()),
        ("xl/workbook.bin".to_string(), book_with_rels(book, &sheet_rels)?),
    ];
    out.extend(parts);
    out.push(("docProps/core.xml".into(), core.into_bytes()));
    out.push(("docProps/app.xml".into(), app.into_bytes()));
    Ok((out, losses))
}

/// A defined name ready to write: its record fields and encoded formula.
struct NameOut {
    flags: u32,
    scope: Option<usize>,
    name: String,
    formula: Encoded,
    comment: String,
}

/// The workbook's defined names that can be written, in record order (their `PtgName` slots). A
/// name whose formula can't be encoded is left out, and so, in turn, is one that refers to it.
fn user_names(wb: &Workbook, tables: &mut Tables, losses: &mut Losses) -> Vec<NameOut> {
    let mut seen = HashSet::new();
    let mut included: Vec<usize> = wb
        .names
        .iter()
        .enumerate()
        .filter(|(_, n)| !n.name.is_empty() && n.scope.is_none_or(|s| s < wb.sheets.len()) && seen.insert((n.name.to_lowercase(), n.scope)))
        .map(|(i, _)| i)
        .collect();
    loop {
        tables.user = included.iter().filter_map(|&i| wb.names.get(i)).map(|n| (n.name.clone(), n.scope)).collect();
        tables.future.clear();
        tables.xti.clear();
        let mut out = Vec::with_capacity(included.len());
        let mut failed = HashSet::new();
        for &i in &included {
            let Some(n) = wb.names.get(i) else { continue };
            let body = n.formula.strip_prefix('=').unwrap_or(&n.formula);
            let encoded =
                gridcraft_formula::parse_name(body).ok().and_then(|e| rgce::encode(&e, Site { sheet: n.scope, name: true, array: false }, tables));
            match encoded {
                Some(formula) => {
                    out.push(NameOut { flags: u32::from(n.hidden), scope: n.scope, name: n.name.clone(), formula, comment: n.comment.clone() })
                }
                None => {
                    failed.insert(i);
                }
            }
        }
        if failed.is_empty() {
            return out;
        }
        losses.add(Loss::Names);
        included.retain(|i| !failed.contains(i));
    }
}

/// The built-in names holding each sheet's print areas and print titles.
fn print_names(wb: &Workbook, tables: &mut Tables) -> Vec<NameOut> {
    let mut out = Vec::new();
    for (i, sheet) in wb.sheets.iter().enumerate() {
        let q = quote_sheet(&sheet.name);
        let areas: Vec<String> = sheet.print.print_areas().iter().map(|r| format!("{q}!{}", crate::write::abs_range(r))).collect();
        let mut titles = Vec::new();
        if let Some((c0, c1)) = sheet.print.title_cols {
            titles.push(format!("{q}!{}", crate::write::abs_range(&RangeRef::cols(c0.min(c1), c0.max(c1)))));
        }
        if let Some((r0, r1)) = sheet.print.title_rows {
            titles.push(format!("{q}!{}", crate::write::abs_range(&RangeRef::rows(r0.min(r1), r0.max(r1)))));
        }
        for (name, list) in [("_xlnm.Print_Area", areas), ("_xlnm.Print_Titles", titles)] {
            if list.is_empty() {
                continue;
            }
            let Ok(e) = gridcraft_formula::parse_name(&list.join(",")) else { continue };
            if let Some(formula) = rgce::encode(&e, Site { sheet: Some(i), name: true, array: false }, tables) {
                out.push(NameOut { flags: 0x20, scope: Some(i), name: name.into(), formula, comment: String::new() });
            }
        }
    }
    out
}

/// The workbook part before its sheet relationship ids are known: everything up to the sheet list,
/// and everything after it.
struct Book {
    head: Part,
    tail: Part,
    sheets: Vec<(u32, String)>,
}

fn workbook(wb: &Workbook, tables: &Tables, names: &[NameOut], builtin: &[NameOut]) -> Result<Book, IoError> {
    let mut head = Part::default();
    head.empty(BEGIN_BOOK)?;
    // BrtFileVersion: guidCodeName, then the application, its versions and build.
    let mut b = Buf::default();
    b.bytes(&[0; 16]);
    b.wide("xl", 255);
    b.wide("7", 255);
    b.wide("7", 255);
    b.wide("0", 255);
    head.rec(FILE_VERSION, &b)?;
    // BrtWbProp: f1904, the theme version and the code name.
    let mut b = Buf::default();
    b.u32(u32::from(wb.date_system == gridcraft_core::DateSystem::D1904));
    b.u32(wb.options.default_theme_version.unwrap_or(0));
    b.wide(wb.code_name.as_deref().unwrap_or_default(), 31);
    head.rec(WB_PROP, &b)?;
    // BrtBookView: window, tab ratio, first and active tab, display flags.
    head.empty(BEGIN_BOOK_VIEWS)?;
    let mut b = Buf::default();
    let window = wb.view.window;
    b.u32(window.map_or(0, |w| w.x as u32));
    b.u32(window.map_or(0, |w| w.y as u32));
    b.u32(window.map_or(0, |w| w.width));
    b.u32(window.map_or(0, |w| w.height));
    b.u32(wb.view.tab_ratio.min(1000));
    b.u32(0);
    b.u32(wb.active_sheet().min(wb.sheets.len().saturating_sub(1)) as u32);
    let mut flags = 0u8;
    if wb.view.show_horizontal_scroll {
        flags |= 0x08;
    }
    if wb.view.show_vertical_scroll {
        flags |= 0x10;
    }
    if wb.view.show_sheet_tabs {
        flags |= 0x20;
    }
    b.u8(flags);
    head.rec(BOOK_VIEW, &b)?;
    head.empty(END_BOOK_VIEWS)?;

    let sheets = wb
        .sheets
        .iter()
        .map(|s| {
            let state = match s.visibility {
                Visibility::Visible => 0,
                Visibility::Hidden => 1,
                Visibility::VeryHidden => 2,
            };
            (state, s.name.clone())
        })
        .collect();

    let mut tail = Part::default();
    if !tables.xti.is_empty() {
        // The supporting link to this workbook and the sheet ranges 3-D references go through.
        tail.empty(BEGIN_EXTERNALS)?;
        tail.empty(SUP_SELF)?;
        let mut b = Buf::default();
        b.u32(tables.xti.len() as u32);
        for (first, last) in &tables.xti {
            b.u32(0);
            b.u32(*first);
            b.u32(*last);
        }
        tail.rec(EXTERN_SHEET, &b)?;
        tail.empty(END_EXTERNALS)?;
    }
    let future: Vec<NameOut> = tables
        .future
        .iter()
        .map(|n| NameOut { flags: 0x0002_0003, scope: None, name: n.clone(), formula: Encoded::default(), comment: String::new() })
        .collect();
    for n in names.iter().chain(&future).chain(builtin) {
        let mut b = Buf::default();
        b.u32(n.flags);
        b.u8(0);
        b.u32(n.scope.map_or(u32::MAX, |s| s as u32));
        b.wide(&n.name, 255);
        n.formula.put(&mut b);
        b.nullable(Some(n.comment.as_str()), 255);
        tail.rec(NAME, &b)?;
    }
    // BrtCalcProp: recalcID, the calculation mode, iterations, maximum change, threads, flags.
    let calc = &wb.calc;
    let mut b = Buf::default();
    b.u32(0);
    b.u32(match calc.mode {
        gridcraft_model::CalcMode::Manual => 0,
        gridcraft_model::CalcMode::Automatic => 1,
        gridcraft_model::CalcMode::AutomaticExceptTables => 2,
    });
    b.u32(calc.max_iterations);
    b.f64(if calc.max_change.is_finite() { calc.max_change } else { 0.001 });
    b.u32(0);
    // fFullCalcOnLoad: Excel recalculates what this writer cached; fRefA1, fIter, fFullPrec,
    // fSaveRecalc and fMTREnabled as set.
    let mut flags = 0x0001u16 | 0x0040;
    if !calc.r1c1 {
        flags |= 0x0002;
    }
    if calc.iterative {
        flags |= 0x0004;
    }
    if !calc.precision_as_displayed {
        flags |= 0x0008;
    }
    if calc.recalculate_before_save {
        flags |= 0x0020;
    }
    b.u16(flags);
    tail.rec(CALC_PROP, &b)?;
    tail.empty(END_BOOK)?;
    Ok(Book { head, tail, sheets })
}

/// The workbook part with the sheet list naming each sheet's relationship.
fn book_with_rels(book: Book, rels: &[String]) -> Result<Vec<u8>, IoError> {
    let Book { mut head, tail, sheets } = book;
    head.empty(BEGIN_BUNDLE_SHS)?;
    for (i, ((state, name), rel)) in sheets.iter().zip(rels).enumerate() {
        let mut b = Buf::default();
        b.u32(*state);
        b.u32(i as u32 + 1);
        b.nullable(Some(rel), 255);
        b.wide(name, 31);
        head.rec(BUNDLE_SH, &b)?;
    }
    head.empty(END_BUNDLE_SHS)?;
    let mut out = head.into_bytes();
    out.extend(tail.into_bytes());
    Ok(out)
}

/// The shared string table: each text and its rich text runs once.
#[derive(Default)]
struct Sst {
    list: Vec<(String, Vec<(u16, u16)>)>,
    map: HashMap<(String, Vec<(u16, u16)>), u32>,
    total: u32,
}

impl Sst {
    fn index(&mut self, text: &str, runs: Vec<(u16, u16)>) -> u32 {
        self.total = self.total.saturating_add(1);
        let key = (text_capped(text, MAX_CELL_TEXT).to_string(), runs);
        if let Some(&i) = self.map.get(&key) {
            return i;
        }
        let i = self.list.len() as u32;
        self.list.push(key.clone());
        self.map.insert(key, i);
        i
    }

    /// BrtBeginSst, a BrtSSTItem (RichStr, [MS-XLSB] 2.5.125) per string, BrtEndSst.
    fn write(&self) -> Result<Vec<u8>, IoError> {
        let mut p = Part::default();
        let mut b = Buf::default();
        b.u32(self.total.max(self.list.len() as u32));
        b.u32(self.list.len() as u32);
        p.rec(BEGIN_SST, &b)?;
        for (text, runs) in &self.list {
            let mut b = Buf::default();
            b.u8(u8::from(!runs.is_empty()));
            b.wide(text, MAX_CELL_TEXT);
            if !runs.is_empty() {
                b.u32(runs.len() as u32);
                for (ich, ifnt) in runs {
                    b.u16(*ich);
                    b.u16(*ifnt);
                }
            }
            p.rec(SST_ITEM, &b)?;
        }
        p.empty(END_SST)?;
        Ok(p.into_bytes())
    }
}

/// What a cell is written as.
enum Content {
    Value(Value),
    Formula(Value, Encoded),
    /// An array formula's anchor: its value, formula and range, and whether it is a dynamic
    /// array (its range is then the anchor alone).
    Array {
        value: Value,
        encoded: Encoded,
        range: RangeRef,
        dynamic: bool,
    },
}

struct SheetWriter<'a> {
    wb: &'a Workbook,
    si: usize,
    sheet: &'a Sheet,
    tables: &'a mut Tables,
    styles: &'a mut styles::Styles,
    sst: &'a mut Sst,
    losses: &'a mut Losses,
    cache: &'a mut crate::array_formula::NameCache,
    /// Set once a dynamic-array formula is written: the workbook needs its metadata part.
    dynamic_arrays: &'a mut bool,
}

impl SheetWriter<'_> {
    fn style(&self, cell: &Cell) -> u32 {
        if (cell.style.0 as usize) < self.wb.styles.len() { cell.style.0 } else { 0 }
    }

    /// How a formula cell is written, or `None` when it is saved as its value. A formula Excel
    /// evaluates as a dynamic array (it spills, or legacy evaluation would intersect it) is
    /// written as an array formula over its anchor cell, marked dynamic by cell metadata, as
    /// Excel writes it; a one-cell Ctrl+Shift+Enter array formula as an array formula (one over
    /// more cells is saved as its values); any other as itself.
    fn formula(&mut self, at: CellRef, f: &gridcraft_model::Formula, value: Value) -> Option<Content> {
        let array = |encoded, range, dynamic| Some(Content::Array { value: value.clone(), encoded, range, dynamic });
        let in_grid = |r: &RangeRef| r.start == at && r.end.row < MAX_ROWS && r.end.col < MAX_COLS;
        let as_array = Site { sheet: Some(self.si), name: false, array: true };
        if let Some(range) = f.array.filter(|_| !f.dynamic) {
            // Excel could not open a file holding an array formula over more than one cell as
            // written here (measured 2026-12-06), so such a formula is saved as its values.
            let e = f.expr_arc().filter(|_| in_grid(&range) && range.end == at)?;
            return array(rgce::encode(&e, as_array, self.tables)?, range, false);
        }
        let spill = self.sheet.spill_ranges.get(&at).copied().or(f.array).filter(in_grid);
        let dynamic = f.dynamic || spill.is_some();
        let expr = match crate::array_formula::export(self.wb, self.si, at, f, crate::FunctionInfo::default(), self.cache) {
            _ if dynamic => f.expr_arc()?.as_ref().clone(),
            crate::array_formula::Export::Unchanged => f.expr_arc()?.as_ref().clone(),
            crate::array_formula::Export::Legacy(e) => e,
            crate::array_formula::Export::Dynamic => {
                let e = f.expr_arc()?;
                return array(rgce::encode(&e, as_array, self.tables)?, RangeRef::cell(at), true);
            }
        };
        if dynamic {
            // The array range is the anchor alone, as Excel writes it; the spilled cells are
            // plain values. Excel cannot open a file whose range covers them.
            return array(rgce::encode(&expr, as_array, self.tables)?, RangeRef::cell(at), true);
        }
        let encoded = rgce::encode(&expr, Site { sheet: Some(self.si), name: false, array: false }, self.tables)?;
        Some(Content::Formula(value, encoded))
    }

    /// The cells to write, in row-major order.
    fn contents(&mut self) -> Vec<(CellRef, u32, Content)> {
        let sheet = self.sheet;
        let mut out = Vec::with_capacity(sheet.cells.len());
        for (at, cell) in sheet.cells.iter() {
            let style = self.style(cell);
            let value = match &cell.value {
                Value::Array(a) => a.get(0, 0).cloned().unwrap_or(Value::Empty),
                v => v.clone(),
            };
            let value = if value.is_empty() { sheet.spill.get(&at).cloned().unwrap_or(value) } else { value };
            if cell.py.is_some() {
                self.losses.add(Loss::Python);
            }
            let content = match cell.formula.as_deref() {
                Some(f) => self.formula(at, f, value.clone()).unwrap_or_else(|| {
                    self.losses.add(Loss::Formulas);
                    Content::Value(value)
                }),
                None => Content::Value(value),
            };
            out.push((at, style, content));
        }
        // Values spilled by formulas saved as their values.
        let stored: HashSet<CellRef> = out.iter().map(|(at, _, _)| *at).collect();
        out.extend(sheet.spill.iter().filter(|(at, _)| !stored.contains(at)).map(|(at, v)| (*at, 0, Content::Value(v.clone()))));
        out.sort_by_key(|(at, _, _)| (at.row, at.col));
        out
    }

    fn write(&mut self) -> Result<Vec<u8>, IoError> {
        let sheet = self.sheet;
        let cells = self.contents();
        let mut p = Part::default();
        p.empty(BEGIN_SHEET)?;
        p.rec(WS_PROP, &self.ws_prop())?;
        // BrtWsDim: the used range.
        let mut b = Buf::default();
        let rows = cells.iter().map(|(at, _, _)| at.row);
        let cols = cells.iter().map(|(at, _, _)| at.col);
        b.u32(rows.clone().min().unwrap_or(0));
        b.u32(rows.max().unwrap_or(0));
        b.u32(cols.clone().min().unwrap_or(0));
        b.u32(cols.max().unwrap_or(0));
        p.rec(WS_DIM, &b)?;
        self.views(&mut p)?;
        let dw = self.wb.digit_width();
        p.rec(WS_FMT_INFO, &self.fmt_info(dw))?;
        self.col_infos(&mut p, dw)?;

        p.empty(BEGIN_SHEET_DATA)?;
        let mut row_set: BTreeSet<u32> = sheet.rows.keys().copied().filter(|r| *r < MAX_ROWS).collect();
        row_set.extend(cells.iter().map(|(at, _, _)| at.row));
        let mut next = cells.iter().peekable();
        for r in row_set {
            let mut in_row = Vec::new();
            while let Some((at, style, content)) = next.next_if(|(at, _, _)| at.row == r) {
                in_row.push((at.col, *style, content));
            }
            let info = sheet.rows.get(&r).copied().unwrap_or_default();
            if info == LineInfo::default() && in_row.is_empty() {
                continue;
            }
            p.rec(ROW_HDR, &self.row_hdr(r, &info, &in_row))?;
            for (c, style, content) in in_row {
                self.cell(&mut p, CellRef::new(r, c), style, content)?;
            }
        }
        p.empty(END_SHEET_DATA)?;

        let merges: Vec<&RangeRef> = sheet.merges.iter().filter(|m| m.end.row < MAX_ROWS && m.end.col < MAX_COLS).collect();
        if !merges.is_empty() {
            p.list(BEGIN_MERGE_CELLS, merges.len())?;
            for m in merges {
                p.rec(MERGE_CELL, &rfx(m))?;
            }
            p.empty(END_MERGE_CELLS)?;
        }
        self.print(&mut p)?;
        p.empty(END_SHEET)?;
        Ok(p.into_bytes())
    }

    /// BrtWsProp ([MS-XLSB] 2.4.875): sheet flags, the tab colour, and the code name.
    fn ws_prop(&self) -> Buf {
        let s = self.sheet;
        let mut b = Buf::default();
        let mut flags = 0u16;
        for (on, bit) in [
            (s.print.auto_page_breaks, 0x0001),
            (s.published, 0x0008),
            (s.outline_apply_styles, 0x0020),
            (s.summary_below, 0x0040),
            (s.summary_right, 0x0080),
            (s.print.fit_to.is_some(), 0x0100),
            (s.outline_pr_show_symbols, 0x0400),
        ] {
            if on {
                flags |= bit;
            }
        }
        b.u16(flags);
        // fCondFmtCalc.
        b.u8(0x02);
        styles::color(&mut b, &s.tab_color.unwrap_or_default());
        // rwSync and colSync: no synchronised cell. Excel repairs a file holding zeros here.
        b.u32(u32::MAX);
        b.u32(u32::MAX);
        b.nullable(s.code_name.as_deref(), 31);
        b
    }

    /// The sheet view: display flags, zoom, frozen panes and the active cell.
    fn views(&self, p: &mut Part) -> Result<(), IoError> {
        let s = self.sheet;
        p.empty(BEGIN_WS_VIEWS)?;
        let mut b = Buf::default();
        let mut flags = 0x0200u16; // fDefaultHdr
        for (on, bit) in [
            (s.window_protection, 0x0001),
            (s.show_formulas, 0x0002),
            (s.show_gridlines, 0x0004),
            (s.show_headings, 0x0008),
            (s.show_zeros, 0x0010),
            (s.right_to_left, 0x0020),
            (self.wb.active_sheet() == self.si, 0x0040),
            (s.show_ruler, 0x0080),
            (s.show_outline_symbols, 0x0100),
            (!s.show_white_space, 0x0400),
        ] {
            if on {
                flags |= bit;
            }
        }
        b.u16(flags);
        b.u32(match s.view {
            SheetViewMode::Normal => 0,
            SheetViewMode::PageBreakPreview => 1,
            SheetViewMode::PageLayout => 2,
        });
        let top = if s.freeze.is_some() { s.view_top_left_frozen.unwrap_or_default() } else { s.view_top_left };
        b.u32(top.row);
        b.u32(top.col);
        b.u8(64); // icvHdr
        b.u8(0);
        b.u16(0);
        b.u16(s.zoom.clamp(10, 400));
        for z in [s.zoom_normal, s.zoom_page_break, s.zoom_page_layout] {
            b.u16(z.unwrap_or(0));
        }
        b.u32(0); // iWbkView
        p.rec(BEGIN_WS_VIEW, &b)?;
        let mut pane = 3u32;
        if let Some((rows, cols)) = s.freeze.filter(|(r, c)| *r > 0 || *c > 0) {
            pane = match (rows > 0, cols > 0) {
                (true, true) => 0,
                (false, true) => 1,
                _ => 2,
            };
            let mut b = Buf::default();
            b.f64(f64::from(cols));
            b.f64(f64::from(rows));
            b.u32(s.view_top_left.row.max(rows));
            b.u32(s.view_top_left.col.max(cols));
            b.u32(pane);
            b.u8(0x01); // fFrozen
            p.rec(PANE, &b)?;
        }
        let at = s.view_active;
        if at.row < MAX_ROWS && at.col < MAX_COLS {
            let mut b = Buf::default();
            b.u32(pane);
            b.u32(at.row);
            b.u32(at.col);
            b.u32(0);
            b.u32(1);
            b.bytes(&rfx(&RangeRef::cell(at)).0);
            p.rec(SEL, &b)?;
        }
        p.empty(END_WS_VIEW)?;
        p.empty(END_WS_VIEWS)
    }

    /// BrtWsFmtInfo: default column width and row height, and the deepest outline levels.
    fn fmt_info(&self, dw: f64) -> Buf {
        let s = self.sheet;
        let mut b = Buf::default();
        if (s.default_col_width - gridcraft_model::base_col_width(8.0, dw)).abs() > 0.01 {
            b.u32((px_to_col_width(s.default_col_width, dw) * 256.0).round() as u32);
        } else {
            b.u32(u32::MAX);
        }
        b.u16(8);
        b.u16(twips(s.default_row_height));
        let mut flags = 0u16;
        if s.default_row_custom_height == Some(true) {
            flags |= 1;
        }
        if s.default_rows_hidden == Some(true) {
            flags |= 2;
        }
        b.u16(flags);
        b.u8(s.rows.values().map(|r| r.outline).max().unwrap_or(0).min(7));
        b.u8(s.cols.values().map(|c| c.outline).max().unwrap_or(0).min(7));
        b
    }

    /// BrtColInfo records, one per run of columns that look the same.
    fn col_infos(&self, p: &mut Part, dw: f64) -> Result<(), IoError> {
        let s = self.sheet;
        let cols: Vec<(u32, LineInfo)> = s.cols.iter().filter(|(c, i)| **c < MAX_COLS && **i != LineInfo::default()).map(|(c, i)| (*c, *i)).collect();
        if cols.is_empty() {
            return Ok(());
        }
        p.empty(BEGIN_COL_INFOS)?;
        let mut runs: Vec<(u32, u32, LineInfo)> = Vec::new();
        for (c, info) in cols {
            match runs.last_mut() {
                Some((_, last, i)) if *last + 1 == c && *i == info => *last = c,
                _ => runs.push((c, c, info)),
            }
        }
        for (first, last, info) in runs {
            let mut b = Buf::default();
            b.u32(first);
            b.u32(last);
            let width = info.size.unwrap_or(s.default_col_width);
            b.u32((px_to_col_width(width, dw) * 256.0).round() as u32);
            b.u32(info.style.map(|st| st.0).filter(|st| (*st as usize) < self.wb.styles.len()).unwrap_or(0));
            let mut flags = u16::from(info.outline.min(7)) << 8;
            if info.hidden {
                flags |= 0x0001;
            }
            if info.custom || info.size.is_some() {
                flags |= 0x0002;
            }
            if info.collapsed {
                flags |= 0x1000;
            }
            b.u16(flags);
            p.rec(COL_INFO, &b)?;
        }
        p.empty(END_COL_INFOS)
    }

    /// BrtRowHdr ([MS-XLSB] 2.4.726): height, style, outline and visibility, and the column span
    /// of the row's cells.
    fn row_hdr(&self, r: u32, info: &LineInfo, cells: &[(u32, u32, &Content)]) -> Buf {
        let mut b = Buf::default();
        b.u32(r);
        let style = info.style.map(|st| st.0).filter(|st| *st != 0 && (*st as usize) < self.wb.styles.len());
        b.u32(style.unwrap_or(0));
        b.u16(twips(info.size.unwrap_or(self.sheet.default_row_height)));
        let mut flags = u16::from(info.outline.min(7)) << 8;
        for (on, bit) in [
            (info.thick_top, 0x0001),
            (info.thick_bottom, 0x0002),
            (info.collapsed, 0x0800),
            (info.hidden, 0x1000),
            (info.custom, 0x2000),
            (style.is_some(), 0x4000),
        ] {
            if on {
                flags |= bit;
            }
        }
        b.u16(flags);
        b.u8(0);
        match (cells.first(), cells.last()) {
            (Some((first, _, _)), Some((last, _, _))) => {
                b.u32(1);
                b.u32(*first);
                b.u32(*last);
            }
            _ => b.u32(0),
        }
        b
    }

    fn cell(&mut self, p: &mut Part, at: CellRef, style: u32, content: &Content) -> Result<(), IoError> {
        let mut b = Buf::default();
        b.u32(at.col);
        b.u32(style & 0x00FF_FFFF);
        let (value, formula) = match content {
            Content::Value(v) => (v, None),
            Content::Formula(v, e) => (v, Some((e.rgce.clone(), e.rgcb.clone(), None))),
            Content::Array { value, encoded, range, dynamic } => {
                if *dynamic {
                    // BrtCellMeta: the cell's metadata is block 1, the dynamic-array type.
                    p.rec_bytes(CELL_META, &1u32.to_le_bytes())?;
                    *self.dynamic_arrays = true;
                }
                // PtgExp to the anchor's row; its column follows in rgcb (PtgExtraCol), which
                // Excel needs to open the file.
                let mut exp = vec![0x01];
                exp.extend_from_slice(&at.row.to_le_bytes());
                (value, Some((exp, at.col.to_le_bytes().to_vec(), Some((encoded, *range)))))
            }
        };
        let value = cached(value);
        let Some((rgce, rgcb, array)) = formula else {
            let id = match &value {
                Value::Empty | Value::Array(_) => CELL_BLANK,
                Value::Number(n) => match rk(*n) {
                    Some(rk) => {
                        b.u32(rk);
                        CELL_RK
                    }
                    None => {
                        b.f64(*n);
                        CELL_REAL
                    }
                },
                Value::Text(t) => {
                    let runs = self.runs(at, t);
                    b.u32(self.sst.index(t, runs));
                    CELL_ISST
                }
                Value::Bool(v) => {
                    b.u8(u8::from(*v));
                    CELL_BOOL
                }
                Value::Error(e) => {
                    b.u8(rgce::error_code(*e).unwrap_or(0x0F));
                    CELL_ERROR
                }
            };
            if id == CELL_BLANK && style == 0 {
                return Ok(());
            }
            return p.rec(id, &b);
        };
        let id = match &value {
            Value::Number(n) => {
                b.f64(*n);
                FMLA_NUM
            }
            Value::Bool(v) => {
                b.u8(u8::from(*v));
                FMLA_BOOL
            }
            Value::Error(e) => {
                b.u8(rgce::error_code(*e).unwrap_or(0x0F));
                FMLA_ERROR
            }
            Value::Text(t) => {
                b.wide(t, MAX_CELL_TEXT);
                FMLA_STRING
            }
            Value::Empty | Value::Array(_) => {
                b.wide("", 0);
                FMLA_STRING
            }
        };
        b.u16(0);
        b.u32(rgce.len() as u32);
        b.bytes(&rgce);
        b.u32(rgcb.len() as u32);
        b.bytes(&rgcb);
        p.rec(id, &b)?;
        if let Some((e, range)) = array {
            // BrtArrFmla: the range, flags (none), then the formula.
            let mut b = rfx(&range);
            b.u8(0);
            e.put(&mut b);
            p.rec(ARR_FMLA, &b)?;
        }
        Ok(())
    }

    /// A text cell's rich text runs as `StrRun`s ([MS-XLSB] 2.5.121): the UTF-16 index where each
    /// run starts and its font. Empty when the cell has none or they don't fit its text.
    fn runs(&mut self, at: CellRef, text: &str) -> Vec<(u16, u16)> {
        let Some(runs) = self.sheet.cell_runs.get(&at).filter(|r| !r.is_empty() && r.len() <= 32_767) else { return vec![] };
        let text = text_capped(text, MAX_CELL_TEXT);
        let base = self.sheet.cells.get(at).map(|c| self.wb.styles.get(c.style).font.clone()).unwrap_or_default();
        let palette = self.wb.indexed_colors.as_deref().unwrap_or(&crate::tables::INDEXED[..]);
        let mut out = Vec::with_capacity(runs.len());
        let mut pos = 0usize;
        for run in runs {
            let Some(start) = text.get(..pos) else { return vec![] };
            let ich = start.encode_utf16().count();
            let font = self.styles.font(&run.font.over(&base, palette));
            out.push((ich as u16, font));
            pos = pos.saturating_add(run.len as usize);
        }
        if pos != text.len() {
            return vec![];
        }
        out
    }

    /// Margins, print options, page setup, headers and footers, and page breaks.
    fn print(&self, p: &mut Part) -> Result<(), IoError> {
        let pr = &self.sheet.print;
        let mut b = Buf::default();
        let mut flags = 0u16;
        for (on, bit) in [(pr.center_h, 1), (pr.center_v, 2), (pr.headings, 4), (pr.gridlines, 8)] {
            if on {
                flags |= bit;
            }
        }
        b.u16(flags);
        p.rec(PRINT_OPTIONS, &b)?;
        let mut b = Buf::default();
        // The shortest decimal of each f32 margin, as the .xlsx writer's text gives it (0.7, not
        // 0.699999988079071).
        pr.margins.iter().for_each(|m| b.f64(m.to_string().parse::<f64>().unwrap_or(f64::from(*m))));
        p.rec(MARGINS, &b)?;
        // BrtPageSetup: paper, scale, resolution, copies, first page, fit-to pages, flags, and no
        // printer settings part.
        let mut b = Buf::default();
        b.u32(paper_id(&pr.paper).unwrap_or(1));
        b.u32(u32::from(pr.scale.clamp(10, 400)));
        b.u32(600);
        b.u32(600);
        b.u32(1);
        b.u32(pr.first_page_number.unwrap_or(1));
        let (fw, fh) = pr.fit_to.unwrap_or((1, 1));
        b.u32(u32::from(fw));
        b.u32(u32::from(fh));
        let mut flags = 0u16;
        if pr.page_order == PageOrder::OverThenDown {
            flags |= 0x0001;
        }
        if pr.orientation == Orientation::Landscape {
            flags |= 0x0002;
        }
        if pr.first_page_number.is_some() {
            flags |= 0x0080;
        }
        b.u16(flags);
        b.nullable(None, 0);
        p.rec(PAGE_SETUP, &b)?;
        let texts = [&pr.header, &pr.footer, &pr.even_header, &pr.even_footer, &pr.first_header, &pr.first_footer];
        let hf_flags = [pr.different_odd_even, pr.different_first, pr.hf_scale_with_doc, pr.hf_align_with_margins];
        let mut b = Buf::default();
        b.u16(hf_flags.iter().enumerate().fold(0u16, |f, (i, on)| if *on { f | 1 << i } else { f }));
        for t in texts {
            b.nullable(Some(t), 255);
        }
        p.rec(BEGIN_HEADER_FOOTER, &b)?;
        p.empty(END_HEADER_FOOTER)?;
        for (row, breaks, begin, end) in [(true, &pr.row_breaks, BEGIN_RW_BRK, END_RW_BRK), (false, &pr.col_breaks, BEGIN_COL_BRK, END_COL_BRK)] {
            let max = if row { MAX_ROWS } else { MAX_COLS };
            let breaks: Vec<u32> = breaks.iter().copied().filter(|b| *b > 0 && *b < max).collect();
            if breaks.is_empty() {
                continue;
            }
            let mut b = Buf::default();
            b.u32(breaks.len() as u32);
            b.u32(breaks.len() as u32);
            p.rec(begin, &b)?;
            let extents = if row { &pr.row_break_extents } else { &pr.col_break_extents };
            let span = if row { MAX_COLS - 1 } else { MAX_ROWS - 1 };
            for at in breaks {
                let (from, to) = extents.get(&at).copied().unwrap_or((0, span));
                let mut b = Buf::default();
                b.u32(at);
                b.u32(from);
                b.u32(to.min(span));
                b.u32(1);
                b.u32(0);
                p.rec(BRK, &b)?;
            }
            p.empty(end)?;
        }
        Ok(())
    }
}

/// A cached value as the file format holds it: errors without a code are #VALUE!, as Excel caches
/// them; a circular reference shows 0; numbers that aren't finite are #NUM!.
fn cached(v: &Value) -> Value {
    match v {
        Value::Error(CellError::Circ) => Value::Number(0.0),
        Value::Error(e) if rgce::error_code(*e).is_none() => Value::Error(CellError::Value),
        Value::Number(n) if !n.is_finite() => Value::Error(CellError::Num),
        Value::Array(a) => cached(&a.get(0, 0).cloned().unwrap_or(Value::Empty)),
        v => v.clone(),
    }
}

/// `RkNumber` ([MS-XLSB] 2.5.122): a 30-bit integer or the top 30 bits of a double, either
/// optionally divided by 100. `None` when `n` has no exact RK form.
fn rk(n: f64) -> Option<u32> {
    let decode = |rk: u32| {
        let v = if rk & 2 != 0 { f64::from((rk as i32) >> 2) } else { f64::from_bits(u64::from(rk & !3) << 32) };
        if rk & 1 != 0 { v / 100.0 } else { v }
    };
    let exact = |rk: u32| (decode(rk).to_bits() == n.to_bits()).then_some(rk);
    let int = |v: f64| (v.fract() == 0.0 && (-536_870_912.0..=536_870_911.0).contains(&v)).then_some((((v as i32) << 2) as u32) | 2);
    let float = |v: f64| {
        let bits = v.to_bits();
        (bits & 0x3_FFFF_FFFF == 0).then_some((bits >> 32) as u32)
    };
    int(n)
        .and_then(exact)
        .or_else(|| int(n * 100.0).map(|r| r | 1).and_then(exact))
        .or_else(|| float(n).and_then(exact))
        .or_else(|| float(n * 100.0).map(|r| r | 1).and_then(exact))
}

/// An `RfX` / `UncheckedRfX`: first and last row, first and last column.
fn rfx(r: &RangeRef) -> Buf {
    let mut b = Buf::default();
    b.u32(r.start.row);
    b.u32(r.end.row);
    b.u32(r.start.col);
    b.u32(r.end.col);
    b
}

/// A height in px as twentieths of a point.
fn twips(px: f32) -> u16 {
    (px_to_pt(px) * 20.0).round().clamp(0.0, 8190.0) as u16
}

/// The metadata part ([MS-XLSB] 2.1.7.34) holding the one cell-metadata block a dynamic-array
/// formula's `BrtCellMeta` points at: the `XLDAPR` metadata type, its future metadata record with
/// fDynamic set, and block 1 naming that record. The binary form of the `.xlsx` `metadata.xml`.
fn metadata() -> Result<Vec<u8>, IoError> {
    const BEGIN_METADATA: u16 = 332;
    const END_METADATA: u16 = 333;
    const BEGIN_ESMDTINFO: u16 = 334;
    const MDTINFO: u16 = 335;
    const END_ESMDTINFO: u16 = 336;
    const BEGIN_ESMDB: u16 = 337;
    const END_ESMDB: u16 = 338;
    const BEGIN_ESFMD: u16 = 339;
    const END_ESFMD: u16 = 340;
    const MDB: u16 = 51;
    const BEGIN_FMD: u16 = 52;
    const END_FMD: u16 = 53;
    const FRT_BEGIN: u16 = 35;
    const FRT_END: u16 = 36;
    const BEGIN_DYNAMIC_ARRAY_PR: u16 = 4096;
    const END_DYNAMIC_ARRAY_PR: u16 = 4097;
    const XLDAPR: &str = "XLDAPR";
    let mut p = Part::default();
    p.empty(BEGIN_METADATA)?;
    p.list(BEGIN_ESMDTINFO, 1)?;
    let mut b = Buf::default();
    // MdtFlags ([MS-XLSB] 2.5.95): fCopy, fPasteAll, fPasteValues, fMerge, fSplitFirst,
    // fRwColShift, fClearFmts, fClearComments, fAssign, fCanCoerce and fCellMeta, as the .xlsx
    // metadataType of dynamic arrays states them, and reserved3, which is always set.
    b.u32([4, 5, 7, 14, 15, 17, 19, 21, 22, 28, 30, 31].iter().fold(0u32, |f, bit| f | 1 << bit));
    b.u32(120_000);
    b.wide(XLDAPR, 255);
    p.rec(MDTINFO, &b)?;
    p.empty(END_ESMDTINFO)?;
    let mut b = Buf::default();
    b.u32(1);
    b.wide(XLDAPR, 255);
    p.rec(BEGIN_ESFMD, &b)?;
    p.empty(BEGIN_FMD)?;
    // FRTProductVersion: version and product 0.
    p.rec_bytes(FRT_BEGIN, &[0; 4])?;
    // FRTBlank: a reserved u32.
    p.rec_bytes(BEGIN_DYNAMIC_ARRAY_PR, &[0; 4])?;
    // fDynamic, not collapsed.
    p.rec_bytes(END_DYNAMIC_ARRAY_PR, &[1, 0])?;
    p.empty(FRT_END)?;
    p.empty(END_FMD)?;
    p.empty(END_ESFMD)?;
    let mut b = Buf::default();
    b.u32(1);
    b.u32(1); // fCellMeta
    p.rec(BEGIN_ESMDB, &b)?;
    // One Mdir: metadata type 1 (XLDAPR), future metadata record 0.
    let mut b = Buf::default();
    b.u32(1);
    b.u32(1);
    b.u32(0);
    p.rec(MDB, &b)?;
    p.empty(END_ESMDB)?;
    p.empty(END_METADATA)?;
    Ok(p.into_bytes())
}

#[cfg(test)]
mod tests {
    use gridcraft_core::{CellRef, DateSystem, RangeRef, Value};
    use gridcraft_model::{CalcMode, Cell, DefinedName, Formula, Workbook};

    use super::{losses, rk, write};

    fn round_trip(wb: &Workbook) -> Workbook {
        crate::read_xlsb(&write(wb).expect("write")).expect("read").0
    }

    #[test]
    fn rk_numbers_decode_to_exactly_the_value() {
        for n in [0.0, -0.0, 1.0, -1.0, 1.5, 0.01, 123.45, 536_870_911.0, -536_870_912.0, 536_870_912.0, 0.1, 1e300, f64::MIN_POSITIVE] {
            let Some(r) = rk(n) else { continue };
            let back = if r & 2 != 0 { f64::from((r as i32) >> 2) } else { f64::from_bits(u64::from(r & !3) << 32) };
            let back = if r & 1 != 0 { back / 100.0 } else { back };
            assert_eq!(back.to_bits(), n.to_bits(), "{n}");
        }
        assert!(rk(1.0 / 3.0).is_none(), "a third has no exact RK form");
        assert!(rk(1.5).is_some() && rk(-7.0).is_some());
    }

    #[test]
    fn a_spilling_formula_is_written_as_a_dynamic_array() {
        let mut wb = Workbook::new();
        let s = wb.sheet_mut(0).unwrap();
        s.set_value(CellRef::new(0, 0), Value::Number(1.0));
        s.set_value(CellRef::new(1, 0), Value::Number(2.0));
        let mut c = Cell::formula(Formula::new("A1:A2*10"));
        c.value = Value::Number(10.0);
        s.cells.set(CellRef::new(0, 2), c);
        s.spill_ranges.insert(CellRef::new(0, 2), RangeRef::new(CellRef::new(0, 2), CellRef::new(1, 2)));
        s.spill.insert(CellRef::new(1, 2), Value::Number(20.0));
        assert!(losses(&wb).is_empty(), "{:?}", losses(&wb));
        let back = round_trip(&wb);
        let f = back.sheets[0].cell(CellRef::new(0, 2)).and_then(|c| c.formula.clone()).expect("formula kept");
        assert_eq!(f.text, "A1:A2*10");
        assert!(f.dynamic && f.array.is_none(), "read back as a dynamic array, not a legacy one");
    }

    #[test]
    fn an_empty_workbook_read_from_xlsx_has_no_losses() {
        let back = crate::read_xlsx(&crate::write_xlsx(&Workbook::new()).expect("write xlsx")).expect("read xlsx").0;
        assert!(losses(&back).is_empty(), "{:?}", losses(&back));
    }

    #[test]
    fn workbook_settings_round_trip() {
        let mut wb = Workbook::new();
        wb.date_system = DateSystem::D1904;
        wb.calc.mode = CalcMode::Manual;
        wb.calc.iterative = true;
        wb.calc.set_max_iterations(42);
        wb.sheet_mut(0).unwrap().set_value(CellRef::new(0, 0), Value::Number(1.0));
        let back = round_trip(&wb);
        assert_eq!(back.date_system, DateSystem::D1904);
        assert_eq!(back.calc.mode, CalcMode::Manual);
        assert!(back.calc.iterative);
        assert_eq!(back.calc.max_iterations, 42);
    }

    #[test]
    fn a_name_that_cannot_be_written_is_listed_and_so_is_one_using_it() {
        let mut wb = Workbook::new();
        let name = |n: &str, f: &str| DefinedName { name: n.into(), scope: None, formula: f.into(), comment: String::new(), hidden: false };
        wb.names.push(name("Fn", "LAMBDA(x,x+1)"));
        wb.names.push(name("Uses", "Fn*2"));
        wb.names.push(name("Plain", "Sheet1!$A$1"));
        wb.sheet_mut(0).unwrap().set_value(CellRef::new(0, 0), Value::Number(1.0));
        assert_eq!(losses(&wb), vec!["Some defined names".to_string()]);
        let back = round_trip(&wb);
        let names: Vec<&str> = back.names.iter().map(|n| n.name.as_str()).collect();
        assert_eq!(names, vec!["Plain"]);
    }
}
