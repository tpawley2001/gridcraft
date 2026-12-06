//! Reading worksheet parts.

use std::collections::HashMap;
use std::sync::Arc;

use crate::IoError;
use crate::fmla::{from_file, unwrap_google_sheets};
use crate::package::Rel;
use crate::read::Ctx;
use crate::styles::read_color;
use crate::tables::{col_width_to_px, paper_name, pt_to_px};
use crate::xml::{self, El};
use gridcraft_core::date::{serial_from_ymd, time_fraction};
use gridcraft_core::{CellError, CellRef, DateSystem, MAX_COLS, MAX_ROWS, PictureSizing, RangeRef, Value};
use gridcraft_formula::Expr;
use gridcraft_model::{
    AutoFilter, Cell, CellPicture, CfOperator, CfRule, CfValueKind, Comment, CondFormat, EditRange, ErrorStyle, FilterCriterion, Formula, Hyperlink,
    LineInfo, NoteBox, NoteCorner, Orientation, PageOrder, PasswordHash, Sheet, SheetProtection, Sparkline, SparklineAxis, SparklineEmpty,
    SparklineGroup, SparklineKind, Style, Table, TableColumn, TotalsFn, Validation, ValidationKind, XmlColumnPr,
};

mod parts;
mod rules;

pub(crate) use parts::{NOTE_FILL_ATTRS, NOTE_RUN_PROPS, NotePictures, TABLE_COMMENT_MAX, read_note_shapes, read_threaded};
pub use parts::{read_autofilter, read_table};
use parts::{read_comments, read_hyperlinks, read_query_table};
use rules::{read_cf, read_validation, read_x14_cf};

/// The quoted-item form (`x12ac:list`, `Validation::list_quoted`) of a literal list's choices, or
/// `None` when no choice contains a comma and the plain comma-joined list says it all. A choice
/// with a comma, a quote or leading/trailing whitespace is quoted, with its quotes doubled.
pub(crate) fn quoted_list(items: &[&str]) -> Option<String> {
    if !items.iter().any(|item| item.contains(',')) {
        return None;
    }
    let quoted: Vec<String> = items
        .iter()
        .map(|item| {
            let edge = item.starts_with(char::is_whitespace) || item.ends_with(char::is_whitespace);
            if edge || item.contains([',', '"']) { format!("\"{}\"", item.replace('"', "\"\"")) } else { (*item).to_string() }
        })
        .collect();
    Some(quoted.join(","))
}

struct Shared {
    anchor: CellRef,
    expr: Option<Expr>,
    text: String,
    unwrapped: bool,
    /// Approximate bytes one dependent cell costs (its printed text plus its expression tree);
    /// what exceeds [`SHARED_FORMULA_FREE_COST`] is charged against [`MAX_SHARED_FORMULA_BYTES`].
    cost: u64,
}

/// What one sheet's hyperlinks have copied so far, across all its `<hyperlinks>` blocks.
#[derive(Default)]
struct LinkBudget {
    cells: u64,
    bytes: u64,
}

#[derive(Default)]
struct RowState {
    next_row: u32,
    shared: HashMap<u32, Shared>,
    /// Empty cells with an explicit style (`s`) that maps to the default format. Rows come before
    /// the sheet's column formats are known, so whether they override one is decided at the end.
    default_resets: Vec<CellRef>,
    /// Dynamic-array spill ranges and legacy array ranges: cached values inside them (other than
    /// the anchor) are not stored, so the formula can fill them again.
    dynamic: Vec<RangeRef>,
    /// Cells inside the ranges above, for a cap before a pathological sheet proves it itself.
    dynamic_cells: u64,
    /// Row-membership checks served so far, for the work cap above.
    dynamic_checks: u64,
    /// The cell being read lost its shared formula to a copy limit: its cached value is kept, even
    /// inside an array range (where a formula's cached values otherwise give way to the spill).
    shared_copy_refused: bool,
    dropped: u64,
    rows: u64,
    /// Cells and row properties read again where one was already read (see `read_row`).
    repeated: u64,
    /// Cells placed out of column order or in another row's element.
    elsewhere: u64,
    /// The furthest cell read so far, in row-major order.
    furthest: Option<CellRef>,
    /// One bit per column: the columns of its own row the row elements read since the row number
    /// last changed have held.
    seen: Vec<u64>,
    /// The row number of the row elements whose cells `seen` holds.
    seen_row: Option<u32>,
    /// How many of `seen`'s words, from the first, may hold a bit.
    seen_words: usize,
    /// Cell texts longer than Excel allows, counted as they are read (see `read_cell`).
    long: u64,
}

/// What a worksheet's streamed elements may hold: a row its cells and an extension list, without
/// a count (a row longer than the grid is wide is placed as before, its extra cells dropped by the
/// row reader with their own warning). `sheetFormatPr` holds none the schema knows.
const ROW_CHILDREN: &[(&str, usize)] = &[("c", usize::MAX), ("extLst", usize::MAX)];

/// The known dynamic range `pos` lies in, when it isn't the range's anchor: the cell's cached
/// value gives way to the formula that will fill it (or, for a Python cell, becomes its
/// result). Charges every scanned range against one work budget, then gives up consulting the
/// ranges at all: the worst kind of file may then import a few cached spill values, but it
/// never stalls the whole import.
fn dynamic_range(st: &mut RowState, pos: CellRef) -> Option<RangeRef> {
    if st.dynamic_checks > MAX_DYNAMIC_CHECKS || st.dynamic.is_empty() {
        return None;
    }
    let ranges = st.dynamic.len();
    let hit = st.dynamic.iter().find(|r| r.contains(pos) && r.start != pos).copied();
    st.dynamic_checks = st.dynamic_checks.saturating_add(ranges as u64);
    hit
}

/// Records a dynamic-array range, so its cells outside the anchor import as empty and the
/// formula fills them again. Repeated identical anchors (a damaged or hostile sheet may repeat
/// the same record) are recorded once, and count and area are capped: every later cell inside
/// known range territory pays a scan proportional to what is recorded here.
fn push_dynamic(st: &mut RowState, range: RangeRef) {
    if st.dynamic.contains(&range) {
        return;
    }
    let cells = range.count();
    if st.dynamic.len() >= MAX_DYNAMIC_RANGES || st.dynamic_cells.saturating_add(cells) > MAX_DYNAMIC_CELLS {
        return;
    }
    st.dynamic_cells = st.dynamic_cells.saturating_add(cells);
    st.dynamic.push(range);
}

/// Forgets the range anchored at `pos` (a Python cell whose code the file doesn't hold, which
/// keeps only its cached value): the cached values over the rest of its spill are kept as plain
/// values too, as the file shows them, rather than left for a result that won't come. Charged
/// like [`dynamic_range`]'s scans.
fn forget_dynamic(st: &mut RowState, pos: CellRef) {
    if st.dynamic_checks > MAX_DYNAMIC_CHECKS {
        return;
    }
    st.dynamic_checks = st.dynamic_checks.saturating_add(st.dynamic.len() as u64);
    if let Some(i) = st.dynamic.iter().rposition(|r| r.start == pos) {
        st.dynamic.remove(i);
    }
}

/// Records the spill range of the Python cell read at `pos`, its anchor, when the file declares
/// one that a result can fill: the spill then exists even when the file holds no records for its
/// blank cells. Charged like [`dynamic_range`]'s scans.
fn record_python_spill(st: &mut RowState, sheet: &mut Sheet, pos: CellRef) {
    if st.dynamic_checks > MAX_DYNAMIC_CHECKS {
        return;
    }
    st.dynamic_checks = st.dynamic_checks.saturating_add(st.dynamic.len() as u64);
    let Some(r) = st.dynamic.iter().rev().find(|r| r.start == pos).copied() else { return };
    if r.count() > 1 && r.count() <= gridcraft_model::python::MAX_RESULT_CELLS as u64 {
        sheet.spill_ranges.insert(pos, r);
    }
}

/// Past the scan budget, the cells of a Python spill read afterwards were kept as plain cells, not
/// as its spilled values, and a result rebuilt over them would block itself. Every Python spill of
/// such a sheet keeps its values as plain values instead, with no live spill.
fn settle_python_spills_past_budget(st: &RowState, sheet: &mut Sheet) {
    if st.dynamic_checks <= MAX_DYNAMIC_CHECKS {
        return;
    }
    let anchors: Vec<CellRef> = sheet.spill_ranges.keys().copied().filter(|a| sheet.cells.get(*a).is_some_and(|c| c.py.is_some())).collect();
    for anchor in anchors {
        sheet.settle_spill(anchor);
    }
}

/// The most cell elements read from one workbook, across its sheets: the reader's own cap.
/// (`calc::eval::MAX_CELLS` has the same value but limits one array result, not a workbook.)
pub(crate) const MAX_CELLS: u64 = 16_000_000;
/// Target and tooltip bytes kept for hyperlinks of one sheet, over all cells: the same URL is
/// copied for every cell of its range, so length × cells must stay bounded whatever the file.
const MAX_HYPERLINK_BYTES: u64 = 8 * 1024 * 1024;
/// Most cells one sheet's hyperlinks may cover (each cell gets its own copy of the link).
const MAX_HYPERLINK_CELLS: u64 = 10_000;
/// Longest hyperlink target kept, in bytes (Excel's own limit is about 2,079 characters).
const MAX_HYPERLINK_TARGET: usize = 8_192;
/// Longest hyperlink ScreenTip kept, in characters (Excel's limit).
const MAX_TOOLTIP_CHARS: usize = 255;
/// What a dependent of a shared formula may cost for free: an ordinary formula cell's worth (by
/// [`shared_cost`], a formula of about 40 operators and operands), so a sheet of many ordinary
/// shared formulas is never cut short however many cells share them.
const SHARED_FORMULA_FREE_COST: u64 = 4096;
/// Budget, per workbook, for what shared formulas cost beyond [`SHARED_FORMULA_FREE_COST`] per
/// dependent cell: a long master copied into many cells is where the expansion multiplies the
/// file's bytes, and this bounds it to well within a web build's memory.
pub const MAX_SHARED_FORMULA_BYTES: u64 = 256 << 20;
const MAX_COLUMN_ASSIGNMENTS: u64 = 1_000_000;
/// Most dynamic-array and legacy-array ranges of one sheet.
const MAX_DYNAMIC_RANGES: usize = 65_536;
/// Worst-case cells inside the dynamic ranges the sheet declares. Beyond it further ranges are
/// dropped: they would cost their storage in every membership lookup that follows.
const MAX_DYNAMIC_CELLS: u64 = 16_000_000;
/// Most row-membership checks the sheet's ranges may serve. Beyond it the remaining cells are
/// imported with their cached values instead of being blanked for a spill that may still come,
/// so adversarial range counts can't make each cell scan a long list (a real workbook has a
/// handful of ranges).
const MAX_DYNAMIC_CHECKS: u64 = 16_000_000;
/// Most conditional-format range cells one sheet keeps, over all rules of an element: every
/// rule copies its element's whole range list, so rules × ranges must stay bounded.
pub(crate) const MAX_COND_CELLS: u64 = 4_000_000;

/// `dw` is the digit width of the workbook's Normal font: the unit of the column widths read.
fn read_sheet_format(e: &El, sheet: &mut Sheet, dw: f64) {
    sheet.default_rows_hidden = e.attr_bool("zeroHeight");
    sheet.default_row_custom_height = e.attr_bool("customHeight");
    if let Some(h) = e.attr_f64("defaultRowHeight") {
        let px = pt_to_px(h);
        if px > 0.0 {
            sheet.default_row_height = px;
        }
    }
    // An omitted flag means false even at a nonstandard height. At the standard height,
    // keep it absent so that opening a newly saved file does not add an attribute.
    if sheet.default_row_custom_height.is_none() && (sheet.default_row_height - gridcraft_model::DEFAULT_ROW_HEIGHT).abs() > 0.01 {
        sheet.default_row_custom_height = Some(false);
    }
    if let Some(w) = e.attr_f64("defaultColWidth") {
        let px = col_width_to_px(w, dw);
        if px > 0.0 {
            sheet.default_col_width = px;
        }
    } else if let Some(b) = e.attr_f64("baseColWidth") {
        sheet.default_col_width = gridcraft_model::base_col_width(b, dw);
    }
}

/// Reads the sheet part `part`, with the VML shape numbers of the form controls read into the
/// model (pass-through keeps the other controls).
pub fn read_sheet(cx: &mut Ctx<'_>, part: &str, name: &str) -> Result<(Sheet, crate::controls::ReadControls), IoError> {
    let bytes = cx.pkg.read(part)?.ok_or_else(|| IoError::Format(format!("missing part {part}")))?;
    let rels = cx.pkg.rels(part)?;
    let mut sheet = Sheet::new(name);
    // Column widths count digits of the Normal font: a sheet without its own default width gets
    // 8 of them (64 px for Calibri 11, 72 for Calibri 12).
    let dw = digit_width(cx);
    sheet.default_col_width = gridcraft_model::base_col_width(8.0, dw);
    // Excel prints a row stored without customHeight at the height that fits its content.
    sheet.fit_auto_row_heights_in_print = true;
    let mut st = RowState::default();
    let res = xml::parse_streaming_strict(&bytes, xml::Streaming { split: &["sheetFormatPr", "row"], children: ROW_CHILDREN }, &mut |row| {
        if row.name == "sheetFormatPr" {
            read_sheet_format(&row, &mut sheet, dw);
        } else {
            read_row(cx, &mut sheet, &mut st, &row)?;
        }
        Ok(())
    });
    let (root, dropped_elements) = match res {
        Ok(s) => (s.root, s.dropped),
        Err(xml::StreamFailure { error: IoError::TooLarge(m), .. }) => return Err(IoError::TooLarge(m)),
        Err(f) => {
            cx.warn(format!("sheet \"{name}\" is damaged ({}); kept {} rows", f.error, st.rows));
            // The children that closed before the damage still apply; the rest is dropped.
            (f.partial.map(|p| *p).unwrap_or_default(), f.dropped)
        }
    };
    if st.dropped > 0 {
        cx.warn(format!("sheet \"{name}\": {} cells or rows outside the 1,048,576 × 16,384 grid were dropped", st.dropped));
    }
    if dropped_elements > 0 {
        cx.warn(format!(
            "sheet \"{name}\": dropped {dropped_elements} element(s), counting what they held, that a row may not hold (a second unknown element of a name)"
        ));
    }
    settle_python_spills_past_budget(&st, &mut sheet);
    warn_row_state(cx, name, &st);
    drop(bytes);

    // Relationships by id: hyperlinks, drawings and tables each look one up.
    let mut rel_by_id: HashMap<&str, &Rel> = HashMap::with_capacity(rels.len());
    for r in &rels {
        // The first of duplicate ids wins, as a linear search would find it.
        rel_by_id.entry(r.id.as_str()).or_insert(r);
    }
    let mut fit_to_page = false;
    let mut link_budget = LinkBudget::default();
    let mut cf_kept_cells = 0u64;
    let mut column_assignments_left = MAX_COLUMN_ASSIGNMENTS;
    cx.cf_ext_ids.clear();
    cx.sheet_exts.clear();
    cx.sheet_exts_dropped.clear();
    for e in &root.children {
        match e.name.as_str() {
            "sheetPr" => {
                sheet.published = e.flag("published", true);
                sheet.code_name = e.attr("codeName").filter(|n| !n.is_empty()).map(str::to_string);
                if let Some(t) = e.child("tabColor") {
                    sheet.tab_color = Some(read_color(t, &cx.palette));
                }
                if let Some(o) = e.child("outlinePr") {
                    sheet.summary_below = o.flag("summaryBelow", true);
                    sheet.summary_right = o.flag("summaryRight", true);
                    sheet.outline_apply_styles = o.flag("applyStyles", false);
                    sheet.outline_pr_show_symbols = o.flag("showOutlineSymbols", true);
                }
                fit_to_page = e.child("pageSetUpPr").is_some_and(|p| p.flag("fitToPage", false));
                sheet.print.auto_page_breaks = e.child("pageSetUpPr").is_none_or(|p| p.flag("autoPageBreaks", true));
            }
            "sheetViews" => read_views(e, &mut sheet),
            "sheetFormatPr" => read_sheet_format(e, &mut sheet, dw),
            "cols" => read_cols(cx, e, &mut sheet, &mut column_assignments_left)?,
            "mergeCells" => {
                for m in e.kids("mergeCell") {
                    if let Some(r) = m.attr("ref").and_then(RangeRef::parse)
                        && !r.is_single()
                    {
                        sheet.merges.push(r);
                    }
                }
            }
            "phoneticPr" => sheet.phonetic_props = Some(crate::xml::phonetic_props(e)),
            "conditionalFormatting" => read_cf(cx, e, &mut sheet, &mut cf_kept_cells),
            "dataValidations" => {
                sheet.validation_settings.disable_prompts = e.attr_bool("disablePrompts");
                sheet.validation_settings.x_window = e.attr_u32("xWindow");
                sheet.validation_settings.y_window = e.attr_u32("yWindow");
                for v in e.kids("dataValidation") {
                    if let Some(v) = read_validation(v) {
                        sheet.validations.push(v);
                    }
                }
            }
            "hyperlinks" => read_hyperlinks(cx, name, e, &rel_by_id, &mut sheet, &mut link_budget),
            "autoFilter" => {
                sheet.autofilter = read_autofilter(cx, e);
                // A sortState directly under <worksheet> wins over one nested in the AutoFilter.
                if sheet.sort_state.is_none()
                    && let Some(sort) = e.child("sortState")
                    && let Some(af_range) = e.attr("ref").and_then(RangeRef::parse)
                {
                    sheet.sort_state = crate::table_sort::read_sort_state(cx, sort, af_range, true);
                }
            }
            "sortState" => match e.attr("ref").and_then(RangeRef::parse) {
                Some(r) => {
                    if let Some(sort) = crate::table_sort::read_sort_state(cx, e, r, false) {
                        sheet.sort_state = Some(sort);
                    }
                }
                None => cx.warn("a sheet's sort settings have no valid range and were dropped"),
            },
            "printOptions" => {
                sheet.print.gridlines = e.flag("gridLines", false);
                sheet.print.gridlines_set = e.flag("gridLinesSet", true);
                sheet.print.headings = e.flag("headings", false);
                sheet.print.center_h = e.flag("horizontalCentered", false);
                sheet.print.center_v = e.flag("verticalCentered", false);
            }
            "pageMargins" => read_page_margins(e, &mut sheet.print),
            "pageSetup" => {
                read_paper(e, &mut sheet.print);
                // `downThenOver` when absent (ECMA-376's default); an unknown value reads as that too.
                sheet.print.page_order = e.attr("pageOrder").and_then(PageOrder::parse).unwrap_or_default();
                // The number counts only when `useFirstPageNumber` says so (it defaults to 1); otherwise it's Automatic.
                sheet.print.first_page_number = e.flag("useFirstPageNumber", false).then(|| e.attr_u32("firstPageNumber").unwrap_or(1));
                // Excel treats a zero scale as unstated, keeping the default 100%.
                if let Some(s) = e.attr_u32("scale").filter(|&s| s != 0) {
                    sheet.print.scale = s.clamp(10, 400) as u16;
                }
                if fit_to_page || root.child("sheetPr").and_then(|p| p.child("pageSetUpPr")).is_some_and(|p| p.flag("fitToPage", false)) {
                    let w = e.attr_u32("fitToWidth").unwrap_or(1).min(32767) as u16;
                    let h = e.attr_u32("fitToHeight").unwrap_or(1).min(32767) as u16;
                    sheet.print.fit_to = Some((w, h));
                } else if e.attr("fitToWidth").is_some() || e.attr("fitToHeight").is_some() {
                    // Fit To is off but the file keeps its page counts: hold them for the save.
                    let w = e.attr_u32("fitToWidth").unwrap_or(1).min(32767) as u16;
                    let h = e.attr_u32("fitToHeight").unwrap_or(1).min(32767) as u16;
                    sheet.print.fit_to_stored = Some((w, h)).filter(|&f| f != (1, 1));
                }
            }
            "headerFooter" => read_header_footer(e, &mut sheet.print),
            "ignoredErrors" => read_ignored_errors(e, &mut sheet),
            "rowBreaks" => (sheet.print.row_breaks, sheet.print.row_break_extents) = read_breaks(e, MAX_ROWS, MAX_COLS),
            "colBreaks" => (sheet.print.col_breaks, sheet.print.col_break_extents) = read_breaks(e, MAX_COLS, MAX_ROWS),
            "sheetProtection" => {
                let protection = Some(SheetProtection {
                    password: read_password(e, ""),
                    legacy_password_hash: None,
                    select_locked: !e.flag("selectLockedCells", false),
                    select_unlocked: !e.flag("selectUnlockedCells", false),
                    format_cells: !e.flag("formatCells", true),
                    format_columns: !e.flag("formatColumns", true),
                    format_rows: !e.flag("formatRows", true),
                    insert_columns: !e.flag("insertColumns", true),
                    insert_rows: !e.flag("insertRows", true),
                    delete_columns: !e.flag("deleteColumns", true),
                    delete_rows: !e.flag("deleteRows", true),
                    sort: !e.flag("sort", true),
                    autofilter: !e.flag("autoFilter", true),
                    objects: !e.flag("objects", false),
                    scenarios: !e.flag("scenarios", false),
                    insert_hyperlinks: !e.flag("insertHyperlinks", true),
                    pivot_tables: !e.flag("pivotTables", true),
                });
                if e.flag("sheet", false) {
                    sheet.protection = protection;
                } else {
                    sheet.inactive_protection = protection;
                }
            }
            "drawing" => {
                if let Some(rel) = e.attr("id").and_then(|id| rel_by_id.get(id).copied()) {
                    let target = rel.target.clone();
                    crate::drawing::read_drawing(cx, &target, &mut sheet)?;
                }
            }
            "tableParts" => {
                for tp in e.kids("tablePart") {
                    if let Some(rel) = tp.attr("id").and_then(|id| rel_by_id.get(id).copied()) {
                        let target = rel.target.clone();
                        if let Some(x) = cx.optional_xml(&target)?
                            && let Some(mut t) = read_table(cx, &x)
                        {
                            read_query_table(cx, &target, &x, &mut t);
                            t.id = cx.next_object_id();
                            sheet.tables.push(t);
                        }
                    }
                }
            }
            "extLst" => read_ext(cx, e, &mut sheet, &mut cf_kept_cells),
            "protectedRanges" => read_protected_ranges(e, &mut sheet),
            "scenarios" => read_scenarios(e, &mut sheet),
            _ => {}
        }
    }
    let mut read_controls = read_form_controls(cx, &root, &rels, &mut sheet);
    read_controls.data_consolidate = root.child("dataConsolidate").is_some();
    // Comments are related to the sheet without an element in it.
    for rel in rels.iter().filter(|r| r.kind == "comments") {
        if let Some(x) = cx.optional_xml(&rel.target)? {
            read_comments(&x, &mut sheet);
        }
    }
    for rel in rels.iter().filter(|r| r.kind == "threadedComment") {
        if let Some(x) = cx.optional_xml(&rel.target)? {
            read_threaded(&cx.persons, &x, &mut sheet);
        }
    }
    // Which notes are displayed (`<x:Visible/>`) and where their boxes sit live in the VML shapes.
    // Best effort: the VML is only read for those, so a part that doesn't parse is skipped without
    // a warning.
    if !sheet.comments.is_empty() {
        for rel in rels.iter().filter(|r| r.kind == "vmlDrawing") {
            if let Ok(Some(x)) = cx.pkg.read_vml(&rel.target) {
                read_note_shapes(&x, &mut sheet, 0, &mut NotePictures::new(&mut cx.pkg, &rel.target));
            }
        }
    }
    restore_default_formats(&mut sheet, std::mem::take(&mut st.default_resets));
    Ok((sheet, read_controls))
}

/// An empty cell written with an explicit `s` that maps to the default format may override a row or
/// column format; [`restore_default_formats`] decides once the whole sheet is read.
fn note_default_reset(st: &mut RowState, c: &El, cell: &Cell, mdx: bool, pos: CellRef) {
    if c.attr("s").is_some() && cell.is_blank() && !mdx {
        st.default_resets.push(pos);
    }
}

/// Keeps an empty `s` cell with the default format where it overrides a row or column format;
/// elsewhere it is redundant and stays unstored.
fn restore_default_formats(sheet: &mut Sheet, candidates: Vec<CellRef>) {
    for pos in candidates {
        if sheet.cells.get(pos).is_none() && sheet.inherited_style_id(pos) != gridcraft_model::StyleId::DEFAULT {
            sheet.cells.set_explicit(pos, Cell::default());
        }
    }
}

/// Buttons, scroll bars and spin buttons: the `<controls>` list (also inside
/// `mc:AlternateContent`) with its properties parts, else the shapes of the VML drawing that
/// `<legacyDrawing r:id>` names (not the header and footer drawing of `<legacyDrawingHF>`).
/// Embedded objects (`<oleObjects>`) and ActiveX controls are kept for their place only.
/// Returns the VML shape numbers read, so pass-through keeps only the others.
fn read_form_controls(cx: &mut Ctx<'_>, root: &El, rels: &[Rel], sheet: &mut Sheet) -> crate::controls::ReadControls {
    let controls = root.children.iter().filter_map(crate::controls::controls_of).next_back();
    let ole_objects = root.children.iter().filter_map(crate::controls::ole_objects_of).next_back();
    let vml = root.child("legacyDrawing").and_then(|e| e.attr("id"));
    if controls.is_some() || ole_objects.is_some() || vml.is_some() {
        crate::controls::read(cx, controls, ole_objects, vml, rels, sheet)
    } else {
        Default::default()
    }
}

/// A protection password hash: the iterated attributes (`algorithmName`, `hashValue`,
/// `saltValue`, `spinCount`) or the legacy 16-bit `password`, each name preceded by `prefix`
/// (`workbook` gives `workbookHashValue`…). One that can't be read keeps a hash that never
/// matches, so what it protects stays locked rather than open.
pub(crate) fn read_password(e: &El, prefix: &str) -> Option<PasswordHash> {
    let attr = |base: &str| e.attr(&password_attr(prefix, base));
    if attr("algorithmName").is_some() || attr("hashValue").is_some() {
        return Some(PasswordHash::Iterated {
            algorithm: attr("algorithmName").unwrap_or("").to_string(),
            hash: attr("hashValue").unwrap_or("").to_string(),
            salt: attr("saltValue").unwrap_or("").to_string(),
            spin_count: e.attr_u32(&password_attr(prefix, "spinCount")).unwrap_or(0),
        });
    }
    attr("password").map(|h| match u16::from_str_radix(h.trim(), 16) {
        Ok(h) => PasswordHash::Legacy(h),
        Err(_) => PasswordHash::Iterated { algorithm: String::new(), hash: String::new(), salt: String::new(), spin_count: 0 },
    })
}

/// `base` preceded by `prefix` in camel case: ("workbook", "hashValue") → `workbookHashValue`.
pub(crate) fn password_attr(prefix: &str, base: &str) -> String {
    let mut chars = base.chars();
    match chars.next() {
        Some(c) if !prefix.is_empty() => format!("{prefix}{}{}", c.to_ascii_uppercase(), chars.as_str()),
        _ => base.to_string(),
    }
}

/// Allow Edit Ranges. A range whose password can't be read keeps a hash that never matches
/// (or an unsupported algorithm), so it stays locked rather than open.
fn read_protected_ranges(e: &El, sheet: &mut Sheet) {
    for p in e.kids("protectedRange") {
        let ranges: Vec<RangeRef> = p.attr("sqref").unwrap_or("").split_whitespace().filter_map(RangeRef::parse).collect();
        if ranges.is_empty() {
            continue;
        }
        let password = read_password(p, "");
        let title = p.attr("name").unwrap_or("").to_string();
        sheet.edit_ranges.push(EditRange { title, ranges, password, security_descriptor: p.attr("securityDescriptor").map(str::to_string) });
    }
}

/// What-If scenarios: `<scenarios>` (ECMA-376 Part 1 §18.3.1.76) with its `<scenario>` and
/// `<inputCells>` children (§18.3.1.52), kept as read; Excel's limits apply on save. `<inputCell>`
/// (written by earlier builds of this app) is read too, in document order, so a save repairs it.
fn read_scenarios(e: &El, sheet: &mut Sheet) {
    let text = |x: &El, a: &str| x.attr(a).map(str::to_string);
    let list: Vec<gridcraft_model::ScenarioDef> = e
        .kids("scenario")
        .map(|sc| gridcraft_model::ScenarioDef {
            name: sc.attr("name").unwrap_or("").to_string(),
            locked: sc.flag("locked", false),
            hidden: sc.flag("hidden", false),
            user: text(sc, "user"),
            comment: text(sc, "comment"),
            cells: sc
                .children
                .iter()
                .filter(|c| c.name == "inputCells" || c.name == "inputCell")
                .map(|c| gridcraft_model::ScenarioInputCell {
                    r: c.attr("r").unwrap_or("").to_string(),
                    deleted: c.flag("deleted", false),
                    undone: c.flag("undone", false),
                    val: c.attr("val").unwrap_or("").to_string(),
                    num_fmt_id: c.attr_u32("numFmtId"),
                })
                .collect(),
        })
        .collect();
    sheet.scenarios = Some(gridcraft_model::Scenarios { current: e.attr_u32("current"), show: e.attr_u32("show"), sqref: text(e, "sqref"), list });
}

/// `<ignoredErrors>` (ECMA-376 Part 1 §18.3.1.51): each `<ignoredError>` with a usable sqref and at
/// least one rule set.
fn read_ignored_errors(e: &El, sheet: &mut Sheet) {
    for i in e.kids("ignoredError") {
        let ranges: Vec<RangeRef> = i.attr("sqref").unwrap_or("").split_whitespace().filter_map(RangeRef::parse).collect();
        let mut rules = gridcraft_model::IgnoredErrorRules::NONE;
        for name in gridcraft_model::IgnoredErrorRules::NAMES {
            if i.flag(name, false)
                && let Some(r) = gridcraft_model::IgnoredErrorRules::named(name)
            {
                rules.insert(r);
            }
        }
        if !ranges.is_empty() && !rules.is_empty() {
            sheet.ignored_errors.push(gridcraft_model::IgnoredError { ranges, rules });
        }
    }
}

fn read_views(e: &El, sheet: &mut Sheet) {
    let Some(v) = e.child("sheetView") else { return };
    sheet.show_gridlines = v.flag("showGridLines", true);
    // `defaultGridColor="0"` + `colorId` = ColorIndex + 7 (§18.3.1.87); anything else is Automatic.
    sheet.gridline_color = if v.flag("defaultGridColor", true) {
        None
    } else {
        v.attr("colorId").and_then(|c| c.trim().parse::<u8>().ok()).filter(|c| (8..=63).contains(c)).map(|c| c - 7)
    };
    sheet.show_headings = v.flag("showRowColHeaders", true);
    sheet.show_formulas = v.flag("showFormulas", false);
    sheet.show_zeros = v.flag("showZeros", true);
    sheet.show_outline_symbols = v.flag("showOutlineSymbols", true);
    sheet.right_to_left = v.flag("rightToLeft", false);
    sheet.show_ruler = v.flag("showRuler", true);
    sheet.show_white_space = v.flag("showWhiteSpace", true);
    sheet.window_protection = v.flag("windowProtection", false);
    sheet.view = v.attr("view").and_then(gridcraft_model::SheetViewMode::parse).unwrap_or_default();
    if let Some(z) = v.attr_u32("zoomScale") {
        sheet.zoom = z.clamp(10, 400) as u16;
    }
    // Per-view zooms; 0 or out of range counts as not stated.
    let view_zoom = |a: &str| v.attr_u32(a).filter(|z| (10..=400).contains(z)).and_then(|z| u16::try_from(z).ok());
    sheet.zoom_normal = view_zoom("zoomScaleNormal");
    sheet.zoom_page_break = view_zoom("zoomScaleSheetLayoutView");
    sheet.zoom_page_layout = view_zoom("zoomScalePageLayoutView");
    let view_cell = v.attr("topLeftCell").and_then(CellRef::parse);
    if let Some(c) = view_cell {
        sheet.view_top_left = c;
    }
    let mut active_pane = None;
    if let Some(p) = v.child("pane") {
        if matches!(p.attr("state"), Some("frozen") | Some("frozenSplit")) {
            let cols = p.attr_f64("xSplit").unwrap_or(0.0).clamp(0.0, (MAX_COLS - 1) as f64) as u32;
            let rows = p.attr_f64("ySplit").unwrap_or(0.0).clamp(0.0, (MAX_ROWS - 1) as f64) as u32;
            if rows > 0 || cols > 0 {
                sheet.freeze = Some((rows, cols));
                sheet.freeze_was_split = p.attr("state") == Some("frozenSplit");
                // The view's own top-left cell is then the frozen area's scroll position; kept for saving.
                sheet.view_top_left_frozen = view_cell;
                // With frozen panes the scroll position is the scrolling pane's first cell.
                if let Some(c) = p.attr("topLeftCell").and_then(CellRef::parse) {
                    sheet.view_top_left = c;
                }
            }
        } else if matches!(p.attr("state"), None | Some("split")) {
            // Split positions are twentieths of a point; anything unusable counts as no split.
            let pos = |a: &str| p.attr_f64(a).filter(|v| *v > 0.0 && *v <= 1_000_000_000.0).unwrap_or(0.0);
            let (x, y) = (pos("xSplit"), pos("ySplit"));
            if x > 0.0 || y > 0.0 {
                sheet.split = Some(gridcraft_model::SheetSplit {
                    x,
                    y,
                    top_left: p.attr("topLeftCell").and_then(CellRef::parse),
                    active_pane: p
                        .attr("activePane")
                        .filter(|a| matches!(*a, "topLeft" | "topRight" | "bottomLeft" | "bottomRight"))
                        .map(str::to_string),
                });
            }
        }
        active_pane = p.attr("activePane");
    }
    let sel = v.kids("selection").find(|s| s.attr("pane") == active_pane).or_else(|| v.kids("selection").last());
    if let Some(c) = sel.and_then(|s| s.attr("activeCell")).and_then(CellRef::parse) {
        sheet.view_active = c;
    }
}

/// Digit width of the workbook's Normal font: the unit of the column widths being read.
fn digit_width(cx: &Ctx<'_>) -> f64 {
    gridcraft_model::digit_width(&cx.styles.get(gridcraft_model::StyleId::DEFAULT).font)
}

fn read_cols(cx: &Ctx<'_>, e: &El, sheet: &mut Sheet, remaining: &mut u64) -> Result<(), IoError> {
    let dw = digit_width(cx);
    for c in e.kids("col") {
        let (Some(min), Some(max)) = (c.attr_u32("min"), c.attr_u32("max")) else { continue };
        if min == 0 || min > MAX_COLS || max < min {
            continue;
        }
        let max = max.min(MAX_COLS);
        let mut info = LineInfo::default();
        // A width without `customWidth` that equals the default is just the default.
        if let Some(w) = c.attr_f64("width") {
            let px = col_width_to_px(w, dw);
            // Excel writes customWidth for every width it stores, and bestFit as well for one that
            // AutoFit or a number format sized: only customWidth without bestFit was set by hand.
            info.custom = c.flag("customWidth", false) && !c.flag("bestFit", false);
            if c.flag("customWidth", false) || px != sheet.default_col_width {
                info.size = Some(px);
            }
        }
        info.hidden = c.flag("hidden", false);
        info.outline = c.attr_u32("outlineLevel").unwrap_or(0).min(7) as u8;
        info.collapsed = c.flag("collapsed", false);
        if let Some(s) = c.attr_u32("style") {
            let id = cx.style(Some(s));
            if id != gridcraft_model::StyleId::DEFAULT {
                info.style = Some(id);
            }
        }
        // A custom width equal to the default still pins the column (Standard Width leaves it alone).
        if info == LineInfo::default() {
            continue;
        }
        // Overlapping declarations repeat work even when the final map stays small.
        // Charge the clipped span before expansion, sharing the budget across <cols> blocks.
        *remaining = remaining
            .checked_sub(u64::from(max - min + 1))
            .ok_or_else(|| IoError::TooLarge(format!("sheet \"{}\": more than {MAX_COLUMN_ASSIGNMENTS} expanded column assignments", sheet.name)))?;
        for col in (min - 1)..max {
            sheet.cols.insert(col, info);
        }
    }
    Ok(())
}

/// Charges `n` cell elements against the workbook's [`MAX_CELLS`].
fn charge_cells(cx: &mut Ctx<'_>, n: u64) -> Result<(), IoError> {
    cx.cells = cx.cells.saturating_add(n);
    if cx.cells > MAX_CELLS {
        return Err(IoError::TooLarge(format!("the workbook has more than {MAX_CELLS} cells")));
    }
    Ok(())
}

/// One `<row>`. Every `<c>` in it counts against [`MAX_CELLS`], also in a row that is dropped
/// for a bad row number: one worksheet part read for many sheets can't parse cells uncounted.
fn read_row(cx: &mut Ctx<'_>, sheet: &mut Sheet, st: &mut RowState, row: &El) -> Result<(), IoError> {
    st.rows += 1;
    let r = match row.attr_u32("r") {
        Some(r) if r >= 1 => r - 1,
        Some(_) => {
            st.dropped += 1;
            return charge_cells(cx, row.kids("c").count() as u64);
        }
        None => st.next_row,
    };
    if r >= MAX_ROWS {
        st.dropped += 1;
        return charge_cells(cx, row.kids("c").count() as u64);
    }
    st.next_row = r + 1;
    let mut info = LineInfo::default();
    if let Some(ht) = row.attr_f64("ht") {
        info.custom = row.flag("customHeight", false);
        // Automatic heights equal to the default are noise.
        if info.custom || (pt_to_px(ht) - sheet.default_row_height).abs() > 0.5 {
            info.size = Some(pt_to_px(ht));
        }
    }
    info.hidden = row.flag("hidden", false);
    info.outline = row.attr_u32("outlineLevel").unwrap_or(0).min(7) as u8;
    info.collapsed = row.flag("collapsed", false);
    info.thick_top = row.flag("thickTop", false);
    info.thick_bottom = row.flag("thickBot", false);
    if row.flag("customFormat", false)
        && let Some(s) = row.attr_u32("s")
    {
        info.style = Some(cx.style(Some(s)));
    }
    // A row whose properties are read again over ones already read is counted, the later ones
    // kept. A repeated row without properties isn't counted.
    let has_props = info != LineInfo::default();
    if (has_props || sheet.default_rows_hidden == Some(true)) && sheet.rows.insert(r, info).is_some() && has_props {
        st.repeated = st.repeated.saturating_add(1);
    }
    // The rightmost column of the cells this row element has held so far: a cell not to its right
    // is out of column order.
    let mut rightmost: Option<u32> = None;
    st.seen.resize(MAX_COLS.div_ceil(64) as usize, 0);
    // A row element with another row number than the one before starts with no column held: the
    // words the earlier ones may have set are cleared. Row elements of the same number in a row
    // share the bits, so a cell repeating one of an earlier element for its row is seen.
    if st.seen_row != Some(r) {
        st.seen.iter_mut().take(st.seen_words).for_each(|w| *w = 0);
        st.seen_row = Some(r);
        st.seen_words = 0;
    }
    let mut next_col = 0u32;
    for c in row.kids("c") {
        charge_cells(cx, 1)?;
        let pos = match c.attr("r") {
            Some(a) => match CellRef::parse(a.trim()) {
                Some(p) => p,
                None => {
                    st.dropped += 1;
                    continue;
                }
            },
            None => CellRef::new(r, next_col),
        };
        if pos.col >= MAX_COLS || pos.row >= MAX_ROWS {
            st.dropped += 1;
            continue;
        }
        next_col = pos.col + 1;
        // Every cell is placed where its address says. A cell of this row element's own row at a
        // column held already, by this element or by an element for the same row right before it,
        // repeats it, whatever the reader stored for it. Past that, a cell at the furthest position
        // read so far, in row-major order, repeats it; one before it repeats an address when a
        // cell, a cell picture or a Python spill value is stored there. So a cell the reader stores
        // nothing for (such as a blank cell without a style or a value inside another formula's
        // array) is seen repeated by a cell of its own row in a later row element only when no
        // element for another row came between them, or at the furthest position read so far;
        // elsewhere it is counted as out of order when it is, or not at all. A cell of the
        // element's own row takes one bit test; only a cell that isn't past the furthest one
        // (never, in a file Excel wrote) is looked up, in up to three maps.
        let past = st.furthest.is_none_or(|f| pos > f);
        let (word, bit) = ((pos.col / 64) as usize, 1u64 << (pos.col % 64));
        let mut held = false;
        if pos.row == r
            && let Some(w) = st.seen.get_mut(word)
        {
            held = *w & bit != 0;
            *w |= bit;
        }
        let repeat = held
            || !past
                && (st.furthest == Some(pos)
                    || sheet.cells.get(pos).is_some()
                    || sheet.cell_pictures.contains_key(&pos)
                    || sheet.spill.contains_key(&pos));
        if repeat {
            st.repeated = st.repeated.saturating_add(1);
        } else if pos.row != r || rightmost.is_some_and(|m| pos.col <= m) {
            // Out of column order, or naming another row than the one it sits in: placed where
            // its address says, as it always has been, and said.
            st.elsewhere = st.elsewhere.saturating_add(1);
        }
        if past {
            st.furthest = Some(pos);
        }
        rightmost = rightmost.max(Some(pos.col));
        read_cell(cx, sheet, st, c, pos);
    }
    // The words up to the rightmost cell's hold every bit this element's cells set.
    if let Some(m) = rightmost {
        st.seen_words = st.seen_words.max(((m / 64) as usize).saturating_add(1));
    }
    Ok(())
}

/// Says what the rows of sheet `name` read twice, placed elsewhere or read past Excel's length.
fn warn_row_state(cx: &mut Ctx<'_>, name: &str, st: &RowState) {
    if st.repeated > 0 {
        // A later cell or row is read again where the earlier one was, which mostly leaves the
        // last one read; not always: a cell repeating a picture cell's address replaces the
        // cell's value, but the picture stays and is what is saved, and an empty cell repeating a
        // value in a Python cell's spill leaves that value.
        cx.warn(format!(
            "sheet \"{name}\": {} cell(s), or a row's properties, repeated an address or row already read; the later ones were read again",
            st.repeated
        ));
    }
    if st.elsewhere > 0 {
        cx.warn(format!(
            "sheet \"{name}\": {} cell(s) sat out of column order, or in another row's element, and were placed where their addresses say",
            st.elsewhere
        ));
    }
    if st.long > 0 {
        cx.warn(format!(
            "sheet \"{name}\": {} cell text(s) longer than Excel's limit of {} UTF-16 units were read; they were not cut to that length",
            st.long,
            gridcraft_core::MAX_CELL_CHARS
        ));
    }
}

/// The value a cell element states, by its type `t`; `long` is set for text longer than Excel
/// allows in a cell, and `runs` to a string's rich text runs.
fn cell_value(cx: &mut Ctx<'_>, c: &El, v: Option<&str>, runs: &mut Option<Vec<gridcraft_model::Run>>, long: &mut bool) -> Value {
    match c.attr("t").unwrap_or("n") {
        "s" => shared_string(cx, v, runs, long),
        "str" => v
            .map(|v| {
                let text = xml::decode_xstring(v);
                *long = xml::exceeds_cell_text(&text);
                Value::text(text)
            })
            .unwrap_or(Value::Empty),
        "inlineStr" => {
            let value = inline_string(c, v, runs);
            *long = matches!(&value, Value::Text(t) if xml::exceeds_cell_text(t));
            value
        }
        "b" => v.map(|v| Value::Bool(matches!(v.trim(), "1" | "true" | "TRUE"))).unwrap_or(Value::Empty),
        // Excel loads a stored `#GETTING_DATA` (a pending cube value) as `#N/A`.
        "e" => v
            .map(|v| match v.trim() {
                "#GETTING_DATA" => Value::Error(CellError::NA),
                v => Value::Error(CellError::parse(v).unwrap_or(CellError::Value)),
            })
            .unwrap_or(Value::Empty),
        "d" => match v.and_then(|v| parse_cell_iso_datetime(v.trim(), cx.date_system)) {
            Some(Ok(n)) => Value::number(n),
            // A date before the workbook's first day has no serial: Excel loads it as #VALUE!.
            Some(Err(())) => Value::Error(CellError::Value),
            None => {
                if let Some(v) = v
                    && !v.trim().is_empty()
                {
                    cx.warn("some date cells could not be read");
                }
                Value::Empty
            }
        },
        _ => match v.map(str::trim).filter(|v| !v.is_empty()) {
            Some(t) => match t.parse::<f64>() {
                // A subnormal (and -0) loads as positive zero, as Excel loads it.
                Ok(n) if n.is_finite() => Value::Number(if n.abs() < f64::MIN_POSITIVE { 0.0 } else { n }),
                // A decimal literal too large for a double loads as #NULL!, as Excel loads it.
                Ok(_) if is_decimal_literal(t) => Value::Error(CellError::Null),
                _ => {
                    cx.warn("some numeric cells could not be read");
                    Value::Empty
                }
            },
            None => Value::Empty,
        },
    }
}

/// Whether `t` is a plain decimal number (optional sign, digits with an optional fraction, an
/// optional exponent), not a float word such as `INF` or `NaN`.
fn is_decimal_literal(t: &str) -> bool {
    let t = t.strip_prefix(['+', '-']).unwrap_or(t);
    let (mantissa, exponent) = match t.find(['e', 'E']) {
        Some(i) => (t.get(..i).unwrap_or(""), t.get(i + 1..)),
        None => (t, None),
    };
    let (whole, fraction) = match mantissa.split_once('.') {
        Some((w, f)) => (w, Some(f)),
        None => (mantissa, None),
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let exponent_ok = exponent.is_none_or(|e| digits(e.strip_prefix(['+', '-']).unwrap_or(e)));
    digits(whole) && fraction.is_none_or(digits) && exponent_ok
}

fn read_cell(cx: &mut Ctx<'_>, sheet: &mut Sheet, st: &mut RowState, c: &El, pos: CellRef) {
    let style = cx.style(c.attr_u32("s"));
    let v = c.child("v").map(|v| v.text.as_str());
    // A superscript or subscript run in the cell's string makes its row print taller.
    let script_runs = match c.attr("t") {
        Some("s") => v
            .and_then(|v| v.trim().parse::<usize>().ok())
            .filter(|i| cx.sst_script_runs.contains(i))
            .map(|i| cx.sst_script_run_fonts.get(&i).cloned().unwrap_or_default()),
        Some("inlineStr") => c.child("is").filter(|is| xml::has_script_run(is)).map(xml::script_run_fonts),
        _ => None,
    };
    if let Some(fonts) = script_runs {
        sheet.script_run_cells.insert(pos);
        if !fonts.is_empty() {
            sheet.script_run_fonts.insert(pos, fonts);
        }
    }
    // The rich text runs of the cell's string, attached once the final value is known.
    let mut runs: Option<Vec<gridcraft_model::Run>> = None;
    // Text longer than Excel allows is kept whole, since cutting it would lose the user's data at
    // the next save; it is counted for the warning as the cell is read (see below).
    let mut long = false;
    let value = cell_value(cx, c, v, &mut runs, &mut long);
    // A cube formula's (or OLAP PivotTable value's) link to its MDX record, set once the cell is.
    let mdx = c.attr("vm").and_then(|vm| cx.mdx.record(vm));
    let rich = c.attr("vm").filter(|_| mdx.is_none()).and_then(|vm| {
        if vm == "0" {
            return None;
        }
        let rich = vm.parse::<usize>().ok().and_then(|n| n.checked_sub(1)).and_then(|n| cx.cell_pictures.get(n)).cloned().flatten();
        if rich.is_none() {
            cx.warn("some cells have unsupported or missing value metadata; kept their scalar fallback (cell pictures may be missing)");
        }
        rich
    });
    let (picture, value) = match rich {
        Some(crate::richdata::RichCell::Picture(picture)) => (Some(picture), value),
        // An error Excel cannot write in `<v>` (`#SPILL!`, `#CALC!`) is stored as a `#VALUE!`
        // fallback plus a rich error value; the cell is otherwise read like any error cell.
        Some(crate::richdata::RichCell::Error(Some(error))) if matches!(value, Value::Error(_)) => (None, Value::Error(error)),
        _ => (None, value),
    };
    if let Some(picture) = picture {
        read_picture_cell(cx, sheet, st, c, pos, picture, style);
        return;
    }
    let dynamic = c.attr("cm").is_some();
    st.shared_copy_refused = false;
    let f = c.child("f");
    // A What-If data table is one `<f t="dataTable">` on the top-left result cell; the other
    // cells of `ref` carry only values. It is kept as the sheet's record and written back,
    // not as a cell formula.
    if let Some(f) = f.filter(|f| f.attr("t") == Some("dataTable")) {
        read_data_table(sheet, f, pos);
    }
    // A legacy formula over a linked workbook is marked legacy: it is calculated with implicit
    // intersection and saved as it was read (`external::saved_as_read`).
    let formula = f
        .and_then(|f| read_formula(cx, st, f, pos, dynamic))
        .map(|f| if !f.dynamic && f.array.is_none() && crate::external::reads_linked_book(&f) { Formula { legacy: true, ..f } } else { f });
    // A `PY(index,0|1)` formula is a Python cell whose code is a script of the Python part. The
    // older `PY("…",0|1)` form is read from the formula's own text: the formula parser would fold
    // line breaks in the code. A formula naming a script the part lacks keeps only its cached
    // values, its own and its spill's, as plain values.
    let py = match (&formula, c.child("f")) {
        (Some(fm), Some(f)) => crate::python_part::cell_code(&mut cx.python, fm, &f.text),
        _ => crate::python_part::PyFormula::Not,
    };
    let (formula, py) = match py {
        crate::python_part::PyFormula::Not => (formula, None),
        crate::python_part::PyFormula::Code(py) => (None, Some(Arc::new(py))),
        crate::python_part::PyFormula::Missing => {
            forget_dynamic(st, pos);
            (None, None)
        }
    };
    if py.is_some() {
        record_python_spill(st, sheet, pos);
    }
    // A formula without dynamic-array metadata is a legacy formula, unless entered as a
    // Ctrl+Shift+Enter array or unwrapped from Google Sheets' export (#2871).
    if formula.as_ref().is_some_and(|f| !f.dynamic && !f.legacy && f.array.is_none() && f.expr_arc().is_some()) {
        cx.legacy_formulas.push(pos);
    }
    let spilled_from = if formula.is_none() && py.is_none() && !st.shared_copy_refused { dynamic_range(st, pos) } else { None };
    let python_anchor = spilled_from.is_some_and(|r| sheet.cells.get(r.start).is_some_and(|a| a.py.is_some()));
    let value = match spilled_from {
        // A Python cell's spilled values are kept: they are its result until it runs again.
        Some(r) if python_anchor && r.count() <= gridcraft_model::python::MAX_RESULT_CELLS as u64 => {
            // A Python cell's spilled text is kept and saved, so a long one counts.
            if long && matches!(value, Value::Text(_)) {
                st.long = st.long.saturating_add(1);
            }
            if !value.is_empty() {
                sheet.spill.insert(pos, value);
            }
            sheet.spill_ranges.insert(r.start, r);
            Value::Empty
        }
        // A Python cell's range larger than a result may be is a crafted file's: it is no spill,
        // and its cells keep the values the file shows as plain values, as when the cell keeps
        // only its own value.
        Some(_) if python_anchor => value,
        // A formula's spilled values are dropped: recalculation fills them again.
        Some(_) => Value::Empty,
        None => value,
    };
    // A dynamic array keeps the area it was saved spilling over (`ref`): when two arrays want the
    // same cells, recalculating gives them to this one again, as before saving.
    if dynamic
        && formula.as_ref().is_some_and(|f| f.array.is_none())
        && let Some(r) = st.dynamic.last().filter(|r| r.start == pos)
    {
        sheet.spill_ranges.insert(pos, *r);
    }
    // A long text is counted as the cell is read, so one that a later cell at the same address
    // replaces is still counted. Not counted, since the cell doesn't keep them: a picture's
    // fallback (returned above), a value inside another formula's array, and the cached result of
    // a formula that parses, which opening the workbook calculates again (one that doesn't parse
    // keeps its cached text, and is counted).
    if long && formula.as_ref().is_none_or(|f| f.expr.is_none()) && matches!(value, Value::Text(_)) {
        st.long = st.long.saturating_add(1);
    }
    // Runs describe a typed string only: not a formula's or a Python cell's result.
    if formula.is_none() && py.is_none() {
        attach_runs(cx, sheet, pos, &value, runs);
    }
    let cell = Cell { value, formula: formula.map(Arc::new), style, py };
    note_default_reset(st, c, &cell, mdx.is_some(), pos);
    sheet.cells.set(pos, cell);
    if let Some(record) = mdx {
        sheet.cell_mdx.insert(pos, record);
    }
}

/// A cell whose value metadata is a picture. A picture from a formula (IMAGE) keeps the formula, so
/// it is calculated again; the picture stays until then, as the cell's last result.
fn read_picture_cell(
    cx: &mut Ctx<'_>,
    sheet: &mut Sheet,
    st: &mut RowState,
    c: &El,
    pos: CellRef,
    mut picture: Arc<CellPicture>,
    style: gridcraft_model::StyleId,
) {
    let formula = c.child("f").and_then(|f| read_formula(cx, st, f, pos, false));
    let sizing = formula.as_ref().map(image_sizing).unwrap_or_default();
    if sizing != picture.sizing {
        let key = (Arc::as_ptr(&picture) as usize, sizing);
        if let Some(sized) = cx.sized_pictures.get(&key) {
            picture = Arc::clone(sized);
        } else if cx.sized_bytes.saturating_add(picture.data.len()) <= crate::richdata::MAX_IMAGES_TOTAL {
            cx.sized_bytes = cx.sized_bytes.saturating_add(picture.data.len());
            let sized = Arc::new(CellPicture { sizing, ..(*picture).clone() });
            cx.sized_pictures.insert(key, Arc::clone(&sized));
            picture = sized;
        } else {
            // Past the budget (shared with the stored pictures) the picture keeps its stored
            // sizing until the formula is calculated again.
            cx.warn("some IMAGE pictures were shown fitted to their cells: too many picture sizes in one file");
        }
    }
    let alt = Value::from(picture.alt.as_str());
    sheet.set_picture(pos, picture);
    if let Some(formula) = formula {
        // IMAGE returns the alt text under its picture; other picture formulas keep the
        // picture's scalar fallback.
        let value = if is_image_call(&formula) { alt } else { sheet.value(pos) };
        sheet.cells.set(pos, Cell { value, formula: Some(Arc::new(formula)), style, py: None });
    }
    sheet.set_style(pos, style);
}

/// A shared string cell's text, with the string's rich text runs put in `runs`.
/// `long` is set when the string is longer than Excel allows in a cell.
fn shared_string(cx: &mut Ctx<'_>, v: Option<&str>, runs: &mut Option<Vec<gridcraft_model::Run>>, long: &mut bool) -> Value {
    let Some(i) = v.and_then(|v| v.trim().parse::<usize>().ok()) else { return Value::Empty };
    match cx.sst.get(i).and_then(Option::as_ref) {
        Some(s) => {
            // A text within the limit in bytes is within it in units; only longer ones are looked up.
            *long = s.len() > gridcraft_core::MAX_CELL_CHARS as usize && cx.long_strings.contains(&i);
            let text = s.clone();
            *runs = cx.sst_runs.get(&i).cloned();
            Value::Text(text)
        }
        // Past the table, or a string that lost text at the element cap and kept none.
        None => {
            cx.warn("some cells refer to missing shared strings");
            Value::Empty
        }
    }
}

/// An inline string's text (`<is>`, else a plain `<v>`), with its rich text runs put in `runs`.
fn inline_string(c: &El, v: Option<&str>, runs: &mut Option<Vec<gridcraft_model::Run>>) -> Value {
    match c.child("is") {
        Some(is) => {
            let text = xml::rich_text(is);
            *runs = crate::runs::read_runs(is, &text);
            Value::text(text)
        }
        None => v.map(|v| Value::text(xml::decode_xstring(v))).unwrap_or(Value::Empty),
    }
}

/// Keeps a cell's rich text runs when they split its text and fit the workbook's run budget.
fn attach_runs(cx: &mut Ctx<'_>, sheet: &mut Sheet, pos: CellRef, value: &Value, runs: Option<Vec<gridcraft_model::Run>>) {
    if let Some(runs) = runs.filter(|r| r.len() <= cx.run_budget)
        && let Value::Text(t) = value
        && gridcraft_model::split_runs(t, &runs).is_some()
    {
        cx.run_budget -= runs.len();
        sheet.cell_runs.insert(pos, runs);
    }
}

/// Reads a What-If data table's `<f t="dataTable">` (ECMA-376 Part 1, 18.3.1.40) onto the sheet.
/// The cell keeps its value and style; the table is not a cell formula.
fn read_data_table(sheet: &mut Sheet, f: &El, pos: CellRef) {
    let range = f.attr("ref").and_then(RangeRef::parse).unwrap_or(RangeRef::cell(pos));
    let input = |k: &str| f.attr(k).and_then(|v| CellRef::parse(v.trim()));
    sheet.data_tables.push(gridcraft_model::DataTable {
        range,
        two_d: f.flag("dt2D", false),
        row: f.flag("dtr", false),
        r1: input("r1"),
        r2: input("r2"),
        del1: f.flag("del1", false),
        del2: f.flag("del2", false),
        ca: f.flag("ca", false),
    });
}

/// Whether the formula is a call to IMAGE, maybe in parentheses: then the cell's value is
/// IMAGE's own result, the alt text. A formula that wraps IMAGE in something else (`IF`, `&`)
/// has a value only calculation gives, so it keeps the picture's fallback until then.
fn is_image_call(formula: &Formula) -> bool {
    let Some(expr) = formula.expr_arc() else { return false };
    let mut e: &Expr = &expr;
    while let Expr::Paren(inner) = e {
        e = inner;
    }
    matches!(e, Expr::Call(name, _) if name == "IMAGE")
}

/// The sizing the formula's IMAGE call asks for (the first one, wherever it sits, as in
/// `IF(x, IMAGE(...), "")`), read from its literal arguments. Fit when there is no such call or
/// its sizing, height and width are not literals that make a valid sizing.
fn image_sizing(formula: &Formula) -> PictureSizing {
    let Some(expr) = formula.expr_arc() else { return PictureSizing::Fit };
    let mut call = None;
    expr.walk(&mut |e| {
        if call.is_none()
            && let Expr::Call(name, args) = e
            && name == "IMAGE"
        {
            call = Some(args);
        }
    });
    let Some(args) = call else { return PictureSizing::Fit };
    let literal = |i: usize| match args.get(i) {
        None | Some(Expr::Missing) => Some(None),
        Some(Expr::Number(n)) if n.is_finite() && n.fract() == 0.0 => Some(Some(*n as i64)),
        _ => None,
    };
    let (Some(code), Some(height), Some(width)) = (literal(2), literal(3), literal(4)) else { return PictureSizing::Fit };
    PictureSizing::from_code(code.unwrap_or(0), height, width).unwrap_or_default()
}

fn read_formula(cx: &mut Ctx<'_>, st: &mut RowState, f: &El, pos: CellRef, dynamic: bool) -> Option<Formula> {
    // Keep the file's dynamic-array mark (and treat Google Sheets unwrapped formulas as dynamic),
    // so saving never turns the formula into a legacy one.
    let mut unwrapped = false;
    let fm = read_formula_text(cx, st, f, pos, dynamic, &mut unwrapped)?;
    let dynamic = dynamic || unwrapped;
    Some(Formula { dynamic, ..fm })
}

fn read_formula_text(cx: &mut Ctx<'_>, st: &mut RowState, f: &El, pos: CellRef, dynamic: bool, unwrapped: &mut bool) -> Option<Formula> {
    let mut model = from_file(f.text.trim());
    if let Some(known) = cx.known_function
        && let Some(u) = unwrap_google_sheets(&model, known)
    {
        model = u;
        *unwrapped = true;
    }
    let text = model.as_str();
    match f.attr("t").unwrap_or("normal") {
        "shared" => {
            let si = f.attr_u32("si")?;
            if !text.is_empty() {
                let expr = gridcraft_formula::parse(text).ok();
                let cost = shared_cost(text, expr.as_ref());
                st.shared.insert(si, Shared { anchor: pos, expr, text: text.to_string(), unwrapped: *unwrapped, cost });
                Some(Formula::new(text))
            } else {
                let Some(sh) = st.shared.get(&si) else {
                    cx.warn("a shared formula refers to a missing master cell; kept the cached value");
                    return None;
                };
                // The parser's own test: bytes first (cheap), then characters, so a multibyte
                // master that failed to parse for another reason gets no false length warning.
                if sh.expr.is_none()
                    && sh.text.len() > gridcraft_formula::MAX_FORMULA_LEN
                    && sh.text.chars().count() > gridcraft_formula::MAX_FORMULA_LEN
                {
                    cx.warn(format!(
                        "a shared formula is longer than {} characters; kept the cached values of the cells that share it",
                        gridcraft_formula::MAX_FORMULA_LEN
                    ));
                    st.shared_copy_refused = true;
                    return None;
                }
                if !charge(&mut cx.shared_formula_bytes, extra_shared_cost(sh.cost), MAX_SHARED_FORMULA_BYTES) {
                    cx.warn("shared formulas expand to too much data; kept the cached values of the remaining cells that share them");
                    st.shared_copy_refused = true;
                    return None;
                }
                *unwrapped |= sh.unwrapped;
                Some(match &sh.expr {
                    Some(e) => {
                        let dr = pos.row as i64 - sh.anchor.row as i64;
                        let dc = pos.col as i64 - sh.anchor.col as i64;
                        Formula::from_expr(gridcraft_formula::adjust::shift_relative(e.clone(), dr, dc))
                    }
                    None => Formula::new(&sh.text),
                })
            }
        }
        "array" => {
            if text.is_empty() {
                return None;
            }
            let mut fm = Formula::new(text);
            let range = f.attr("ref").and_then(RangeRef::parse).unwrap_or(RangeRef::cell(pos));
            if !range.is_single() {
                push_dynamic(st, range);
            }
            if !dynamic {
                fm.array = Some(range);
            }
            Some(fm)
        }
        // Recorded by `read_data_table`; the cell keeps its value.
        "dataTable" => None,
        _ => {
            if text.is_empty() {
                None
            } else {
                Some(Formula::new(text))
            }
        }
    }
}

/// `2024-03-15`, `2024-03-15T10:30:00Z`, `10:30:00` → serial. A time-zone offset (`Z`,
/// `+05:30`, `-0800`, `-03`) is dropped and the wall-clock time kept, since serials carry no
/// zone; a malformed offset gives `None`.
pub fn parse_iso_datetime(s: &str, sys: DateSystem) -> Option<f64> {
    parse_iso_datetime_with(s, |y, m, d| serial_from_ymd(sys, y, m, d))
}

/// A `t="d"` cell's ISO 8601 value → serial, `Err` when its date part is before the workbook's
/// first day (1900-01-01, or 1904-01-01 in the 1904 system). The year is a calendar year, never
/// a DATE() argument, so `1899-12-31` is not read as year 3799.
fn parse_cell_iso_datetime(s: &str, sys: DateSystem) -> Option<Result<f64, ()>> {
    let epoch = match sys {
        DateSystem::D1900 => (1900, 1, 1),
        DateSystem::D1904 => (1904, 1, 1),
    };
    let before = std::cell::Cell::new(false);
    let serial = parse_iso_datetime_with(s, |y, m, d| {
        if (y, m, d) >= epoch {
            return serial_from_ymd(sys, y, m, d);
        }
        // The 1904 system's 1899-12-30 is the date part of a time (serial 0).
        if sys == DateSystem::D1904 && (y, m, d) == (1899, 12, 30) {
            return Some(0.0);
        }
        before.set(true);
        None
    });
    match serial {
        Some(n) => Some(Ok(n)),
        None if before.get() => Some(Err(())),
        None => None,
    }
}

/// [`parse_iso_datetime`] with `ymd` turning the date part (year, month 1–12, day 1–31) into a serial.
pub(crate) fn parse_iso_datetime_with(s: &str, ymd: impl Fn(i64, i64, i64) -> Option<f64>) -> Option<f64> {
    let s = s.trim_end_matches('Z');
    let (date, time) = match s.split_once('T') {
        Some((d, t)) => (d, Some(t)),
        None if s.contains(':') => ("", Some(s)),
        None => (s, None),
    };
    let mut serial = 0.0;
    if !date.is_empty() {
        let mut it = date.split('-');
        let y: i64 = it.next()?.parse().ok()?;
        let m: i64 = it.next()?.parse().ok()?;
        let d: i64 = it.next()?.parse().ok()?;
        if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
            return None;
        }
        serial = ymd(y, m, d)?;
    }
    if let Some(t) = time {
        let t = strip_utc_offset(t)?;
        let mut it = t.split(':');
        let h: f64 = it.next()?.parse().ok()?;
        let mi: f64 = it.next().unwrap_or("0").parse().ok()?;
        let se: f64 = it.next().unwrap_or("0").parse().ok()?;
        if !(0.0..24.0).contains(&h) || !(0.0..60.0).contains(&mi) || !(0.0..61.0).contains(&se) {
            return None;
        }
        serial += time_fraction(h, mi, se);
    }
    Some(serial)
}

/// Removes a trailing ISO 8601 offset (`+hh:mm`, `-hh:mm`, `+hhmm`, `-hhmm`, `+hh`, `-hh`) from
/// the time part of a date-time. `None` when the offset is malformed; the text unchanged when
/// there is none.
fn strip_utc_offset(t: &str) -> Option<&str> {
    let Some(i) = t.rfind(['+', '-']) else {
        return Some(t);
    };
    let head = t.get(..i)?;
    let off = t.get(i + 1..)?;
    if !off.is_ascii() {
        return None;
    }
    let (hh, mm) = match off.len() {
        2 => (off, "00"),
        4 => (off.get(..2)?, off.get(2..)?),
        5 if off.as_bytes().get(2) == Some(&b':') => (off.get(..2)?, off.get(3..)?),
        _ => return None,
    };
    if !hh.bytes().chain(mm.bytes()).all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (h, m): (u32, u32) = (hh.parse().ok()?, mm.parse().ok()?);
    (h <= 23 && m <= 59).then_some(head)
}

/// What one dependent of a shared formula costs: its printed text plus its expression tree.
fn shared_cost(text: &str, expr: Option<&Expr>) -> u64 {
    let mut nodes = 0u64;
    if let Some(e) = expr {
        e.walk(&mut |_| nodes = nodes.saturating_add(1));
    }
    let node = std::mem::size_of::<Expr>() as u64;
    (text.len() as u64).saturating_mul(2).saturating_add(nodes.saturating_mul(node)).saturating_add(64)
}

/// What one dependent of a shared formula costing `cost` is charged: its cost beyond an ordinary
/// formula cell's.
fn extra_shared_cost(cost: u64) -> u64 {
    cost.saturating_sub(SHARED_FORMULA_FREE_COST)
}

/// Adds `cost` to `used` when that stays within `cap`; `false` (and `used` unchanged) otherwise.
fn charge(used: &mut u64, cost: u64, cap: u64) -> bool {
    match used.checked_add(cost) {
        Some(total) if total <= cap => {
            *used = total;
            true
        }
        _ => false,
    }
}

/// The first `max` characters of `s`.
pub(crate) fn truncate_chars(s: &str, max: usize) -> String {
    match s.char_indices().nth(max) {
        Some((at, _)) => s.get(..at).unwrap_or(s).to_string(),
        None => s.to_string(),
    }
}

pub fn parse_sqref(s: Option<&str>) -> Vec<RangeRef> {
    s.unwrap_or("").split_whitespace().filter_map(RangeRef::parse).collect()
}

/// The settings of one `<x14:sparklineGroup>` beyond its type, series colour and markers.
fn read_sparkline_group(g: &El, id: u32, palette: &[u32]) -> SparklineGroup {
    let axis = |name: &str| match g.attr(name) {
        Some("group") => SparklineAxis::Group,
        Some("custom") => SparklineAxis::Custom,
        _ => SparklineAxis::Individual,
    };
    let color = |name: &str| g.child(name).map(|c| read_color(c, palette));
    let finite = |name: &str| g.attr_f64(name).filter(|v| v.is_finite());
    SparklineGroup {
        id,
        display_empty: match g.attr("displayEmptyCellsAs") {
            Some("gap") => SparklineEmpty::Gap,
            Some("span") => SparklineEmpty::Span,
            _ => SparklineEmpty::Zero,
        },
        high: g.flag("high", false),
        low: g.flag("low", false),
        first: g.flag("first", false),
        last: g.flag("last", false),
        negative: g.flag("negative", false),
        display_x_axis: g.flag("displayXAxis", false),
        display_hidden: g.flag("displayHidden", false),
        right_to_left: g.flag("rightToLeft", false),
        date_axis: g.flag("dateAxis", false),
        line_weight: finite("lineWeight").unwrap_or(0.75),
        min_axis: axis("minAxisType"),
        max_axis: axis("maxAxisType"),
        manual_min: finite("manualMin"),
        manual_max: finite("manualMax"),
        color_negative: color("colorNegative"),
        color_axis: color("colorAxis"),
        color_markers: color("colorMarkers"),
        color_first: color("colorFirst"),
        color_last: color("colorLast"),
        color_high: color("colorHigh"),
        color_low: color("colorLow"),
        date_range: g.child("f").map(|f| f.text.trim().to_string()).filter(|t| !t.is_empty()),
    }
}

/// Worksheet extensions: x14 data validations and sparklines.
fn read_ext(cx: &mut Ctx<'_>, e: &El, sheet: &mut Sheet, cf_kept_cells: &mut u64) {
    // Sparkline groups of several sparklines are numbered from 1 per sheet; 0 is a group of one.
    let mut group_id = sheet.sparklines.iter().map(|sp| sp.group.id).max().unwrap_or(0);
    for ext in e.kids("ext") {
        crate::extlist::read_sheet_ext(cx, ext);
        for c in &ext.children {
            match c.name.as_str() {
                "dataValidations" => {
                    for v in c.kids("dataValidation") {
                        if let Some(v) = read_validation(v) {
                            sheet.validations.push(v);
                        }
                    }
                }
                "sparklineGroups" => {
                    for g in c.kids("sparklineGroup") {
                        let kind = match g.attr("type") {
                            Some("column") => SparklineKind::Column,
                            Some("stacked") => SparklineKind::WinLoss,
                            _ => SparklineKind::Line,
                        };
                        let color = g.child("colorSeries").map(|c| read_color(c, &cx.palette)).unwrap_or_default();
                        let markers = g.flag("markers", false);
                        let list = g.child("sparklines").map(|s| s.kids("sparkline").collect::<Vec<_>>()).unwrap_or_default();
                        // A group of one needs no id: it is saved as its own group anyway.
                        let id = if list.len() > 1 {
                            group_id = group_id.saturating_add(1);
                            group_id
                        } else {
                            0
                        };
                        let group = read_sparkline_group(g, id, &cx.palette);
                        for s in list {
                            let source = s.child("f").map(|f| f.text.trim().to_string()).unwrap_or_default();
                            if let Some(cell) = s.child("sqref").and_then(|q| CellRef::parse(q.text.trim())) {
                                sheet.sparklines.push(Sparkline { cell, source, kind, color, markers, group: group.clone() });
                            }
                        }
                    }
                }
                "conditionalFormattings" => read_x14_cf(cx, c, sheet, cf_kept_cells),
                _ => {}
            }
        }
    }
}

/// `<pageMargins>` (worksheets and chart sheets), in inches.
pub(crate) fn read_page_margins(e: &El, pr: &mut gridcraft_model::PrintSettings) {
    for (i, k) in ["left", "right", "top", "bottom", "header", "footer"].iter().enumerate() {
        if let (Some(v), Some(slot)) = (e.attr_f64(k), pr.margins.get_mut(i)) {
            *slot = v.clamp(0.0, 50.0) as f32;
        }
    }
}

/// The orientation and paper size of a `<pageSetup>` (worksheets and chart sheets).
pub(crate) fn read_paper(e: &El, pr: &mut gridcraft_model::PrintSettings) {
    if e.attr("orientation") == Some("landscape") {
        pr.orientation = Orientation::Landscape;
    }
    let dimensions =
        e.attr("paperWidth").and_then(crate::tables::paper_dimension_pt).zip(e.attr("paperHeight").and_then(crate::tables::paper_dimension_pt));
    // A complete custom size (paperWidth and paperHeight) takes precedence over the paper ID. An
    // unknown custom size has no paper in the model: keep the default rather than use the ID.
    let paper = match dimensions {
        Some((w, h)) => gridcraft_model::paper::for_size(w, h).map(str::to_string),
        None => e.attr_u32("paperSize").and_then(paper_name),
    };
    if let Some(p) = paper {
        pr.paper = p;
        pr.paper_set = true;
    }
    pr.output = read_print_output(e);
}

/// The supplemental `pageSetup` attributes, each kept only when it's a valid `xsd:boolean`,
/// `xsd:unsignedInt` or enumeration value.
fn read_print_output(e: &El) -> gridcraft_model::PrintOutput {
    let flag = |k: &str| match e.attr(k)?.trim() {
        "1" | "true" => Some(true),
        "0" | "false" => Some(false),
        _ => None,
    };
    gridcraft_model::PrintOutput {
        black_and_white: flag("blackAndWhite"),
        draft: flag("draft"),
        cell_comments: e.attr("cellComments").and_then(|v| gridcraft_model::PrintComments::parse(v.trim())),
        errors: e.attr("errors").and_then(|v| gridcraft_model::PrintErrors::parse(v.trim())),
        // `PrintSettings::first_page_number` owns these two: an unused number (Automatic) isn't kept.
        first_page_number: None,
        use_first_page_number: None,
        horizontal_dpi: e.attr_u32("horizontalDpi"),
        vertical_dpi: e.attr_u32("verticalDpi"),
        copies: e.attr_u32("copies"),
        use_printer_defaults: flag("usePrinterDefaults"),
    }
}

/// `<headerFooter>` (worksheets and chart sheets).
pub(crate) fn read_header_footer(e: &El, pr: &mut gridcraft_model::PrintSettings) {
    for (tag, slot) in [
        ("oddHeader", &mut pr.header),
        ("oddFooter", &mut pr.footer),
        ("evenHeader", &mut pr.even_header),
        ("evenFooter", &mut pr.even_footer),
        ("firstHeader", &mut pr.first_header),
        ("firstFooter", &mut pr.first_footer),
    ] {
        // Excel caps each at 255 characters; a hostile file can't make them huge.
        *slot = e.child(tag).map(|h| h.text.chars().take(255).collect()).unwrap_or_default();
    }
    pr.different_first = e.flag("differentFirst", false);
    pr.different_odd_even = e.flag("differentOddEven", false);
    pr.hf_scale_with_doc = e.flag("scaleWithDoc", true);
    pr.hf_align_with_margins = e.flag("alignWithMargins", true);
}

/// A `rowBreaks`/`colBreaks` list (ECMA-376 18.3.1.73 / 18.3.1.14): the break positions below
/// `limit`, and the `(min, max)` extent across the other axis (`across` long) of each break that
/// doesn't span the whole sheet. A missing `max`, or `min` past `max`, reads as the whole sheet;
/// a `max` past the sheet is clamped to its last row or column.
fn read_breaks(e: &El, limit: u32, across: u32) -> (Vec<u32>, std::collections::BTreeMap<u32, (u32, u32)>) {
    let last = across.saturating_sub(1);
    let mut breaks = Vec::new();
    let mut extents = std::collections::BTreeMap::new();
    for b in e.kids("brk") {
        let Some(id) = b.attr_u32("id").filter(|&id| id > 0 && id < limit) else { continue };
        breaks.push(id);
        let Some(max) = b.attr_u32("max").map(|m| m.min(last)) else { continue };
        let min = b.attr_u32("min").unwrap_or(0);
        if min <= max && (min, max) != (0, last) {
            extents.insert(id, (min, max));
        }
    }
    (breaks, extents)
}

#[cfg(test)]
#[path = "tests/data_table_edge_tests.rs"]
mod data_table_edge_tests;

#[cfg(test)]
mod tests {
    use super::*;

    /// From storytold/gridcraft#2494: complete custom paper dimensions take precedence over the ID.
    #[test]
    fn custom_paper_dimensions_take_precedence_over_the_id() {
        let page_setup = |attrs: &[(&str, &str)]| El {
            name: "pageSetup".into(),
            attrs: attrs.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect(),
            ..El::default()
        };
        let mut pr = gridcraft_model::PrintSettings::default();
        read_paper(&page_setup(&[("paperSize", "9"), ("paperWidth", "140.315pc"), ("paperHeight", "198.6617pi")]), &mut pr);
        assert_eq!(pr.paper, "A1");
        let mut pr = gridcraft_model::PrintSettings::default();
        read_paper(&page_setup(&[("paperSize", "9"), ("paperHeight", "198.6617pi")]), &mut pr);
        assert_eq!(pr.paper, "A4");
    }

    #[test]
    fn shared_formula_budget_stops_expansion() {
        let expr = gridcraft_formula::parse("SUM(1,2,3)").ok();
        let cost = shared_cost("SUM(1,2,3)", expr.as_ref());
        assert!(cost > 64 + 4 * std::mem::size_of::<Expr>() as u64);
        let cap = cost * 3;
        let mut used = 0;
        assert!((0..3).all(|_| charge(&mut used, cost, cap)));
        assert!(!charge(&mut used, cost, cap));
        assert_eq!(used, cap);
        assert!(!charge(&mut used, u64::MAX, u64::MAX));
    }

    #[test]
    fn ordinary_shared_formulas_are_free_and_long_ones_pay_their_excess() {
        let text = r#"IF(AND(A1>0,B1<>""),VLOOKUP(C1,Sheet2!$A$1:$D$500,4,FALSE)*SUM(D1:D10)/COUNT(D1:D10),IFERROR(E1/F1,0))"#;
        let expr = gridcraft_formula::parse(text).ok();
        assert!(expr.is_some());
        assert_eq!(extra_shared_cost(shared_cost(text, expr.as_ref())), 0, "an ordinary formula costs nothing extra");
        let long = vec![format!("SUM({}1)", "1,".repeat(199)); 10].join("+");
        let expr = gridcraft_formula::parse(&long).ok();
        assert!(expr.is_some());
        let cost = shared_cost(&long, expr.as_ref());
        assert_eq!(extra_shared_cost(cost), cost - SHARED_FORMULA_FREE_COST);
        // A few thousand copies of a long master no longer fit the budget.
        assert!(extra_shared_cost(cost).saturating_mul(10_000) > MAX_SHARED_FORMULA_BYTES);
    }

    #[test]
    fn truncate_keeps_whole_characters() {
        assert_eq!(truncate_chars("ab\u{e9}d", 3), "ab\u{e9}");
        assert_eq!(truncate_chars("ab", 3), "ab");
    }

    #[test]
    fn iso_dates() {
        assert_eq!(parse_iso_datetime("1900-01-01", DateSystem::D1900), Some(1.0));
        assert_eq!(parse_iso_datetime("2024-01-01T12:00:00Z", DateSystem::D1900), Some(45292.5));
        assert_eq!(parse_iso_datetime("1904-01-02", DateSystem::D1904), Some(1.0));
        assert_eq!(parse_iso_datetime("06:00:00", DateSystem::D1900), Some(0.25));
        assert_eq!(parse_iso_datetime("garbage", DateSystem::D1900), None);
        assert_eq!(parse_iso_datetime("2024-13-01", DateSystem::D1900), None);
    }

    fn ctx(pkg: crate::package::Package<'_>) -> Ctx<'_> {
        Ctx::new(pkg)
    }

    /// #2159: the workbook-wide cell cap refuses the open once passed, across sheets.
    #[test]
    fn cells_past_the_workbook_cap_are_refused() {
        let bytes = crate::tests::minimal(r#"<sheetData><row r="1"><c r="A1"><v>1</v></c><c r="B1"><v>2</v></c></row></sheetData>"#, &[], "", "");
        let pkg = crate::package::Package::open(&bytes).unwrap();
        let mut cx = ctx(pkg);
        cx.cells = MAX_CELLS - 2;
        let (sheet, _) = read_sheet(&mut cx, "xl/worksheets/sheet1.xml", "Data").unwrap();
        assert_eq!(sheet.cells.len(), 2);
        assert!(matches!(read_sheet(&mut cx, "xl/worksheets/sheet1.xml", "Data"), Err(IoError::TooLarge(_))));
    }

    /// #2159: the cells of a row dropped for its row number still count against the cap, so a
    /// part read for many sheets can't parse cells uncounted.
    #[test]
    fn cells_of_dropped_rows_count_against_the_cap() {
        let rows = r#"<sheetData><row r="0"><c><v>1</v></c><c><v>2</v></c></row><row r="2000000"><c><v>3</v></c></row></sheetData>"#;
        let bytes = crate::tests::minimal(rows, &[], "", "");
        let pkg = crate::package::Package::open(&bytes).unwrap();
        let mut cx = ctx(pkg);
        let (sheet, _) = read_sheet(&mut cx, "xl/worksheets/sheet1.xml", "Data").unwrap();
        assert!(sheet.cells.is_empty(), "both rows are dropped");
        assert_eq!(cx.cells, 3);
        cx.cells = MAX_CELLS - 2;
        assert!(matches!(read_sheet(&mut cx, "xl/worksheets/sheet1.xml", "Data"), Err(IoError::TooLarge(_))));
    }

    #[test]
    fn sqref_keeps_more_than_ten_thousand_ranges() {
        let sq = (1..=12_000).map(|r| format!("A{r}")).collect::<Vec<_>>().join(" ");
        let ranges = parse_sqref(Some(&sq));
        assert_eq!(ranges.len(), 12_000);
        assert_eq!(ranges.last().copied(), RangeRef::parse("A12000"));
    }
}
