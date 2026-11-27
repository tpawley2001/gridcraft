//! Data-only OpenDocument Spreadsheet import. Formula caches become constants; cell styles and
//! other ODF features are deliberately not translated, except each sheet's page setup and
//! header/footer from its master page (`ods_page`). All fixtures are authored in Rust.
//! Format reference: ODF 1.3, part 3, sections 6.1 and 9.1:
//! <https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part3-schema/OpenDocument-v1.3-os-part3-schema.html>.

use std::collections::HashSet;
use std::io::{Cursor, Read};
use std::sync::Arc;

use gridcraft_core::date::{days_in_month, serial_from_ymd};
use gridcraft_core::{CellError, CellRef, DateSystem, MAX_COLS, MAX_ROWS, RangeRef, Value};
use gridcraft_model::{Cell, DefinedName, LineInfo, NumFmt, Sheet, StyleId, Visibility, Workbook};
use quick_xml::NsReader;
use quick_xml::XmlVersion;
use quick_xml::events::{BytesStart, Event};
use quick_xml::name::ResolveResult;

use crate::package::{MAX_ENTRIES, Package};
use crate::{IoError, ReadReport};

const MIME: &[u8] = b"application/vnd.oasis.opendocument.spreadsheet";
const OFFICE: &[u8] = b"urn:oasis:names:tc:opendocument:xmlns:office:1.0";
const TABLE: &[u8] = b"urn:oasis:names:tc:opendocument:xmlns:table:1.0";
const TEXT: &[u8] = b"urn:oasis:names:tc:opendocument:xmlns:text:1.0";
const CALC_EXT: &[u8] = b"urn:org:documentfoundation:names:experimental:calc:xmlns:calcext:1.0";
const MANIFEST: &[u8] = b"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0";
const MAX_CELLS: u64 = 1_000_000;
const MAX_MERGES: u64 = 100_000;
const MAX_CELL_TEXT: usize = 1024 * 1024;
const MAX_TEXT: u64 = 64 * 1024 * 1024;
const MAX_SHEETS: usize = 1024;
const MAX_NAMES: usize = 10_000;
/// An empty row run past the last row with content, or the part of a column run past the last
/// column with content, longer than this is not stored line by line (writers repeat a styled
/// run to the sheet edge).
const MAX_TRAILING_LINES: u32 = 1024;

const MAX_MANIFEST: u64 = 1024 * 1024;

/// Decides from the package itself whether it is an ODS file. A present `mimetype` entry must be
/// exactly the spreadsheet type; ODF 1.2 Part 3 §3.3 makes the entry optional, and without it
/// §4 gives the package type through the manifest's root (`full-path="/"`) file entry.
/// Looking at a filename or at arbitrary bytes inside the archive is not sufficient.
pub(crate) fn is_ods_package(bytes: &[u8]) -> bool {
    let Ok(mut zip) = zip::ZipArchive::new(Cursor::new(bytes)) else { return false };
    if zip.len() > MAX_ENTRIES {
        return false;
    }
    if zip.index_for_name("mimetype").is_some() {
        let Ok(mut file) = zip.by_name("mimetype") else { return false };
        if file.size() != MIME.len() as u64 {
            return false;
        }
        let mut value = Vec::new();
        return (&mut file).take(MIME.len() as u64 + 1).read_to_end(&mut value).is_ok() && value == MIME;
    }
    if zip.index_for_name("content.xml").is_none() {
        return false;
    }
    let Ok(mut file) = zip.by_name("META-INF/manifest.xml") else { return false };
    if file.size() > MAX_MANIFEST {
        return false;
    }
    let mut manifest = Vec::new();
    if (&mut file).take(MAX_MANIFEST + 1).read_to_end(&mut manifest).is_err() || manifest.len() as u64 > MAX_MANIFEST {
        return false;
    }
    manifest_declares_spreadsheet(&manifest)
}

/// True when a `manifest:file-entry` directly under the root has `full-path="/"` and the
/// spreadsheet media type. Namespaces are resolved, so any prefix works.
fn manifest_declares_spreadsheet(bytes: &[u8]) -> bool {
    let mut reader = NsReader::from_reader(bytes);
    let mut depth = 0usize;
    loop {
        let Ok(event) = reader.read_event() else { return false };
        match &event {
            Event::Start(e) | Event::Empty(e) => {
                let (ns, name) = reader.resolver_mut().resolve_element(e.name());
                if depth == 1 && is_ns(ns, MANIFEST) && name.as_ref() == b"file-entry" {
                    let path = attr(&mut reader, e, MANIFEST, b"full-path");
                    let media = attr(&mut reader, e, MANIFEST, b"media-type");
                    if let (Ok(Some(path)), Ok(Some(media))) = (path, media)
                        && path == "/"
                    {
                        return media.as_bytes() == MIME;
                    }
                }
                if matches!(event, Event::Start(_)) {
                    depth += 1;
                    if depth > crate::xml::MAX_DEPTH {
                        return false;
                    }
                }
            }
            Event::End(_) => depth = depth.saturating_sub(1),
            Event::DocType(_) | Event::Eof => return false,
            _ => {}
        }
    }
}

/// Imports ODS sheets, typed values, displayed text and merges. Cached formula results are
/// imported as constants, so editing their inputs does not recalculate the original formula.
/// Always inspect the returned warnings. Saving to ODS is not supported.
pub fn read_ods(bytes: &[u8]) -> Result<(Workbook, ReadReport), IoError> {
    read_ods_with(bytes, &|_| true)
}

/// [`read_ods`], keeping a formula only when every function it calls passes `known_function`.
/// The engine passes the calculator's own list (this crate can't see it: format crates sit
/// beside `calc`); bare [`read_ods`] accepts every function name.
pub fn read_ods_with(bytes: &[u8], known_function: &dyn Fn(&str) -> bool) -> Result<(Workbook, ReadReport), IoError> {
    let mut package = Package::open(bytes)?;
    if !is_ods_package(bytes) {
        return Err(IoError::Format("missing or invalid ODS mimetype or manifest media type".into()));
    }
    if let Some(manifest) = package.read("META-INF/manifest.xml")? {
        check_manifest(&manifest)?;
    }
    let content = package.read("content.xml")?.ok_or_else(|| IoError::Format("ODS content.xml is missing".into()))?;
    let mut import = Import::new();
    import.lines = crate::ods_page::content_line_styles(&content);
    import.parse(&content)?;
    import.name_sheets();
    import.settle_formulas(known_function);
    if import.wb.sheets.is_empty() {
        return Err(IoError::Format("ODS contains no worksheets".into()));
    }
    hide_sheets(&crate::ods_page::content_hidden_table_styles(&content), &import.table_styles, &mut import.wb);
    // Page setup is optional: a missing styles.xml changes nothing, an unreadable one warns.
    match package.read_optional_limited("styles.xml", crate::ods_page::MAX_STYLES_PART) {
        Ok(Some(styles)) => {
            let content_styles = crate::ods_page::content_table_styles(&content);
            crate::ods_page::apply(&styles, &content_styles, &import.table_styles, &mut import.wb, &mut import.report);
        }
        Ok(None) => {}
        Err(_) => crate::ods_page::warn(&mut import.report),
    }
    for part in package.checksum_failures() {
        import.report.warn(crate::package::checksum_warning(part));
    }
    Ok((import.wb, import.report))
}

/// Hides each sheet whose table style is in `hidden` (ODF has no "very hidden" state). One sheet
/// stays visible (the first, when every sheet is hidden), and the active sheet is a visible one.
fn hide_sheets(hidden: &HashSet<String>, table_styles: &[Option<String>], wb: &mut Workbook) {
    if hidden.is_empty() {
        return;
    }
    for (sheet, style) in wb.sheets.iter_mut().zip(table_styles) {
        if style.as_ref().is_some_and(|s| hidden.contains(s)) {
            Arc::make_mut(sheet).visibility = Visibility::Hidden;
        }
    }
    let first_visible = match wb.sheets.iter().position(|s| s.visibility == Visibility::Visible) {
        Some(i) => i,
        None => {
            let Some(first) = wb.sheets.first_mut() else { return };
            Arc::make_mut(first).visibility = Visibility::Visible;
            0
        }
    };
    if wb.sheets.get(wb.active_sheet()).is_none_or(|s| s.visibility != Visibility::Visible) {
        wb.set_active_sheet(first_visible);
    }
}

fn is_ns(ns: ResolveResult<'_>, expected: &[u8]) -> bool {
    matches!(ns, ResolveResult::Bound(n) if n.as_ref() == expected)
}

fn attr(reader: &mut NsReader<&[u8]>, e: &BytesStart<'_>, ns: &[u8], name: &[u8]) -> Result<Option<String>, IoError> {
    let mut found = None;
    for a in e.attributes() {
        let a = a.map_err(|e| IoError::Xml(e.to_string()))?;
        let (resolved, local) = reader.resolver_mut().resolve_attribute(a.key);
        if is_ns(resolved, ns) && local.as_ref() == name {
            let value = a.normalized_value(XmlVersion::Explicit1_0).map_err(|e| IoError::Xml(e.to_string()))?;
            if value.len() > MAX_CELL_TEXT {
                return Err(IoError::TooLarge("ODS attribute exceeds 1 MiB".into()));
            }
            found = Some(value.into_owned());
        }
    }
    Ok(found)
}

fn positive(value: Option<String>, default: u32, limit: u32) -> Result<u32, IoError> {
    let n = match value {
        Some(s) => s.parse::<u32>().map_err(|_| IoError::Format("invalid ODS repeat or span count".into()))?,
        None => default,
    };
    if n == 0 || n > limit {
        return Err(IoError::TooLarge("ODS repeat or span exceeds worksheet bounds".into()));
    }
    Ok(n)
}

fn xml_error(e: impl std::fmt::Display) -> IoError {
    IoError::Xml(format!("ODS: {e}"))
}

fn check_manifest(bytes: &[u8]) -> Result<(), IoError> {
    let mut reader = NsReader::from_reader(bytes);
    let mut depth = 0usize;
    let mut root_seen = false;
    loop {
        let event = reader.read_event().map_err(xml_error)?;
        match &event {
            Event::Start(e) | Event::Empty(e) => {
                let (ns, name) = reader.resolver_mut().resolve_element(e.name());
                if is_ns(ns.clone(), MANIFEST) && name.as_ref() == b"encryption-data" {
                    return Err(IoError::Format("encrypted ODS files are not supported".into()));
                }
                if depth == 0 {
                    if root_seen || !is_ns(ns, MANIFEST) || name.as_ref() != b"manifest" {
                        return Err(xml_error("expected one manifest:manifest root"));
                    }
                    root_seen = true;
                }
                if matches!(event, Event::Start(_)) {
                    depth += 1;
                    if depth > crate::xml::MAX_DEPTH {
                        return Err(xml_error("manifest nested too deeply"));
                    }
                }
            }
            Event::End(_) => depth = depth.checked_sub(1).ok_or_else(|| xml_error("unexpected manifest closing element"))?,
            Event::DocType(_) => return Err(xml_error("DOCTYPE is not supported")),
            Event::Eof => break,
            _ => {}
        }
    }
    if !root_seen || depth != 0 {
        return Err(xml_error("incomplete manifest"));
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tag {
    Document,
    Body,
    Spreadsheet,
    Table,
    Rows,
    Row,
    /// `table:table-column-group` / `table:table-header-columns` / `table:table-columns`.
    Columns,
    Column,
    Cell,
    Covered,
    /// `table:named-range` / `table:named-expression`.
    Name,
    Paragraph,
    Inline,
    Space,
    Tab,
    Break,
    Other,
}

fn tag(reader: &mut NsReader<&[u8]>, e: &BytesStart<'_>) -> Tag {
    let (ns, name) = reader.resolver_mut().resolve_element(e.name());
    let local = name.as_ref();
    if is_ns(ns.clone(), OFFICE) {
        return match local {
            b"document-content" => Tag::Document,
            b"body" => Tag::Body,
            b"spreadsheet" => Tag::Spreadsheet,
            _ => Tag::Other,
        };
    }
    if is_ns(ns.clone(), TABLE) {
        return match local {
            b"table" => Tag::Table,
            b"table-row-group" | b"table-header-rows" | b"table-rows" => Tag::Rows,
            b"table-row" => Tag::Row,
            b"table-column-group" | b"table-header-columns" | b"table-columns" => Tag::Columns,
            b"table-column" => Tag::Column,
            b"table-cell" => Tag::Cell,
            b"covered-table-cell" => Tag::Covered,
            b"named-range" | b"named-expression" => Tag::Name,
            _ => Tag::Other,
        };
    }
    if is_ns(ns, TEXT) {
        return match local {
            b"p" | b"h" => Tag::Paragraph,
            b"span" | b"a" | b"meta" | b"meta-field" | b"ruby" | b"ruby-base" => Tag::Inline,
            b"s" => Tag::Space,
            b"tab" => Tag::Tab,
            b"line-break" => Tag::Break,
            _ => Tag::Other,
        };
    }
    Tag::Other
}

struct SheetDraft {
    sheet: Sheet,
    depth: usize,
    row: u32,
    /// The table's `table:style-name` (its table style names the master page).
    style: Option<String>,
    /// The next `table:table-column` index.
    col: u32,
    /// Column runs with a width or hidden, applied when the table ends.
    col_runs: Vec<LineRun>,
    /// Empty row runs with a height or hidden, kept until a later row has content.
    empty_row_runs: Vec<LineRun>,
    /// The last column holding content or a merge.
    last_col: Option<u32>,
}
/// Consecutive rows or columns sharing one size and visibility.
struct LineRun {
    start: u32,
    count: u32,
    info: LineInfo,
}
struct RowDraft {
    depth: usize,
    repeat: u32,
    col: u32,
    cells: Vec<RepeatedCell>,
    /// Size and visibility from the row's style and `table:visibility`; `None` when default.
    info: Option<LineInfo>,
}
struct RepeatedCell {
    col: u32,
    repeat: u32,
    width: u32,
    height: u32,
    cell: Cell,
}
struct CellDraft {
    depth: usize,
    repeat: u32,
    width: u32,
    height: u32,
    covered: bool,
    kind: Option<String>,
    raw: Option<String>,
    formula: bool,
    /// The `table:formula` text, when the cell has one.
    formula_text: Option<String>,
    /// `table:number-matrix-columns-spanned` / `-rows-spanned` (columns, rows): the cell anchors
    /// an array (matrix) formula over that range. `None` when neither attribute is present.
    matrix: Option<(u32, u32)>,
    text: String,
    paragraph: Option<usize>,
    paragraphs: usize,
    paragraph_started: bool,
    pending_space: bool,
}
struct Import {
    wb: Workbook,
    report: ReadReport,
    stack: Vec<Tag>,
    sheet: Option<SheetDraft>,
    row: Option<RowDraft>,
    cell: Option<CellDraft>,
    cells: u64,
    merges: u64,
    text: u64,
    formats: Vec<(&'static str, StyleId)>,
    spreadsheet_seen: bool,
    /// A sheet was renamed on import, so sheet references in formulas could point elsewhere.
    renamed: bool,
    shortened_row_repeat: bool,
    /// Each imported sheet's `table:style-name`, in sheet order.
    table_styles: Vec<Option<String>>,
    /// Column and row styles from the automatic styles.
    lines: crate::ods_page::LineStyles,
}

impl Import {
    /// Names the sheets once all are read, as the XLSX reader does: a sheet whose name is already
    /// valid keeps it, so a name an earlier sheet is repaired to can't take it (#4454).
    fn name_sheets(&mut self) {
        let originals: Vec<String> = self.wb.sheets.iter().map(|s| s.name.clone()).collect();
        let trimmed: Vec<&str> = originals.iter().map(|n| n.trim_matches('\'')).collect();
        let mut names = crate::read::SheetNames::default();
        let owners = names.reserve_valid(trimmed.iter().map(|n| Some(*n)));
        for (i, (sheet, base)) in self.wb.sheets.iter_mut().zip(&trimmed).enumerate() {
            let mut name = names.keep_or_repair(&owners, base, i);
            if name.eq_ignore_ascii_case("History") {
                // Valid in form but reserved by Excel: the first `SheetN` no other sheet has.
                name = (1..).map(|n| format!("Sheet{n}")).find(|n| names.insert(n)).unwrap_or_else(|| "Sheet".into());
            }
            if name != sheet.name {
                self.renamed = true;
                Arc::make_mut(sheet).name = name;
            }
        }
        if self.renamed {
            self.report.warn("Some ODS sheet names were shortened or renamed to valid, unique XLSX sheet names.");
        }
    }

    fn new() -> Self {
        let mut wb = Workbook::new();
        wb.sheets.clear();
        let mut report = ReadReport::default();
        report.warn("ODS import: formulas Excel can read are kept and recalculate; others become their saved results. Source formatting (other than number formats), charts, images and other features are not imported. Save a new .xlsx file; ODS saving is not supported.");
        Self {
            wb,
            report,
            stack: vec![],
            sheet: None,
            row: None,
            cell: None,
            cells: 0,
            merges: 0,
            text: 0,
            formats: vec![],
            spreadsheet_seen: false,
            renamed: false,
            shortened_row_repeat: false,
            table_styles: vec![],
            lines: crate::ods_page::LineStyles::default(),
        }
    }

    fn parse(&mut self, bytes: &[u8]) -> Result<(), IoError> {
        let mut reader = NsReader::from_reader(bytes);
        let mut root_seen = false;
        loop {
            match reader.read_event().map_err(xml_error)? {
                Event::Start(e) => {
                    if self.stack.len() >= crate::xml::MAX_DEPTH {
                        return Err(xml_error("XML nested too deeply"));
                    }
                    if self.stack.is_empty() {
                        if root_seen || tag(&mut reader, &e) != Tag::Document {
                            return Err(xml_error("expected one office:document-content root"));
                        }
                        root_seen = true;
                    }
                    self.start(&mut reader, &e)?;
                }
                Event::Empty(e) => {
                    if self.stack.is_empty() {
                        return Err(xml_error("expected office:document-content with a spreadsheet"));
                    }
                    self.start(&mut reader, &e)?;
                    self.end()?;
                }
                Event::End(_) => self.end()?,
                Event::Text(t) => {
                    let text = t.xml_content(XmlVersion::Explicit1_0).map_err(xml_error)?;
                    if self.stack.is_empty() && !text.trim().is_empty() {
                        return Err(xml_error("text outside the document"));
                    }
                    self.append(&text)?;
                }
                Event::CData(t) => self.append(&t.decode().map_err(xml_error)?)?,
                Event::GeneralRef(r) => {
                    let ch = match r.resolve_char_ref().map_err(xml_error)? {
                        Some(c) => c,
                        None => match &*r {
                            b"amp" => '&',
                            b"lt" => '<',
                            b"gt" => '>',
                            b"apos" => '\'',
                            b"quot" => '"',
                            _ => return Err(xml_error("unsupported XML entity")),
                        },
                    };
                    self.append(ch.encode_utf8(&mut [0; 4]))?;
                }
                Event::DocType(_) => return Err(xml_error("DOCTYPE is not supported")),
                Event::Eof => break,
                _ => {}
            }
        }
        if !root_seen || !self.stack.is_empty() || !self.spreadsheet_seen {
            return Err(xml_error("incomplete ODS document"));
        }
        Ok(())
    }

    fn start(&mut self, reader: &mut NsReader<&[u8]>, e: &BytesStart<'_>) -> Result<(), IoError> {
        let t = tag(reader, e);
        let depth = self.stack.len();
        match t {
            Tag::Spreadsheet if self.stack == [Tag::Document, Tag::Body] => {
                if self.spreadsheet_seen {
                    return Err(xml_error("multiple spreadsheets in one document"));
                }
                self.spreadsheet_seen = true;
            }
            Tag::Table if self.stack == [Tag::Document, Tag::Body, Tag::Spreadsheet] => {
                if self.wb.sheets.len() >= MAX_SHEETS {
                    return Err(IoError::TooLarge("ODS contains more than 1024 sheets".into()));
                }
                // The name as written; `name_sheets` makes it valid once every sheet is read.
                let name = attr(reader, e, TABLE, b"name")?.unwrap_or_default();
                let style = attr(reader, e, TABLE, b"style-name")?;
                self.sheet = Some(SheetDraft {
                    sheet: Sheet::new(name),
                    depth,
                    row: 0,
                    style,
                    col: 0,
                    col_runs: vec![],
                    empty_row_runs: vec![],
                    last_col: None,
                });
            }
            Tag::Name if self.sheet.is_none() && self.stack.starts_with(&[Tag::Document, Tag::Body, Tag::Spreadsheet]) => {
                let name = attr(reader, e, TABLE, b"name")?.unwrap_or_default();
                let formula = match attr(reader, e, TABLE, b"cell-range-address")? {
                    Some(range) => crate::ods_formula::to_excel(&format!("of:=[{range}]")),
                    None => attr(reader, e, TABLE, b"expression")?.and_then(|x| crate::ods_formula::to_excel(&x)),
                };
                let valid = !name.is_empty() && name.len() <= 255 && name.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | '\\'));
                match formula.filter(|f| valid && gridcraft_formula::parse(f).is_ok()) {
                    Some(formula) if self.wb.names.len() < MAX_NAMES && !self.wb.names.iter().any(|n| n.name.eq_ignore_ascii_case(&name)) => {
                        self.wb.names.push(DefinedName { name, scope: None, formula, comment: String::new(), hidden: false });
                    }
                    _ => self.report.warn("Some ODS named ranges couldn't be converted and were left out."),
                }
            }
            Tag::Column
                if self.sheet.as_ref().is_some_and(|s| self.stack.get(s.depth + 1..).is_some_and(|p| p.iter().all(|t| *t == Tag::Columns))) =>
            {
                // Lenient: an unusable repeat counts as one column, as column styles are optional.
                let repeat =
                    attr(reader, e, TABLE, b"number-columns-repeated")?.and_then(|s| s.trim().parse::<u32>().ok()).filter(|n| *n > 0).unwrap_or(1);
                let info = self.line_info(reader, e, false)?;
                if let Some(sheet) = self.sheet.as_mut()
                    && sheet.col < MAX_COLS
                {
                    let count = repeat.min(MAX_COLS - sheet.col);
                    if let Some(info) = info {
                        sheet.col_runs.push(LineRun { start: sheet.col, count, info });
                    }
                    sheet.col += count;
                }
            }
            Tag::Row if self.sheet.as_ref().is_some_and(|s| self.stack.get(s.depth + 1..).is_some_and(|p| p.iter().all(|t| *t == Tag::Rows))) => {
                let repeat = positive(attr(reader, e, TABLE, b"number-rows-repeated")?, 1, u32::MAX)?;
                let info = self.line_info(reader, e, true)?;
                self.row = Some(RowDraft { depth, repeat, col: 0, cells: vec![], info });
            }
            Tag::Cell | Tag::Covered if self.row.as_ref().is_some_and(|r| depth == r.depth + 1) => {
                let kind = if attr(reader, e, CALC_EXT, b"value-type")?.as_deref() == Some("error") {
                    Some("error".into())
                } else {
                    attr(reader, e, OFFICE, b"value-type")?
                };
                let key: &[u8] = match kind.as_deref() {
                    Some("boolean") => b"boolean-value",
                    Some("date") => b"date-value",
                    Some("time") => b"time-value",
                    Some("string" | "error") => b"string-value",
                    _ => b"value",
                };
                let formula_text = attr(reader, e, TABLE, b"formula")?;
                let matrix_cols = attr(reader, e, TABLE, b"number-matrix-columns-spanned")?;
                let matrix_rows = attr(reader, e, TABLE, b"number-matrix-rows-spanned")?;
                let matrix = if matrix_cols.is_some() || matrix_rows.is_some() {
                    Some((positive(matrix_cols, 1, MAX_COLS)?, positive(matrix_rows, 1, MAX_ROWS)?))
                } else {
                    None
                };
                self.cell = Some(CellDraft {
                    depth,
                    repeat: positive(attr(reader, e, TABLE, b"number-columns-repeated")?, 1, u32::MAX)?,
                    width: positive(attr(reader, e, TABLE, b"number-columns-spanned")?, 1, MAX_COLS)?,
                    height: positive(attr(reader, e, TABLE, b"number-rows-spanned")?, 1, MAX_ROWS)?,
                    covered: t == Tag::Covered,
                    kind,
                    raw: attr(reader, e, OFFICE, key)?,
                    formula: formula_text.is_some(),
                    formula_text,
                    matrix,
                    text: String::new(),
                    paragraph: None,
                    paragraphs: 0,
                    paragraph_started: false,
                    pending_space: false,
                });
            }
            Tag::Paragraph if self.cell.as_ref().is_some_and(|c| depth == c.depth + 1) => {
                if let Some(cell) = self.cell.as_mut() {
                    if cell.paragraphs > 0 {
                        push_text(&mut cell.text, "\n")?;
                    }
                    cell.paragraph = Some(depth);
                    cell.paragraphs += 1;
                    cell.paragraph_started = false;
                    cell.pending_space = false;
                }
            }
            Tag::Space | Tag::Tab | Tag::Break if self.captures_text() => {
                let count = if t == Tag::Space {
                    let n = attr(reader, e, TEXT, b"c")?.map(|s| s.parse::<u32>()).transpose().map_err(xml_error)?.unwrap_or(1);
                    if n as usize > MAX_CELL_TEXT {
                        return Err(IoError::TooLarge("ODS repeated spaces exceed 1 MiB".into()));
                    }
                    n
                } else {
                    1
                };
                let value = match t {
                    Tag::Space => " ",
                    Tag::Tab => "\t",
                    _ => "\n",
                };
                if let Some(cell) = self.cell.as_mut() {
                    if cell.pending_space {
                        push_text(&mut cell.text, " ")?;
                        cell.pending_space = false;
                    }
                    cell.paragraph_started = true;
                    if cell.text.len().saturating_add(count as usize) > MAX_CELL_TEXT {
                        return Err(IoError::TooLarge("ODS cell text exceeds 1 MiB".into()));
                    }
                    for _ in 0..count {
                        cell.text.push_str(value);
                    }
                }
            }
            _ => {}
        }
        self.stack.push(t);
        Ok(())
    }

    /// A column's or row's size (from its `table:style-name`) and `table:visibility`
    /// (ODF 1.2 Part 1 §19.666); `None` when both are default.
    fn line_info(&self, reader: &mut NsReader<&[u8]>, e: &BytesStart<'_>, row: bool) -> Result<Option<LineInfo>, IoError> {
        let mut info = LineInfo::default();
        if let Some(style) = attr(reader, e, TABLE, b"style-name")? {
            if row {
                if let Some((px, fixed)) = self.lines.rows.get(&style) {
                    info.size = Some(*px);
                    info.custom = *fixed;
                }
            } else if let Some(px) = self.lines.cols.get(&style) {
                info.size = Some(*px);
            }
        }
        info.hidden = matches!(attr(reader, e, TABLE, b"visibility")?.as_deref(), Some("collapse" | "filter"));
        Ok((info.size.is_some() || info.hidden).then_some(info))
    }

    fn captures_text(&self) -> bool {
        self.cell
            .as_ref()
            .and_then(|c| c.paragraph)
            .is_some_and(|depth| self.stack.get(depth..).is_some_and(|p| p.iter().all(|t| matches!(t, Tag::Paragraph | Tag::Inline))))
    }

    fn append(&mut self, text: &str) -> Result<(), IoError> {
        if self.captures_text()
            && let Some(cell) = self.cell.as_mut()
        {
            // ODF 1.3 section 6.1.2: collapse XML whitespace across inline runs,
            // but expand explicit text:s/tab/line-break elements separately.
            for ch in text.chars() {
                if matches!(ch, ' ' | '\t' | '\n' | '\r') {
                    cell.pending_space = cell.paragraph_started;
                } else {
                    if cell.pending_space {
                        push_text(&mut cell.text, " ")?;
                        cell.pending_space = false;
                    }
                    push_text(&mut cell.text, ch.encode_utf8(&mut [0; 4]))?;
                    cell.paragraph_started = true;
                }
            }
        }
        Ok(())
    }

    fn end(&mut self) -> Result<(), IoError> {
        self.stack.pop().ok_or_else(|| xml_error("unexpected closing element"))?;
        let depth = self.stack.len();
        if let Some(cell) = self.cell.as_mut()
            && cell.paragraph == Some(depth)
        {
            cell.paragraph = None;
        }
        if self.cell.as_ref().is_some_and(|c| c.depth == depth) {
            self.finish_cell()?;
        }
        if self.row.as_ref().is_some_and(|r| r.depth == depth) {
            self.finish_row()?;
        }
        if self.sheet.as_ref().is_some_and(|s| s.depth == depth)
            && let Some(mut sheet) = self.sheet.take()
        {
            finish_lines(&mut sheet);
            self.wb.sheets.push(Arc::new(sheet.sheet));
            self.table_styles.push(sheet.style);
        }
        Ok(())
    }

    fn finish_cell(&mut self) -> Result<(), IoError> {
        let Some(draft) = self.cell.take() else { return Ok(()) };
        let cell = self.convert(&draft);
        let (width, height) = if draft.covered { (1, 1) } else { (draft.width, draft.height) };
        let Some(row) = self.row.as_mut() else { return Ok(()) };
        let kept = !cell.is_blank() || width > 1 || height > 1;
        // Writers pad rows with blank repeats up to their own (possibly wider) sheet edge;
        // blank cells past ours carry no data, so clip them instead of rejecting the file.
        let end = match row.col.checked_add(draft.repeat).filter(|n| *n <= MAX_COLS) {
            Some(end) => end,
            None if !kept => MAX_COLS,
            None => return Err(IoError::TooLarge("ODS row exceeds worksheet width".into())),
        };
        if kept {
            // Charge the text a row keeps before the row is done, so a row of many long cells is
            // refused as it grows; finish_row charges the row's repeats beyond the first.
            if let Value::Text(t) = &cell.value {
                self.text = self.text.saturating_add(u64::from(draft.repeat).saturating_mul(t.len() as u64));
                if self.text > MAX_TEXT {
                    return Err(IoError::TooLarge("ODS expands beyond the import limit (64 MiB of text)".into()));
                }
            }
            row.cells.push(RepeatedCell { col: row.col, repeat: draft.repeat, width, height, cell });
        }
        row.col = end;
        Ok(())
    }

    fn convert(&mut self, draft: &CellDraft) -> Cell {
        let raw = draft.raw.as_deref();
        let mut format = None;
        let value = match draft.kind.as_deref() {
            Some("float" | "percentage" | "currency") => raw.and_then(|s| s.parse::<f64>().ok()).filter(|n| n.is_finite()).map(|n| {
                if draft.kind.as_deref() == Some("percentage") {
                    format = Some("0.00%");
                }
                Value::Number(n)
            }),
            Some("boolean") => match raw {
                Some("true" | "1") => Some(Value::Bool(true)),
                Some("false" | "0") => Some(Value::Bool(false)),
                _ => None,
            },
            Some("string") if raw.is_some() || draft.paragraphs > 0 || !draft.formula => Some(Value::Text(Arc::from(raw.unwrap_or(&draft.text)))),
            Some("void") if !draft.formula => Some(Value::Empty),
            Some("date") => raw.and_then(parse_date).map(|(n, f)| {
                format = Some(f);
                Value::Number(n)
            }),
            Some("time") => raw.and_then(parse_duration).map(|n| {
                format = Some("[h]:mm:ss.000");
                Value::Number(n)
            }),
            // A saved error result: the displayed text, else `office:string-value`. Only the seven
            // classic error texts are mapped; anything else (`Err:502`, a localized name) stays text.
            Some("error") => {
                let text = if draft.text.trim().is_empty() { raw.unwrap_or("") } else { draft.text.as_str() };
                let text = text.trim();
                const CLASSIC: [CellError; 7] =
                    [CellError::Null, CellError::Div0, CellError::Value, CellError::Ref, CellError::Name, CellError::Num, CellError::NA];
                CLASSIC.into_iter().find(|e| e.as_str().eq_ignore_ascii_case(text)).map(Value::Error)
            }
            None if !draft.formula => Some(if draft.text.is_empty() { Value::Empty } else { Value::Text(Arc::from(draft.text.as_str())) }),
            _ => None,
        };
        let value = value.unwrap_or_else(|| {
            self.report.warn("Some ODS values or formula caches were unsupported or missing; their displayed text (or raw value) was kept as text. A formula without either is marked [Unavailable ODS formula result].");
            let text = if !draft.text.is_empty() { draft.text.as_str() } else if let Some(raw) = raw.filter(|_| draft.kind.as_deref() != Some("error")) { raw } else if draft.formula { "[Unavailable ODS formula result]" } else { "[Unsupported ODS value]" };
            Value::Text(Arc::from(text))
        });
        let style = match format {
            Some(code) => match self.formats.iter().find(|(f, _)| *f == code) {
                Some((_, id)) => *id,
                None => {
                    let id = self.wb.styles.derive(StyleId::DEFAULT, |s| s.num_fmt = NumFmt::new(code));
                    self.formats.push((code, id));
                    id
                }
            },
            None => StyleId::DEFAULT,
        };
        let formula = draft
            .formula_text
            .as_deref()
            .and_then(crate::ods_formula::to_excel)
            .map(|text| gridcraft_model::Formula::new(&text))
            .filter(|f| f.expr.is_some())
            .map(|mut f| {
                f.array = self.matrix_range(draft);
                Arc::new(f)
            });
        Cell { style, formula, ..Cell::value(value) }
    }

    /// The range of an array (matrix) formula anchored at the cell being read, clipped to the
    /// sheet. Repeated cells or rows keep a plain formula: one range cannot cover every copy.
    fn matrix_range(&self, draft: &CellDraft) -> Option<RangeRef> {
        let (cols, rows) = draft.matrix?;
        let row = self.row.as_ref().filter(|r| r.repeat == 1)?;
        let sheet = self.sheet.as_ref()?;
        if draft.repeat != 1 || draft.covered || row.col >= MAX_COLS || sheet.row >= MAX_ROWS {
            return None;
        }
        let anchor = CellRef::new(sheet.row, row.col);
        let last_col = row.col.saturating_add(cols.saturating_sub(1)).min(MAX_COLS - 1);
        let last_row = sheet.row.saturating_add(rows.saturating_sub(1)).min(MAX_ROWS - 1);
        Some(RangeRef::new(anchor, CellRef::new(last_row, last_col)))
    }

    /// Keeps a formula only where recalculating it can reproduce the saved result: functions this
    /// app knows, names the file defined and no renamed sheets. Others fall back to their value.
    fn settle_formulas(&mut self, known: &dyn Fn(&str) -> bool) {
        let names: Vec<String> = self.wb.names.iter().map(|n| n.name.to_ascii_uppercase()).collect();
        let renamed = self.renamed;
        let mut dropped = false;
        let mut arrays: Vec<RangeRef> = Vec::new();
        // Cells cleared inside array ranges, all sheets together (overlapping ranges repeat work).
        let mut budget = MAX_CELLS;
        for sheet in &mut self.wb.sheets {
            let positions: Vec<CellRef> = sheet.cells.iter().filter(|(_, c)| c.formula.is_some()).map(|(p, _)| p).collect();
            for pos in positions {
                let Some(cell) = sheet.cells.get(pos) else { continue };
                let keep = !renamed
                    && cell.formula.as_ref().and_then(|f| f.expr.as_deref()).is_some_and(|e| crate::ods_formula::is_supported(e, &names, known));
                if !keep {
                    let value = Cell { formula: None, ..cell.clone() };
                    Arc::make_mut(sheet).cells.set(pos, value);
                    dropped = true;
                } else if let Some(range) = cell.formula.as_ref().and_then(|f| f.array).filter(|r| !r.is_single()) {
                    arrays.push(range);
                }
            }
            // The cached values inside a kept array formula's range give way to the formula, which
            // fills them again (as the .xlsx reader does); a stored value there would block it.
            for range in arrays.drain(..) {
                let covered: Vec<CellRef> = sheet
                    .cells
                    .iter_range(range)
                    .filter(|(p, c)| *p != range.start && c.formula.is_none())
                    .take(usize::try_from(budget).unwrap_or(usize::MAX))
                    .map(|(p, _)| p)
                    .collect();
                budget = budget.saturating_sub(covered.len() as u64);
                for pos in covered {
                    let Some(cell) = sheet.cells.get(pos) else { continue };
                    let blank = Cell { style: cell.style, ..Cell::value(Value::Empty) };
                    if blank.style == StyleId::DEFAULT {
                        Arc::make_mut(sheet).cells.remove(pos);
                    } else {
                        Arc::make_mut(sheet).cells.set(pos, blank);
                    }
                }
            }
        }
        if dropped {
            self.report.warn("Some ODS formulas use features this app can't recalculate; those cells keep their saved results.");
        }
    }

    fn finish_row(&mut self) -> Result<(), IoError> {
        let Some(mut row) = self.row.take() else { return Ok(()) };
        let Some(sheet) = self.sheet.as_mut() else { return Ok(()) };
        // Blank trailing row repeats past the sheet edge (e.g. from larger-sheet writers) are clipped.
        let end = match sheet.row.checked_add(row.repeat).filter(|n| *n <= MAX_ROWS) {
            Some(end) => end,
            None if row.cells.is_empty() => MAX_ROWS,
            None if sheet.row < MAX_ROWS && row.cells.iter().any(|entry| !entry.cell.is_blank()) => {
                // A valued row whose repeat exceeds the grid is read once, as in Excel.
                row.repeat = 1;
                if !self.shortened_row_repeat {
                    self.report.warn("Some ODS rows repeated past the last worksheet row were read once.");
                    self.shortened_row_repeat = true;
                }
                sheet.row.saturating_add(1)
            }
            None => return Err(IoError::TooLarge("ODS exceeds worksheet height".into())),
        };
        // Row sizes: an empty run waits until a later row has content (a long trailing one is
        // then dropped by `finish_lines`); a row with content flushes the runs before it.
        let count = end.saturating_sub(sheet.row);
        if row.cells.is_empty() {
            if let Some(info) = row.info.filter(|_| count > 0) {
                sheet.empty_row_runs.push(LineRun { start: sheet.row, count, info });
            }
        } else {
            for run in std::mem::take(&mut sheet.empty_row_runs) {
                set_lines(&mut sheet.sheet.rows, run.start, run.count, run.info);
            }
            if let Some(info) = row.info {
                set_lines(&mut sheet.sheet.rows, sheet.row, count, info);
            }
        }
        for entry in row.cells {
            let count = u64::from(entry.repeat) * u64::from(row.repeat);
            if !entry.cell.is_blank() {
                self.cells = self.cells.saturating_add(count);
                if let Value::Text(t) = &entry.cell.value {
                    let repeats = count.saturating_sub(u64::from(entry.repeat));
                    self.text = self.text.saturating_add(repeats.saturating_mul(t.len() as u64));
                }
            }
            let merged = entry.width > 1 || entry.height > 1;
            if merged {
                self.merges = self.merges.saturating_add(count);
            }
            if self.cells > MAX_CELLS || self.merges > MAX_MERGES || self.text > MAX_TEXT {
                return Err(IoError::TooLarge("ODS expands beyond the import limit (1 million cells, 100000 merges or 64 MiB of text)".into()));
            }
            let last_col = entry.col.checked_add(entry.repeat - 1).and_then(|c| c.checked_add(entry.width - 1));
            let last_row = end.checked_add(entry.height - 1);
            if last_col.is_none_or(|c| c >= MAX_COLS) || last_row.is_none_or(|r| r > MAX_ROWS) {
                return Err(IoError::TooLarge("ODS merged cell exceeds worksheet bounds".into()));
            }
            if merged && ((entry.repeat > 1 && entry.width > 1) || (row.repeat > 1 && entry.height > 1)) {
                return Err(IoError::Format("repeated ODS cells have overlapping merges".into()));
            }
            if let Some(c) = last_col {
                sheet.last_col = Some(sheet.last_col.map_or(c, |l| l.max(c)));
            }
            for r in sheet.row..end {
                for c in entry.col..entry.col + entry.repeat {
                    let pos = CellRef::new(r, c);
                    if !entry.cell.is_blank() {
                        sheet.sheet.cells.set(pos, entry.cell.clone());
                    }
                    if merged {
                        sheet.sheet.merges.push(RangeRef::new(pos, CellRef::new(r + entry.height - 1, c + entry.width - 1)));
                    }
                }
            }
        }
        sheet.row = end;
        Ok(())
    }
}

/// Stores `info` for `count` lines from `start`, clipped to `MAX_ROWS` (row and column indexes
/// both fit below it).
fn set_lines(lines: &mut std::collections::BTreeMap<u32, LineInfo>, start: u32, count: u32, info: LineInfo) {
    let end = start.saturating_add(count).min(MAX_ROWS);
    for i in start..end {
        lines.insert(i, info);
    }
}

/// Applies a finished table's line runs: short trailing empty row runs, and column runs (those
/// reaching past the last column with content stop there when long, the rest setting the default width).
fn finish_lines(draft: &mut SheetDraft) {
    for run in std::mem::take(&mut draft.empty_row_runs) {
        if run.count <= MAX_TRAILING_LINES {
            set_lines(&mut draft.sheet.rows, run.start, run.count, run.info);
        }
    }
    // The first column past the content (0 when the sheet has none).
    let content_end = draft.last_col.map_or(0, |c| c.saturating_add(1));
    for run in std::mem::take(&mut draft.col_runs) {
        let end = run.start.saturating_add(run.count).min(MAX_COLS);
        let split = content_end.max(run.start).min(end);
        set_lines(&mut draft.sheet.cols, run.start, split.saturating_sub(run.start), run.info);
        let beyond = end.saturating_sub(split);
        if beyond > MAX_TRAILING_LINES {
            if let Some(px) = run.info.size {
                draft.sheet.default_col_width = px;
            }
        } else {
            set_lines(&mut draft.sheet.cols, split, beyond, run.info);
        }
    }
}

fn push_text(out: &mut String, text: &str) -> Result<(), IoError> {
    if out.len().saturating_add(text.len()) > MAX_CELL_TEXT {
        return Err(IoError::TooLarge("ODS cell text exceeds 1 MiB".into()));
    }
    out.push_str(text);
    Ok(())
}

/// Support unzoned ISO calendar dates and times. A timezone, invalid date or out-of-range
/// calendar year remains text; never silently discard an offset or roll an invalid date.
fn parse_date(s: &str) -> Option<(f64, &'static str)> {
    let (date, time) = s.split_once('T').map_or((s, None), |(d, t)| (d, Some(t)));
    if date.len() != 10 || date.get(4..5)? != "-" || date.get(7..8)? != "-" {
        return None;
    }
    let year: i32 = digits(date.get(..4)?)?.parse().ok()?;
    let month: u32 = digits(date.get(5..7)?)?.parse().ok()?;
    let day: u32 = digits(date.get(8..10)?)?.parse().ok()?;
    if !(1900..=9999).contains(&year) || !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
        return None;
    }
    let Some(time) = time else { return Some((serial_from_ymd(DateSystem::D1900, year.into(), month.into(), day.into())?, "yyyy-mm-dd")) };
    let mut parts = time.split(':');
    let h = parts.next()?;
    let m = parts.next()?;
    let sec = parts.next()?;
    if parts.next().is_some() || h.len() != 2 || m.len() != 2 || sec.split('.').next()?.len() != 2 {
        return None;
    }
    let h: u32 = digits(h)?.parse().ok()?;
    let m: u32 = digits(m)?.parse().ok()?;
    let sec = decimal(sec)?;
    // XML Schema allows 24:00:00 (any zero fraction) for the midnight that ends the day: take the
    // next calendar day, then convert it like any other date.
    let (year, month, day, h) = if h == 24 && m == 0 && sec == 0.0 {
        let (year, month, day) = if day < days_in_month(year, month) {
            (year, month, day + 1)
        } else if month < 12 {
            (year, month + 1, 1)
        } else {
            (year.checked_add(1).filter(|y| *y <= 9999)?, 1, 1)
        };
        (year, month, day, 0)
    } else {
        (year, month, day, h)
    };
    if h >= 24 || m >= 60 || sec >= 60.0 {
        return None;
    }
    let day = serial_from_ymd(DateSystem::D1900, year.into(), month.into(), day.into())?;
    Some((day + (h as f64 * 3600.0 + m as f64 * 60.0 + sec) / 86400.0, "yyyy-mm-dd hh:mm:ss.000"))
}

fn digits(s: &str) -> Option<&str> {
    (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())).then_some(s)
}
fn decimal(s: &str) -> Option<f64> {
    match s.split_once('.') {
        Some((a, b)) => {
            digits(a)?;
            digits(b)?;
        }
        None => {
            digits(s)?;
        }
    }
    s.parse::<f64>().ok().filter(|n| n.is_finite())
}

/// A bounded ISO day/time duration. Calendar years/months cannot be represented as days.
fn parse_duration(s: &str) -> Option<f64> {
    let (negative, s) = s.strip_prefix('-').map_or((false, s), |s| (true, s));
    let mut rest = s.strip_prefix('P')?;
    let mut total = 0.0;
    let mut any = false;
    if let Some((days, tail)) = rest.split_once('D') {
        total += digits(days)?.parse::<f64>().ok()? * 86400.0;
        rest = tail;
        any = true;
    }
    if let Some(mut time) = rest.strip_prefix('T') {
        let mut time_any = false;
        for (unit, factor) in [('H', 3600.0), ('M', 60.0), ('S', 1.0)] {
            if let Some((n, tail)) = time.split_once(unit) {
                let value = if unit == 'S' { decimal(n)? } else { digits(n)?.parse::<f64>().ok()? };
                total += value * factor;
                time = tail;
                time_any = true;
            }
        }
        if !time.is_empty() || !time_any {
            return None;
        }
        any = true;
    } else if !rest.is_empty() {
        return None;
    }
    let days = total / 86400.0;
    (any && days.is_finite() && days <= 2_958_465.0).then_some(if negative { -days } else { days })
}
