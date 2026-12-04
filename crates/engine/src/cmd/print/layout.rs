use super::header_footer::HF_FIXED_SIDE_MARGIN;
use super::metrics::{DOT_PT, RowPitch, page_dots};
use super::{
    Anchor, CellRef, Json, MAX_COLS, MAX_PAGES, MAX_ROWS, Orientation, PX_TO_PT, PageOrder, PrintSettings, RangeRef, Result, Sheet, Visibility,
    Workbook, bad, bool_param, split_sheet, str_param,
};

/// Cells in a page block above which only stored cells are visited (not every grid position).
pub(super) const DENSE_BLOCK: u64 = 60_000;

// ---------------------------------------------------------------- paper

/// Paper size in points, as named (see `gridcraft_model::paper`); unknown names, and the empty
/// name of a file that stated no paper, fall back to Letter.
pub fn paper_size(name: &str) -> (f32, f32) {
    known_paper(name).unwrap_or((612.0, 792.0))
}

/// Paper sizes in points, portrait: the shared paper table ([`gridcraft_model::paper`]), then the
/// further Excel papers print layout knows by name (Letter Small, A2, Folio, C/D/E sheets, the C
/// envelopes...).
pub(super) fn known_paper(name: &str) -> Option<(f32, f32)> {
    if let Some(size) = gridcraft_model::paper::size_pt(name) {
        return Some(size);
    }
    // Spaces, hyphens, underscores and parentheses don't matter: `Letter Small` and
    // `letter-small` are one name. No paper name is long; a huge one is not worth folding.
    if name.len() > 64 {
        return None;
    }
    let n = name.trim().to_ascii_lowercase().replace([' ', '-', '_', '(', ')'], "");
    Some(match n.as_str() {
        // Letter Small and Note are Letter-sized (ECMA-376 Part 1 §18.3.1.63).
        "lettersmall" | "note" => (612.0, 792.0),
        "a4small" => (595.28, 841.89),
        "a2" => (1190.55, 1683.78),
        "folio" => (612.0, 936.0),
        "quarto" => (609.45, 779.53),
        "10x14" => (720.0, 1008.0),
        "csheet" => (1224.0, 1584.0),
        "dsheet" => (1584.0, 2448.0),
        "esheet" => (2448.0, 3168.0),
        "envelopec4" => (649.13, 918.43),
        "envelopec5" => (459.21, 649.13),
        "envelopec6" => (323.15, 459.21),
        _ => return None,
    })
}

// ---------------------------------------------------------------- layout

/// The pagination of one sheet.
#[derive(Clone, Debug)]
pub struct SheetLayout {
    pub sheet: usize,
    pub settings: PrintSettings,
    pub page_w: f32,
    pub page_h: f32,
    /// Left, right, top, bottom, header, footer margins in points.
    pub margins: [f32; 6],
    pub scale: f32,
    pub area: RangeRef,
    pub row_bands: Vec<(u32, u32)>,
    pub col_bands: Vec<(u32, u32)>,
    /// Per column band, how it prints a column wider than the page ([`ColCut`]): such a column
    /// is cut to the page's width, and text running on past the cut continues on following
    /// pages. Missing entries are not cut.
    pub col_cuts: Vec<ColCut>,
    /// Pages in print order: (row band, column band).
    pub pages: Vec<(usize, usize)>,
    pub title_rows: Option<(u32, u32)>,
    pub title_cols: Option<(u32, u32)>,
    /// Heading sizes in sheet pixels (0 when headings are off).
    pub heading_w: f32,
    pub heading_h: f32,
    /// Manual page breaks apply (they don't when the sheet is fitted to pages).
    pub manual_breaks: bool,
    /// Manual row breaks split pages: no Fit To, or Fit To with an automatic page count tall
    /// (Excel still breaks at them, after scaling to the requested width).
    pub manual_row_breaks: bool,
    /// Manual column breaks split pages: no Fit To, or Fit To with an automatic page count wide.
    pub manual_col_breaks: bool,
    /// The page is a chart sheet's (an index into [`Workbook::chart_sheets`]): one page holding
    /// its chart scaled to the printable area. `sheet` is then the worksheet before it.
    pub chart_sheet: Option<usize>,
    /// The pages are a macro sheet's (an index into [`Workbook::macro_sheets`]), laid out like a
    /// worksheet's. `sheet` is then the worksheet before it; read the printed sheet through
    /// [`SheetLayout::sheet_in`].
    pub macro_sheet: Option<usize>,
    /// Index of a detached dialog print view, when present.
    pub dialog_sheet: Option<usize>,
    /// How much wider a column is on paper than on screen, for paginating (see
    /// [`print_col_scale`]).
    pub col_scale: f32,
}

impl SheetLayout {
    /// The printed sheet: a detached macro/dialog view, otherwise worksheet `sheet`.
    pub(crate) fn sheet_in<'a>(&self, wb: &'a Workbook) -> Option<&'a Sheet> {
        if let Some(di) = self.dialog_sheet {
            return wb.dialog_sheets.get(di).map(|d| &d.sheet);
        }
        match self.macro_sheet {
            Some(mi) => wb.macro_sheets.get(mi).map(|m| &m.sheet),
            None => wb.sheet(self.sheet),
        }
    }
    pub(super) fn k(&self) -> f32 {
        PX_TO_PT * self.scale
    }
    /// How column band `ci` prints a column wider than the page (not cut when it holds none).
    pub(crate) fn col_cut(&self, ci: usize) -> ColCut {
        self.col_cuts.get(ci).copied().unwrap_or_default()
    }
    /// Per column band, the column cut to the page ([`ColCut`]) whose text runs on across that
    /// band's pages, as Excel prints it: (the cut column, how many printable widths the band's
    /// page lies past the cut column's own page, the cut width in sheet pixels). Bands after the
    /// nearest cut column carry it; the cut column's own bands and those before any cut have none.
    pub(crate) fn cut_run_ons(&self) -> Vec<Option<(u32, usize, f32)>> {
        let mut last: Option<(u32, usize, f32)> = None;
        let mut out = Vec::with_capacity(self.col_bands.len());
        for (ci, &(c0, c1)) in self.col_bands.iter().enumerate() {
            let cut = self.col_cut(ci);
            if cut.width > 0.0 {
                if cut.offset <= 0.0 && c0 == c1 {
                    last = Some((c0, ci, cut.width));
                }
                out.push(None);
            } else {
                out.push(last.map(|(col, first, width)| (col, ci.saturating_sub(first), width)));
            }
        }
        out
    }
    pub(crate) fn avail(&self) -> (f32, f32) {
        let [l, r, t, b, ..] = self.margins;
        ((self.page_w - l - r).max(36.0), (self.page_h - t - b).max(36.0))
    }
    /// Left and right margins, in points, that header and footer sections line up with: the
    /// page's side margins with Align with Page Margins on, otherwise 0.7 inch on each side, at
    /// most a quarter of the page width.
    pub(crate) fn hf_sides(&self) -> (f32, f32) {
        if self.settings.hf_align_with_margins {
            (self.margins[0], self.margins[1])
        } else {
            let side = HF_FIXED_SIDE_MARGIN.min(self.page_w / 4.0);
            (side, side)
        }
    }
    /// Scale of header and footer text: the print scale with Scale with Document on, otherwise 1.
    pub(crate) fn hf_text_scale(&self) -> f32 {
        if self.settings.hf_scale_with_doc { self.scale } else { 1.0 }
    }
}

/// Options shared by the print commands.
#[derive(Clone, Debug, Default)]
pub struct PrintOptions {
    pub all_sheets: bool,
    /// Areas of the active sheet to print instead of its print area, in order (Print Selection).
    pub ranges: Vec<RangeRef>,
    pub fit_to_page: Option<bool>,
}

impl PrintOptions {
    pub(super) fn from_params(p: &Json, cmd: &str) -> Result<PrintOptions> {
        let all_sheets = match str_param(p, "sheets") {
            None | Some("active") => false,
            Some("all") | Some("workbook") => true,
            Some(other) => return Err(bad(cmd, format!("`sheets` must be active or all, not `{other}`"))),
        };
        let mut ranges = Vec::new();
        if let Some(r) = str_param(p, "range").map(str::trim).filter(|r| !r.is_empty()) {
            for part in split_areas(r) {
                ranges.push(RangeRef::parse(split_sheet(part.trim()).1.trim()).ok_or_else(|| bad(cmd, format!("not a range: `{r}`")))?);
            }
        }
        Ok(PrintOptions { all_sheets, ranges, fit_to_page: bool_param(p, "fitToPage") })
    }
}

/// Splits a multi-area reference at the commas outside quoted sheet names, so each area keeps
/// its own optional `Sheet!` prefix.
fn split_areas(r: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut start, mut quoted) = (0, false);
    for (i, c) in r.char_indices() {
        match c {
            '\'' => quoted = !quoted,
            ',' if !quoted => {
                parts.push(&r[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&r[start..]);
    parts
}

/// The range a sheet prints: its print area, else A1 to the end of what prints on the sheet
/// ([`print_ranges`]). `None` when there is nothing to print.
pub fn print_range(wb: &Workbook, sh: &Sheet) -> Option<RangeRef> {
    print_ranges(wb, sh).into_iter().next()
}

/// Every range a sheet prints, in print order: each range of its print area (Excel starts each
/// one on a new page), else A1 to the end of the cells that put something on paper
/// (formatting alone counts only as a fill or a border), merged ranges, spill ranges and visible drawing objects. Empty when there is
/// nothing to print.
pub fn print_ranges(wb: &Workbook, sh: &Sheet) -> Vec<RangeRef> {
    let areas = sh.print.print_areas();
    if !areas.is_empty() {
        return areas.into_iter().map(|a| trim_full(sh, a)).collect();
    }
    used_print_range(wb, sh).into_iter().collect()
}

/// Which stored cells put something on paper, as Excel decides where a sheet's printed range
/// ends: a cell with a value or a formula (even one showing nothing), or an empty cell whose
/// style shows (a fill or a border side). A cell carrying only a font, number format,
/// alignment or protection prints nothing, so columns or rows formatted far past the data add
/// no pages; nor does any cell in a hidden row. Styles are shared, so whether a style shows is
/// worked out once per style id.
struct OnPaper<'a> {
    wb: &'a Workbook,
    sh: &'a Sheet,
    /// Per style id: not yet looked at, or whether it shows on paper.
    styles: Vec<Option<bool>>,
    hidden_row: Option<(u32, bool)>,
}

impl<'a> OnPaper<'a> {
    fn new(wb: &'a Workbook, sh: &'a Sheet) -> Self {
        // Nonvisual formatting alone must leave no automatic range, so whole-workbook
        // printing can omit this sheet. The empty-workbook preview fallback lives in layouts.
        OnPaper { wb, sh, styles: vec![None; wb.styles.len()], hidden_row: None }
    }

    /// Whether the style of an empty cell shows on paper, looked up once per style id.
    fn style_shows(&mut self, cell: &gridcraft_model::Cell) -> bool {
        let slot = self.styles.get_mut(cell.style.0 as usize);
        match slot.as_deref().copied().flatten() {
            Some(shows) => shows,
            None => {
                let shows = style_shows_on_paper(self.wb.styles.get(cell.style));
                if let Some(slot) = slot {
                    *slot = Some(shows);
                }
                shows
            }
        }
    }

    /// Whether the stored cell `c` counts as something on a page.
    fn counts(&mut self, c: CellRef, cell: &gridcraft_model::Cell) -> bool {
        let hidden = match self.hidden_row {
            Some((r, h)) if r == c.row => h,
            _ => {
                let h = self.sh.is_row_hidden(c.row);
                self.hidden_row = Some((c.row, h));
                h
            }
        };
        if hidden {
            return false;
        }
        cell.has_content() || self.style_shows(cell)
    }
}

/// The part of a merged range that counts toward the printed range: a merge over whole columns
/// does not reach down (it would end at the grid's last row), nor one over whole rows right.
/// Each still counts in its other direction.
fn merge_extent(m: &RangeRef) -> RangeRef {
    let mut end = m.end;
    if m.is_full_cols() {
        end.row = m.start.row;
    }
    if m.is_full_rows() {
        end.col = m.start.col;
    }
    RangeRef::new(m.start, end)
}

/// A style that marks an empty cell on paper: a fill or any border side.
fn style_shows_on_paper(st: &gridcraft_model::Style) -> bool {
    let b = &st.borders;
    st.fill.pattern != gridcraft_model::PatternType::None || [b.left, b.right, b.top, b.bottom, b.diag_down, b.diag_up].iter().any(|l| !l.is_none())
}

/// Visit missing-cell intervals that inherit row fill ink. Row metadata cannot create a
/// footprint: only the stored cells bound both axes. Subtract explicit cells (including
/// unfilled overrides) and hidden columns without walking the row/column Cartesian product.
fn implicit_row_fill(wb: &Workbook, sh: &Sheet, mut visit: impl FnMut(u32, u32, u32)) {
    let Some(footprint) = sh.cells.used_range() else { return };
    let (r0, r1) = (footprint.start.row, footprint.end.row.min(MAX_ROWS - 1));
    let (c0, c1) = (footprint.start.col, footprint.end.col.min(MAX_COLS - 1));
    if r0 > r1 || c0 > c1 {
        return;
    }
    // Hidden column metadata splits the footprint into visible intervals once.
    let mut visible = Vec::new();
    let mut start = c0;
    for (&col, _) in sh.cols.range(c0..=c1).filter(|(_, info)| info.hidden) {
        if start < col {
            visible.push((start, col - 1));
        }
        start = col + 1;
    }
    if start <= c1 {
        visible.push((start, c1));
    }
    for (&row, info) in sh.rows.range(r0..=r1) {
        let Some(style) = info.style else { continue };
        let st = wb.styles.get(style);
        if sh.is_row_hidden(row) || st.fill.pattern == gridcraft_model::PatternType::None || !style_shows_on_paper(st) {
            continue;
        }
        let mut gap = |from: u32, to: u32| {
            let first = visible.partition_point(|&(_, end)| end < from);
            for &(a, b) in visible.iter().skip(first).take_while(|&&(a, _)| a <= to) {
                visit(row, from.max(a), to.min(b));
            }
        };
        // Sheet::style_id gives an explicit cell priority over the row, and the row
        // priority over a column style. Only missing cells therefore inherit this fill.
        let mut from = c0;
        for (col, _) in sh.cells.row(row, c0, c1) {
            if from < col {
                gap(from, col - 1);
            }
            from = col + 1;
        }
        if from <= c1 {
            gap(from, c1);
        }
    }
}

/// A1 to the end of the cells that put something on paper, merged ranges, spill ranges and
/// visible drawing objects; text overflowing past that widens the range to the columns its
/// drawn text reaches (as Excel prints those column bands, blank pages included).
fn used_print_range(wb: &Workbook, sh: &Sheet) -> Option<RangeRef> {
    let mut on_paper = OnPaper::new(wb, sh);
    let mut end: Option<CellRef> = None;
    let grow_to = |e: &mut Option<CellRef>, row: u32, col: u32| {
        *e = Some(e.map_or(CellRef::new(row, col), |x| CellRef::new(x.row.max(row), x.col.max(col))));
    };
    // Counted cells holding a value that can spill (numbers never do).
    let mut spill_from = Vec::new();
    for (c, cell) in sh.cells.iter() {
        if on_paper.counts(c, cell) {
            grow_to(&mut end, c.row, c.col);
            if !cell.value.is_empty() && !matches!(cell.value, gridcraft_core::Value::Number(_)) {
                spill_from.push(c);
            }
        }
    }
    implicit_row_fill(wb, sh, |row, _, end_col| grow_to(&mut end, row, end_col));
    for r in sh.spill_ranges.values() {
        grow_to(&mut end, r.end.row, r.end.col);
    }
    for m in sh.merges.iter().map(merge_extent) {
        grow_to(&mut end, m.end.row, m.end.col);
    }
    // Text spilling over the empty cells to its right prints where its drawn text reaches. When
    // formatting-only cells are stored past the counted range, the text keeps printing over them
    // up to the last stored column and no further (as Excel prints those sheets).
    if let Some(e) = end {
        let stored = sh.cells.used_range().map_or(0, |u| u.end.col);
        let reach = overflow_reach(wb, sh, &spill_from, e.col);
        grow_to(&mut end, e.row, if stored > e.col { reach.min(stored) } else { reach });
    }
    let mut r = end.map(|e| RangeRef::new(CellRef::new(0, 0), e));
    let mut grow = |a: &Anchor| {
        // A collapsed object (zero height or width) draws nothing, so Excel gives it no room.
        if a.width <= 0.0 || a.height <= 0.0 {
            return;
        }
        let x = sh.col_left(a.cell.col) + a.dx as f64;
        let y = sh.row_top(a.cell.row) + a.dy as f64;
        let end = CellRef::new(sh.row_at(y + a.height.max(0.0) as f64), sh.col_at(x + a.width.max(0.0) as f64));
        let ar = RangeRef::new(a.cell, end);
        r = Some(r.map_or(ar, |u| u.union(&ar)));
    };
    for c in sh.charts.iter().filter(|o| !o.hidden && !o.no_print) {
        grow(&c.anchor);
    }
    for i in sh.images.iter().filter(|o| !o.hidden && !o.no_print) {
        grow(&i.anchor);
    }
    for s in sh.shapes.iter().filter(|o| !o.hidden && !o.no_print) {
        grow(&s.anchor);
    }
    // Form controls whose "Print object" setting is on print like any other drawing object.
    for c in sh.controls.iter().filter(|o| o.print) {
        grow(&c.anchor);
    }
    // Embedded (OLE) objects and ActiveX controls aren't drawn, but they print and take room.
    for o in sh.embedded_objects.iter().filter(|o| o.print) {
        grow(&o.anchor);
    }
    // SmartArt diagrams aren't drawn either, but they print and take room like any drawing.
    for o in sh.diagram_frames.iter().filter(|o| !o.hidden && !o.no_print) {
        grow(&o.anchor);
    }
    // Without a print area Excel prints from A1: leading empty rows and columns print as blank
    // space, and pages that fall wholly inside them print as blank pages.
    r.map(|r| RangeRef::new(CellRef::new(0, 0), r.end))
}

/// The last column the drawn text of the cells `from` runs over, or `reach` when none passes
/// it. A cell the drawing skips (in a hidden or zero-height row, or a hidden or zero-width
/// column) spills nothing, and a column wider than the page runs its text on over its own
/// continuation pages instead (Excel prints those two pages and no more). Measured at the
/// sheet's print scale, as the pages are drawn.
fn overflow_reach(wb: &Workbook, sh: &Sheet, from: &[CellRef], mut reach: u32) -> u32 {
    let s = (sh.print.scale.clamp(10, 400) as f32) / 100.0;
    let (pw, _, m) = page_geometry(&sh.print);
    let room = (pw - m[0] - m[1]).max(36.0);
    let mut fonts = None;
    for &c in from {
        let w = sh.col_width(c.col) * PX_TO_PT * s;
        if sh.row_height(c.row) <= 0.0 || w <= 0.0 || w > room {
            continue;
        }
        let Some(cell) = sh.cells.get(c) else { continue };
        if let Some(x) = super::text::right_overflow_end(wb, sh, (c, cell), &sh.merges, (PX_TO_PT * s, s), &mut fonts) {
            reach = reach.max(x);
        }
    }
    reach
}

/// Whole rows/columns are trimmed to the used range.
fn trim_full(sh: &Sheet, r: RangeRef) -> RangeRef {
    if !(r.is_full_cols() || r.is_full_rows()) {
        return r;
    }
    match sh.used_range() {
        Some(u) => r.intersection(&RangeRef::new(CellRef::new(0, 0), u.end)).unwrap_or(RangeRef::cell(r.start)),
        None => RangeRef::cell(r.start),
    }
}

/// Splits `start..=end` into bands whose sizes fit `avail(band_start)`; `breaks` force a new
/// band before a line. Stops after `cap` bands.
pub(super) fn bands(start: u32, end: u32, size: impl Fn(u32) -> f32, avail: impl Fn(u32) -> f32, breaks: &[u32], cap: usize) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    let mut cur = start;
    let mut used = 0.0f32;
    let mut room = avail(start);
    let mut line = start;
    loop {
        let sz = size(line);
        let manual = line > cur && breaks.binary_search(&line).is_ok();
        if line > cur && (manual || used + sz > room + 0.01) {
            out.push((cur, line - 1));
            if out.len() >= cap {
                return out;
            }
            cur = line;
            used = 0.0;
            room = avail(line);
        }
        used += sz;
        if line >= end {
            break;
        }
        line += 1;
    }
    out.push((cur, end));
    out
}

/// [`bands`] for columns, except that a line wider than an empty page's room (`avail` at that
/// line, when positive) is cut to that room and printed alone on its page, as Excel prints such
/// a column; `more(line, room)` continuation pages follow it, for text running on past the cut.
/// The line after it starts a new page. Bands are filled to `avail` less `reserve`
/// ([`col_band_reserve`]); the wide test and the cut use the whole of `avail`. Returns the bands
/// and, per band, its [`ColCut`].
// One pagination pass's inputs; bundling them would only rename them.
#[allow(clippy::too_many_arguments)]
pub(super) fn bands_cut_wide(
    start: u32,
    end: u32,
    size: impl Fn(u32) -> f32,
    avail: impl Fn(u32) -> f32,
    breaks: &[u32],
    cap: usize,
    more: impl Fn(u32, f32) -> usize,
    reserve: f32,
) -> (Vec<(u32, u32)>, Vec<ColCut>) {
    let mut out = Vec::new();
    let mut cuts = Vec::new();
    let mut cur = start;
    let mut used = 0.0f32;
    let mut room = (avail(start) - reserve).max(1.0);
    let mut line = start;
    loop {
        let sz = size(line);
        let empty_room = avail(line);
        let wide = sz.is_finite() && empty_room > 0.0 && sz > empty_room + 0.01;
        let manual = line > cur && breaks.binary_search(&line).is_ok();
        if line > cur && (manual || wide || used + sz > room + 0.01) {
            out.push((cur, line - 1));
            cuts.push(ColCut::default());
            if out.len() >= cap {
                return (out, cuts);
            }
            cur = line;
            used = 0.0;
            room = (avail(line) - reserve).max(1.0);
        }
        if wide {
            // The cut line's page, then one page per further printable width its text reaches.
            for i in 0..=more(line, empty_room) {
                out.push((line, line));
                cuts.push(ColCut { offset: i as f32 * empty_room, width: empty_room });
                if out.len() >= cap {
                    return (out, cuts);
                }
            }
            if line >= end {
                return (out, cuts);
            }
            line += 1;
            cur = line;
            used = 0.0;
            room = (avail(line) - reserve).max(1.0);
            continue;
        }
        used += sz;
        if line >= end {
            break;
        }
        line += 1;
    }
    out.push((cur, end));
    cuts.push(ColCut::default());
    (out, cuts)
}

/// How a band of columns prints a column wider than the page (sheet pixels): `width` is the
/// width the column is cut to (0 when the band is not cut) and `offset` how far into the column's
/// text a continuation page starts (0 on the cut column's own page).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColCut {
    pub offset: f32,
    pub width: f32,
}

/// [`split_bands`] for printing: the same bands, except that a column wider than the page is
/// cut to the page's width, followed by pages for the text running on past the cut
/// ([`bands_cut_wide`]), unless the sheet is fitted to a number of pages wide. Returns the row
/// bands, the column bands and each column band's [`ColCut`].
pub(crate) fn split_bands_pieces(wb: &Workbook, sh: &Sheet, lay: &SheetLayout, cap: usize) -> (Bands, Bands, Vec<ColCut>) {
    let (rows, cols) = split_bands(wb, sh, lay, cap);
    let k = lay.k();
    let aw = lay.avail().0 / k;
    let title_w = |start: u32| -> f32 {
        match lay.title_cols {
            Some((a, b)) if a < start => (a..=b.min(start - 1)).map(|c| sh.col_width(c) * lay.col_scale).sum(),
            _ => 0.0,
        }
    };
    let room = |start: u32| aw - lay.heading_w - title_w(start);
    // Fit To a page count wide picks the scale so the columns fit: no cut (as before).
    // `manual_col_breaks` is off exactly when the sheet is fitted to a page count wide.
    let wide = |&(a, b): &(u32, u32)| (a..=b).any(|c| room(c) > 0.0 && sh.col_width(c) * lay.col_scale > room(c) + 0.01);
    if !lay.manual_col_breaks || !cols.iter().any(wide) {
        let cuts = vec![ColCut::default(); cols.len()];
        return (rows, cols, cuts);
    }
    let mut cb: Vec<u32> = lay.settings.col_breaks.clone();
    cb.sort_unstable();
    let area = lay.area;
    // Continuation pages: as many printable widths as the longest text of the column (in the
    // printed rows) runs on past the cut and past the columns printed after it.
    let more = |col: u32, cut: f32| -> usize {
        let cut_pt = cut * k;
        if cut_pt.is_nan() || cut_pt <= 0.0 {
            return 0;
        }
        let column = RangeRef::new(CellRef::new(area.start.row, col), CellRef::new(area.end.row, col));
        let mut fonts = None;
        let reach = sh
            .cells
            .iter_range(column)
            .filter(|(c, _)| sh.row_height(c.row) > 0.0)
            .filter_map(|cell| super::text::cut_text_reach(wb, sh, cell, &sh.merges, (k, lay.scale), cut_pt, &mut fonts))
            .fold(0.0f32, f32::max);
        // The columns printed after the cut one carry the text on across their own pages (as
        // Excel prints it): only text reaching past the last of them needs pages of its own.
        let rest: f32 = (col.saturating_add(1)..=area.end.col).map(|c| sh.col_width(c) * k).sum();
        // Saturating float-to-int conversion: a hostile reach only meets the page cap, and a
        // negative count is 0.
        ((reach - cut_pt - rest) / cut_pt).ceil().max(0.0) as usize
    };
    let (cols, cuts) = bands_cut_wide(area.start.col, area.end.col, |c| sh.col_width(c) * lay.col_scale, room, &cb, cap, more, col_band_reserve(lay));
    (rows, cols, cuts)
}

fn title_span(t: Option<(u32, u32)>, max: u32) -> Option<(u32, u32)> {
    let (a, b) = t?;
    let (a, b) = (a.min(b), a.max(b));
    if a >= max {
        return None;
    }
    // Repeated titles are capped (Excel needs them to fit on a page anyway).
    Some((a, b.min(max - 1).min(a.saturating_add(499))))
}

/// Advance of the digits, in em, of fonts whose digits share one width: Excel sizes columns by it.
/// Names are matched trimmed and lower-cased with Unicode rules (stored Japanese names use
/// full-width Latin letters), after stripping one matching pair of single or double quotes.
/// MS Sans Serif (a bitmap screen font) and the Arial charset names
/// (Arial Cyr, Tur, CE, Baltic, Greek) map to Arial: Excel prints their text in Arial, and the
/// printed column widths follow (an MS Sans Serif 10 default column prints at Arial 10's width).
/// Liberation Sans is metric-compatible with Arial. Sans, Sans-Serif, sans serif, Helvetica
/// (any name starting with Helvetica), Geneva, Clear Sans and Droid Sans Fallback use Arial's
/// printed digits too. Cambria uses the same width, measured from Excel's printed page counts.
/// SimSun, NSimSun, MS Gothic and MS PGothic have half-width digits: half an em.
pub(super) fn digit_em(font: &str) -> Option<f32> {
    let name = font.trim().to_lowercase();
    let name = name
        .strip_prefix('\'')
        .and_then(|s| s.strip_suffix('\''))
        .or_else(|| name.strip_prefix('"').and_then(|s| s.strip_suffix('"')))
        .unwrap_or(&name);
    let units = match name {
        "calibri" => 1038.0,
        "arial" | "ms sans serif" | "arial cyr" | "arial tur" | "arial ce" | "arial baltic" | "arial greek" => 1139.0,
        "liberation sans" | "sans" | "sans-serif" | "sans serif" | "geneva" | "clear sans" | "droid sans fallback" | "cambria" => 1139.0,
        n if n.starts_with("helvetica") => 1139.0,
        "times new roman" => 1024.0,
        "courier new" => 1229.0,
        "verdana" => 1302.0,
        "simsun" | "宋体" | "nsimsun" | "新宋体" | "ms gothic" | "ｍｓ ゴシック" | "ms pgothic" | "ｍｓ ｐゴシック" => 1024.0,
        _ => return None,
    };
    Some(units / 2048.0)
}

/// How much wider a column prints than its on-screen width, for paginating. A column's width is
/// a number of characters of the workbook's default font (screen pixels / 7). On screen a
/// character is that font's digit width in whole pixels at 96 dpi, 7 for Calibri 11. Excel prints
/// it at the printer's resolution instead, as whole printer dots, with the same character count.
/// Measured in Excel 365 on fit-to-width scales, assuming a 600 dpi printer: Calibri 11 prints 47
/// dots (5.64 pt) a character, so a column is 7.4% wider on paper; Arial 10, Times New Roman 12,
/// Verdana 10 and Calibri 16 match the same rule. MS Sans Serif and the Arial charset names use
/// Arial's digits (Excel prints them in Arial). Liberation Sans, Sans, Sans-Serif, sans serif,
/// Helvetica (including all names starting with Helvetica), Geneva, Clear Sans and Droid Sans
/// Fallback also use Arial's digits; Cambria uses the same measured width. Fonts not listed use
/// Calibri's digits.
pub(crate) fn print_col_scale(wb: &Workbook) -> f32 {
    const DPI: f32 = 600.0;
    let font = &wb.styles.get(gridcraft_model::StyleId::DEFAULT).font;
    let size = if font.size.is_finite() && font.size > 0.0 { font.size.clamp(1.0, 409.0) } else { 11.0 };
    let em = digit_em(&font.name).unwrap_or(1038.0 / 2048.0);
    let dots = ((size * DPI / 72.0).round() * em).round().max(1.0);
    // Printed points per character, over the 7 screen pixels (5.25 pt) a character is stored as.
    (dots * 72.0 / DPI) / (7.0 * PX_TO_PT)
}

/// [`print_col_scale`] per sheet pixel of this workbook: a column's model width counts digits of
/// the Normal font's screen digit width ([`Workbook::digit_width`]), 7 px for Calibri 11, so a
/// column of N characters prints N printed characters whatever that digit width is. Equal to
/// [`print_col_scale`] for a 7 px digit.
pub(crate) fn printed_col_scale(wb: &Workbook) -> f32 {
    let dw = wb.digit_width();
    if dw == gridcraft_model::DEFAULT_DIGIT_WIDTH {
        return print_col_scale(wb);
    }
    print_col_scale(wb) * (gridcraft_model::DEFAULT_DIGIT_WIDTH / dw) as f32
}

/// Page width and height and the margins (left, right, top, bottom, header, footer), in points,
/// of a page setup.
fn page_geometry(st: &PrintSettings) -> (f32, f32, [f32; 6]) {
    let (mut pw, mut ph) = paper_size(&st.paper);
    if st.orientation == Orientation::Landscape {
        std::mem::swap(&mut pw, &mut ph);
    }
    let inch = |i: usize| st.margins.get(i).copied().filter(|v| v.is_finite()).unwrap_or(0.5).clamp(0.0, 20.0) * 72.0;
    let mut margins = [inch(0), inch(1), inch(2), inch(3), inch(4), inch(5)];
    // Keep at least an inch of printable space.
    for (a, b, total) in [(0usize, 1usize, pw), (2, 3, ph)] {
        let sum = margins[a] + margins[b];
        if total - sum < 72.0 {
            let f = ((total - 72.0).max(0.0)) / sum.max(1.0);
            margins[a] *= f;
            margins[b] *= f;
        }
    }
    (pw, ph, margins)
}

/// The one page of a chart sheet: its own page setup, the chart scaled to fill the printable
/// area (Excel's default for chart sheets).
fn layout_chart_sheet(wb: &Workbook, ci: usize) -> Option<SheetLayout> {
    let cs = wb.chart_sheets.get(ci)?;
    let (page_w, page_h, margins) = page_geometry(&cs.print);
    Some(SheetLayout {
        sheet: cs.before.min(wb.sheets.len().saturating_sub(1)),
        settings: cs.print.clone(),
        page_w,
        page_h,
        margins,
        scale: 1.0,
        area: RangeRef::cell(CellRef::new(0, 0)),
        row_bands: vec![(0, 0)],
        col_bands: vec![(0, 0)],
        col_cuts: vec![],
        pages: vec![(0, 0)],
        title_rows: None,
        title_cols: None,
        heading_w: 0.0,
        heading_h: 0.0,
        manual_breaks: false,
        manual_row_breaks: false,
        manual_col_breaks: false,
        chart_sheet: Some(ci),
        macro_sheet: None,
        dialog_sheet: None,
        col_scale: 1.0,
    })
}

/// Paginates one sheet.
pub fn layout_sheet(wb: &Workbook, si: usize, opts: &PrintOptions, range_override: Option<RangeRef>) -> Option<SheetLayout> {
    layout_of(wb, wb.sheet(si)?, (si, None), opts, range_override)
}

/// Paginates a visible macro sheet's used range over its own page setup, like a worksheet's.
fn layout_macro_sheet(wb: &Workbook, mi: usize, opts: &PrintOptions) -> Option<SheetLayout> {
    let ms = wb.macro_sheets.get(mi)?;
    let si = ms.before.min(wb.sheets.len().saturating_sub(1));
    layout_of(wb, &ms.sheet, (si, Some(mi)), opts, None)
}

/// Paginates `sh`: the workbook's sheet `si`, or macro sheet `mi` when `at` is `(si, Some(mi))`.
fn layout_of(wb: &Workbook, sh: &Sheet, at: (usize, Option<usize>), opts: &PrintOptions, range_override: Option<RangeRef>) -> Option<SheetLayout> {
    let (si, macro_sheet) = at;
    let st = sh.print.clone();
    let (pw, ph, margins) = page_geometry(&st);
    let area = match range_override {
        Some(r) => trim_full(sh, r),
        None => print_range(wb, sh).unwrap_or(RangeRef::cell(CellRef::new(0, 0))),
    };
    // A print area from a file or JSON can name coordinates past the grid; pagination walks every
    // line of the area (zero-height rows never fill a band), so it is held to the grid first.
    let area = RangeRef::new(
        CellRef::new(area.start.row.min(MAX_ROWS - 1), area.start.col.min(MAX_COLS - 1)),
        CellRef::new(area.end.row.min(MAX_ROWS - 1), area.end.col.min(MAX_COLS - 1)),
    );
    let title_rows = title_span(st.title_rows, MAX_ROWS);
    let title_cols = title_span(st.title_cols, MAX_COLS);
    let digits = format!("{}", area.end.row + 1).len() as f32;
    let (heading_w, heading_h) = if st.headings { (10.0 + 7.0 * digits, sh.default_row_height.clamp(10.0, 60.0)) } else { (0.0, 0.0) };
    let fit = match opts.fit_to_page {
        Some(true) => Some((1u16, 1u16)),
        Some(false) => None,
        None => st.fit_to.filter(|(w, h)| *w > 0 || *h > 0),
    };
    let mut lay = SheetLayout {
        sheet: si,
        settings: st.clone(),
        page_w: pw,
        page_h: ph,
        margins,
        scale: (st.scale.clamp(10, 400) as f32) / 100.0,
        area,
        row_bands: vec![],
        col_bands: vec![],
        col_cuts: vec![],
        pages: vec![],
        title_rows,
        title_cols,
        heading_w,
        heading_h,
        manual_breaks: fit.is_none(),
        // An axis with a page count ignores its manual breaks; an automatic (0) axis keeps them.
        manual_row_breaks: fit.is_none_or(|(_, h)| h == 0),
        manual_col_breaks: fit.is_none_or(|(w, _)| w == 0),
        chart_sheet: None,
        macro_sheet,
        dialog_sheet: None,
        col_scale: printed_col_scale(wb),
    };
    // Without a print area the pages below and to the right of everything on the sheet are left
    // out (Excel prints each band of columns down to its last cell); a print area prints its grid.
    let trim_empty = range_override.is_none() && sh.print.print_areas().is_empty();
    let paginate = |lay: &mut SheetLayout| {
        (lay.row_bands, lay.col_bands, lay.col_cuts) = split_bands_pieces(wb, sh, lay, MAX_PAGES);
    };
    match fit {
        Some((fw, fh)) => {
            let total_w: f32 = (area.start.col..=area.end.col).map(|c| sh.col_width(c)).sum::<f32>() * lay.col_scale + heading_w;
            // The sheet's printed height at 100 %, in points: rows at their printed pitch.
            let total_h_pt: f32 = if area.height() > 200_000 {
                f32::INFINITY
            } else {
                let pitch = RowPitch::new(wb, sh, 1.0);
                let head = if heading_h > 0.0 { pitch.dots_px(heading_h) as f32 * DOT_PT } else { 0.0 };
                pitch.span_pt((area.start.row, area.end.row)) + head
            };
            let (aw, ah) = lay.avail();
            let sw = if fw > 0 { aw * fw as f32 / (total_w * PX_TO_PT).max(1.0) } else { f32::INFINITY };
            let sh_ = if fh > 0 { ah * fh as f32 / total_h_pt.max(1.0) } else { f32::INFINITY };
            // Excel fits in whole percents, rounding down.
            let pct = (sw.min(sh_).min(1.0) * 100.0).floor().clamp(10.0, 100.0);
            lay.scale = pct / 100.0;
            for _ in 0..40 {
                paginate(&mut lay);
                let ok_w = fw == 0 || lay.col_bands.len() <= fw as usize;
                let ok_h = fh == 0 || lay.row_bands.len() <= fh as usize;
                if (ok_w && ok_h) || lay.scale <= 0.1 {
                    break;
                }
                lay.scale = (((lay.scale * 100.0).round() * 0.97).floor().max(10.0)) / 100.0;
            }
        }
        None => paginate(&mut lay),
    }
    // The printed pages, once the bands (and Fit To's scale) are settled: `printed_reach` visits
    // every stored cell and object, so it does not run on each of Fit To's tries.
    let reach = if trim_empty { printed_reach(wb, sh, &lay) } else { None };
    lay.pages = match reach {
        Some(reach) => printed_page_sequence(&reach, lay.settings.page_order, MAX_PAGES),
        None => page_sequence(lay.row_bands.len(), lay.col_bands.len(), lay.settings.page_order, MAX_PAGES),
    };
    Some(lay)
}

/// The pages of a sheet `rows` pages tall and `cols` pages wide as (row band, column band), in
/// print order, at most `cap` of them: down each column of pages, then over to the next (Excel's
/// default), or over each row of pages, then down to the next.
pub(crate) fn page_sequence(rows: usize, cols: usize, order: PageOrder, cap: usize) -> Vec<(usize, usize)> {
    let (outer, inner) = match order {
        PageOrder::DownThenOver => (cols, rows),
        PageOrder::OverThenDown => (rows, cols),
    };
    (0..outer)
        .flat_map(|o| {
            (0..inner).map(move |i| match order {
                PageOrder::DownThenOver => (i, o),
                PageOrder::OverThenDown => (o, i),
            })
        })
        .take(cap)
        .collect()
}

/// Per column band, the number of row bands printed in it: page (r, c) prints when some page
/// at or below and at or to the right of it (r2 >= r, c2 >= c) has something on it (a stored
/// cell that puts something on paper ([`OnPaper`]), a spill range, a merged range, a printing drawing
/// object, part of a table's range, or text overflowing into it from a cell in an earlier column,
/// as the drawing lets it). The counts never grow from left to right. `None` when nothing lies on
/// any page (the caller then prints the full grid).
fn printed_reach(wb: &Workbook, sh: &Sheet, lay: &SheetLayout) -> Option<Vec<usize>> {
    let (row_bands, col_bands) = (&lay.row_bands, &lay.col_bands);
    // The lowest occupied row band of each column band.
    let mut last: Vec<Option<usize>> = vec![None; col_bands.len()];
    // Marks the rectangle ending in row r1 over columns c0..=c1 (only its lowest row matters). Bands stop at a page cap, so what lies
    // past the last band counts on the last band (everything before it prints).
    // A column cut to the page prints continuation bands for the text running on past the cut:
    // per column band, its index among the cut column's continuation bands (1, 2, ...; None on
    // other bands), and per cut column its cut width (sheet pixels).
    let mut cont: Vec<Option<usize>> = Vec::with_capacity(col_bands.len());
    let mut cut_cols: Vec<(u32, f32)> = Vec::new();
    let mut first_cut: Option<(u32, usize)> = None;
    for (ci, &(c0, c1)) in col_bands.iter().enumerate() {
        let cut = lay.col_cut(ci);
        let idx = if cut.width > 0.0 && c0 == c1 {
            match first_cut {
                Some((col, first)) if col == c0 && cut.offset > 0.0 => Some(ci.saturating_sub(first)),
                _ => {
                    first_cut = Some((c0, ci));
                    cut_cols.push((c0, cut.width));
                    None
                }
            }
        } else {
            first_cut = None;
            None
        };
        cont.push(idx);
    }
    // Marks the rectangle ending in row r1 over columns c0..=c1. `limit` (for a cell in a cut
    // column) is how many of that column's continuation bands its text reaches; the others
    // stay unmarked by it.
    let mut mark_in = |r1: u32, c0: u32, c1: u32, limit: Option<(u32, usize)>| {
        let (Some(first), Some(end), Some(col_end)) = (row_bands.first(), row_bands.last(), col_bands.last()) else { return };
        if r1 < first.0 {
            return;
        }
        // The band holding the rectangle's lowest row on the pages.
        let rb = row_bands.partition_point(|b| b.1 < r1.min(end.1));
        if row_bands.get(rb).is_none_or(|b| b.0 > r1) {
            return;
        }
        let from = col_bands.partition_point(|b| b.1 < c0.min(col_end.1));
        for (ci, b) in col_bands.iter().enumerate().skip(from) {
            if b.0 > c1 {
                break;
            }
            if let (Some((col, n)), Some(Some(o))) = (limit, cont.get(ci))
                && b.0 == col
                && *o > n
            {
                continue;
            }
            if let Some(slot) = last.get_mut(ci) {
                *slot = Some(slot.map_or(rb, |v| v.max(rb)));
            }
        }
    };
    // Text overflows rightward only (overflow to the left lands on bands the cell's own band
    // already keeps), and only matters when a later band of columns exists.
    let last_band_start = col_bands.last().map_or(0, |b| b.0);
    let page_scale = (lay.k(), lay.scale);
    // Repeated title rows print at the top of every later page, so what they put on paper keeps
    // every row band of its column bands (Excel prints those pages even when nothing else is on
    // them). Only the title rows above the last row band repeat on it; with a single row band
    // there is nothing to extend. `repeat` maps rows r0..=r1 to the row marking the last band.
    let repeat = match (lay.title_rows, row_bands.last()) {
        (Some((a, b)), Some(lastb)) if row_bands.len() > 1 && a < lastb.0 => Some((a, b.min(lastb.0 - 1), lastb.1)),
        _ => None,
    };
    let repeats = |r0: u32, r1: u32| repeat.filter(|&(a, b, _)| r0 <= b && a <= r1).map(|t| t.2);
    // Repeated title columns print at the left of every page; when they put anything on paper,
    // Excel prints every row band of the printed range in every band of columns (blank pages
    // included). Title columns holding nothing printable leave the usual trimming in place.
    let in_titles = |col: u32| lay.title_cols.is_some_and(|(a, b)| a <= col && col <= b);
    let mut titled = false;
    let mut fonts = None;
    let mut on_paper = OnPaper::new(wb, sh);
    for (c, cell) in sh.cells.iter() {
        if !on_paper.counts(c, cell) {
            continue;
        }
        let drawn = sh.row_height(c.row) > 0.0 && sh.col_width(c.col) > 0.0;
        let end = if drawn && c.col < last_band_start {
            super::text::right_overflow_end(wb, sh, (c, cell), &sh.merges, page_scale, &mut fonts)
        } else {
            None
        };
        let c1 = end.map_or(c.col, |e| e.max(c.col));
        // In a column cut to the page, the cell reaches a continuation band only when its text
        // runs on past that band's left edge, counted as the continuation bands are.
        let limit = cut_cols.iter().find(|t| t.0 == c.col).map(|&(col, width)| {
            let reached = if drawn { cut_reach_pages(wb, sh, lay, (c, cell), width, &mut fonts) } else { 0 };
            (col, reached)
        });
        titled |= in_titles(c.col);
        mark_in(c.row, c.col, c1, limit);
        if let Some(r) = repeats(c.row, c.row) {
            mark_in(r, c.col, c1, limit);
        }
    }
    let mut mark = |r1: u32, c0: u32, c1: u32| mark_in(r1, c0, c1, None);
    implicit_row_fill(wb, sh, &mut mark);
    for t in &sh.tables {
        mark(t.range.end.row, t.range.start.col, t.range.end.col);
    }
    for r in sh.spill_ranges.values() {
        mark(r.end.row, r.start.col, r.end.col);
    }
    for m in sh.merges.iter().map(merge_extent) {
        mark(m.end.row, m.start.col, m.end.col);
        if let Some(r) = repeats(m.start.row, m.end.row) {
            mark(r, m.start.col, m.end.col);
        }
    }
    let mut object = |a: &Anchor| {
        let x = sh.col_left(a.cell.col) + a.dx as f64;
        let y = sh.row_top(a.cell.row) + a.dy as f64;
        let (r1, c1) = (sh.row_at(y + a.height.max(0.0) as f64), sh.col_at(x + a.width.max(0.0) as f64));
        mark(r1.max(a.cell.row), a.cell.col, c1.max(a.cell.col));
    };
    for c in sh.charts.iter().filter(|o| !o.hidden && !o.no_print) {
        object(&c.anchor);
    }
    for i in sh.images.iter().filter(|o| !o.hidden && !o.no_print) {
        object(&i.anchor);
    }
    for s in sh.shapes.iter().filter(|o| !o.hidden && !o.no_print) {
        object(&s.anchor);
    }
    for c in sh.controls.iter().filter(|o| o.print) {
        object(&c.anchor);
    }
    for o in sh.embedded_objects.iter().filter(|o| o.print) {
        object(&o.anchor);
    }
    // SmartArt diagrams aren't drawn either, but they print and take room like any drawing.
    for o in sh.diagram_frames.iter().filter(|o| !o.hidden && !o.no_print) {
        object(&o.anchor);
    }
    // Sweep from the right: a band prints down to the lowest occupied band at or right of it.
    let mut reach = vec![0usize; last.len()];
    let mut below: Option<usize> = None;
    for (ci, l) in last.iter().enumerate().rev() {
        below = match (below, *l) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        };
        if let Some(slot) = reach.get_mut(ci) {
            *slot = below.map_or(0, |v| v + 1);
        }
    }
    // Print title rows (whatever they hold, even nothing) make Excel print every row band of the
    // printed range in every band of columns, as title columns that print something do. Every
    // band then reaches the lowest occupied row band of any band.
    if (titled || lay.title_rows.is_some())
        && let Some(&full) = reach.iter().max()
    {
        reach.iter_mut().for_each(|r| *r = full);
    }
    below.map(|_| reach)
}

/// How many continuation pages of a column cut to `cut` sheet pixels the text of `cell` runs
/// onto, counted as [`split_bands_pieces`] counts the column's continuation pages: the columns
/// printed after the cut one carry the text first.
fn cut_reach_pages(
    wb: &Workbook,
    sh: &Sheet,
    lay: &SheetLayout,
    cell: (CellRef, &gridcraft_model::Cell),
    cut: f32,
    fonts: &mut Option<(gridcraft_model::StyleId, super::Font)>,
) -> usize {
    let k = lay.k();
    let cut_pt = cut * k;
    if cut_pt.is_nan() || cut_pt <= 0.0 {
        return 0;
    }
    let Some(reach) = super::text::cut_text_reach(wb, sh, cell, &sh.merges, (k, lay.scale), cut_pt, fonts) else { return 0 };
    let rest: f32 = (cell.0.col.saturating_add(1)..=lay.area.end.col).map(|c| sh.col_width(c) * k).sum();
    // Saturating float-to-int conversion: a hostile reach only meets the page cap.
    ((reach - cut_pt - rest) / cut_pt).ceil().max(0.0) as usize
}

/// [`page_sequence`] cut after the last page that holds anything, as Excel prints a sheet:
/// blank pages before that page are kept. `reach[c]` is how many row bands column band `c` or
/// any band to its right reaches (non-increasing in `c`). Down-then-over prints every row band
/// of each column band before the last and `reach[last]` of the last; over-then-down prints every
/// column band of each row band before the last and, on the last, the bands that reach it. The
/// two orders can therefore print different sets of pages.
fn printed_page_sequence(reach: &[usize], order: PageOrder, cap: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let rows = reach.first().copied().unwrap_or(0);
    let bands = reach.len();
    match order {
        PageOrder::DownThenOver => {
            for (c, &n) in reach.iter().enumerate() {
                if out.len() >= cap {
                    break;
                }
                let n = if c + 1 < bands { rows } else { n };
                out.extend((0..n).map(|r| (r, c)).take(cap.saturating_sub(out.len())));
            }
        }
        PageOrder::OverThenDown => {
            for r in 0..rows {
                if out.len() >= cap {
                    break;
                }
                let cols = if r + 1 < rows { bands } else { reach.partition_point(|&n| n > r) };
                out.extend((0..cols).map(|c| (r, c)).take(cap.saturating_sub(out.len())));
            }
        }
    }
    out.truncate(cap);
    out
}

/// Inclusive-start/end index spans of the pages along one axis.
pub type Bands = Vec<(u32, u32)>;

/// Room a column band leaves free at its right edge, in the sheet pixels the column bands are
/// measured in: 1.5 sheet pixels x `col_scale` (about 1.1 pt at 100%). Excel starts a new band
/// with a column that would end closer than this to the right margin (the best fit over Excel's
/// PDFs of a corpus, not a documented rule).
/// None when the sheet is fitted to a page count wide (`manual_col_breaks` off): that scale is
/// picked so the columns fill the width exactly, and they print on the pages asked for.
/// Only which columns share a band changes: a column wider than the page is still cut to the
/// full printable width.
pub(super) fn col_band_reserve(lay: &SheetLayout) -> f32 {
    if lay.manual_col_breaks { 1.5 * lay.col_scale } else { 0.0 }
}

/// Splits a layout's area into row and column bands that fit its pages (at most `cap` of each),
/// honouring manual breaks (per axis, `lay.manual_row_breaks` / `lay.manual_col_breaks`), print headings and repeated titles. The
/// one pagination rule shared by printing, PDF export, Page Break Preview and Page Layout view.
/// Rows are cut on their printed height in printer dots ([`RowPitch`]), columns on their width
/// in sheet pixels.
pub(crate) fn split_bands(wb: &Workbook, sh: &Sheet, lay: &SheetLayout, cap: usize) -> (Bands, Bands) {
    let k = lay.k();
    let (aw, ah) = lay.avail();
    let aw = aw / k;
    let pitch = RowPitch::new(wb, sh, lay.scale);
    let page = page_dots(ah) as f32;
    let head = if lay.heading_h > 0.0 { pitch.dots_px(lay.heading_h) as f32 } else { 0.0 };
    let st = &lay.settings;
    let mut rb: Vec<u32> = if lay.manual_row_breaks { st.row_breaks.clone() } else { vec![] };
    let mut cb: Vec<u32> = if lay.manual_col_breaks { st.col_breaks.clone() } else { vec![] };
    rb.sort_unstable();
    cb.sort_unstable();
    let (title_rows, title_cols) = (lay.title_rows, lay.title_cols);
    let title_h = |start: u32| -> f32 {
        match title_rows {
            Some((a, b)) if a < start => (a..=b.min(start - 1)).map(|r| pitch.dots(r) as f32).sum(),
            _ => 0.0,
        }
    };
    let title_w = |start: u32| -> f32 {
        match title_cols {
            Some((a, b)) if a < start => (a..=b.min(start - 1)).map(|c| sh.col_width(c) * lay.col_scale).sum(),
            _ => 0.0,
        }
    };
    let area = lay.area;
    let rows = bands(area.start.row, area.end.row, |r| pitch.dots(r) as f32, |start| (page - head - title_h(start)).max(1.0), &rb, cap);
    let cols = bands(
        area.start.col,
        area.end.col,
        |c| sh.col_width(c) * lay.col_scale,
        |start| (aw - lay.heading_w - title_w(start) - col_band_reserve(lay)).max(1.0),
        &cb,
        cap,
    );
    (rows, cols)
}

/// Page bands for the grid's editing overlay, extending only the last printed bands to their
/// actual printable capacity. The original layout, print area, scale and page sequence stay intact.
pub fn page_break_bands(wb: &Workbook, sh: &Sheet, lay: &SheetLayout) -> (Bands, Bands) {
    let (Some(row), Some(col)) = (lay.row_bands.last(), lay.col_bands.last()) else { return (Vec::new(), Vec::new()) };
    let mut tail = lay.clone();
    tail.area = RangeRef::new(CellRef::new(row.0, col.0), CellRef::new(MAX_ROWS - 1, MAX_COLS - 1));
    let (rows, cols) = split_bands(wb, sh, &tail, 1);
    let mut out_rows = lay.row_bands.clone();
    let mut out_cols = lay.col_bands.clone();
    if let (Some(last), Some(extended)) = (out_rows.last_mut(), rows.first()) {
        *last = *extended;
    }
    if let (Some(last), Some(extended)) = (out_cols.last_mut(), cols.first()) {
        *last = *extended;
    }
    (out_rows, out_cols)
}


/// A tab printing covers.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Tab {
    /// A macro sheet (an index into [`Workbook::macro_sheets`]).
    Macro(usize),
    /// A dialog sheet (an index into `Workbook::dialog_sheets`).
    Dialog(usize),
    /// A chart sheet (an index into [`Workbook::chart_sheets`]).
    Chart(usize),
    /// A worksheet (an index into [`Workbook::sheets`]).
    Sheet(usize),
}

/// The visible chart, macro and dialog sheets in tab order, each with the number of worksheets before it
/// (at most `n`, the worksheet count: past the end means last).
fn other_tabs(wb: &Workbook, n: usize) -> Vec<(usize, Tab)> {
    // Dialogs sit before the next macro or chart counted when reading the file. Hidden tabs
    // still count in these ordinals, so filtering visibility cannot change the order.
    let charts = wb
        .chart_sheets
        .iter()
        .enumerate()
        .filter(|(_, c)| c.visibility == Visibility::Visible)
        .map(|(ci, c)| ((c.before.min(n), ci, usize::MAX, 2), Tab::Chart(ci)));
    let macros = wb
        .macro_sheets
        .iter()
        .enumerate()
        .filter(|(_, m)| m.visibility == Visibility::Visible)
        .map(|(mi, m)| ((m.before.min(n), m.charts_before, mi, 1), Tab::Macro(mi)));
    let dialogs = wb
        .dialog_sheets
        .iter()
        .enumerate()
        .filter(|(_, d)| d.visibility == Visibility::Visible)
        .map(|(di, d)| ((d.before.min(n), d.charts_before, d.macros_before, 0), Tab::Dialog(di)));
    let mut all: Vec<_> = charts.chain(macros).chain(dialogs).collect();
    all.sort();
    all.into_iter().map(|((before, ..), tab)| (before, tab)).collect()
}

/// Lays out every sheet a print command covers. Printing the whole workbook also prints each
/// visible chart sheet as one page and visible macro and dialog sheets in tab order.
pub fn layouts(wb: &Workbook, opts: &PrintOptions) -> Vec<SheetLayout> {
    let mut out = Vec::new();
    let mut pages = 0usize;
    let sheets: Vec<usize> = if opts.all_sheets {
        let visible: Vec<usize> = (0..wb.sheets.len()).filter(|i| wb.sheet(*i).is_some_and(|s| s.visibility == Visibility::Visible)).collect();
        // Sheets left out of workbook printing are skipped, unless that would leave none. A range
        // given for the active sheet is asked for explicitly, so that sheet prints regardless.
        if visible.iter().all(|i| wb.sheet(*i).is_some_and(|s| s.print.excluded)) {
            visible
        } else {
            let keep = |i: usize| (i == wb.active_sheet() && !opts.ranges.is_empty()) || wb.sheet(i).is_some_and(|s| !s.print.excluded);
            visible.into_iter().filter(|i| keep(*i)).collect()
        }
    } else {
        vec![wb.active_sheet()]
    };
    // When every sheet is empty, one blank page: the active sheet's if it would print, else the
    // first sheet that would (never one left out of workbook printing).
    let fallback = if sheets.contains(&wb.active_sheet()) { wb.active_sheet() } else { sheets.first().copied().unwrap_or(wb.active_sheet()) };
    let mut tabs: Vec<Tab> = Vec::new();
    if opts.all_sheets {
        let n = wb.sheets.len();
        let others = other_tabs(wb, n);
        for i in 0..=n {
            // A kept sheet sits before the worksheet `before` counts up to.
            tabs.extend(others.iter().filter(|(before, _)| *before == i).map(|(_, tab)| *tab));
            if sheets.contains(&i) {
                tabs.push(Tab::Sheet(i));
            }
        }
    } else {
        tabs.extend(sheets.into_iter().map(Tab::Sheet));
    }
    for tab in tabs {
        if pages >= MAX_PAGES {
            break;
        }
        let lay = match tab {
            Tab::Sheet(si) => {
                // Print Selection: each selected area of the active sheet prints in turn.
                if si == wb.active_sheet() && !opts.ranges.is_empty() {
                    opts.ranges.iter().filter_map(|r| layout_sheet(wb, si, opts, Some(*r))).collect()
                } else {
                    let ranges = wb.sheet(si).map(|sh| print_ranges(wb, sh)).unwrap_or_default();
                    if opts.all_sheets && ranges.is_empty() {
                        continue;
                    }
                    sheet_layouts(wb, si, opts, &ranges)
                }
            }
            Tab::Dialog(di) => {
                let Some(d) = wb.dialog_sheets.get(di) else { continue };
                if !d.sheet.controls.iter().any(|c| c.print) {
                    continue;
                }
                let si = d.before.min(wb.sheets.len().saturating_sub(1));
                layout_of(wb, &d.sheet, (si, None), opts, None)
                    .map(|mut l| {
                        l.dialog_sheet = Some(di);
                        l
                    })
                    .into_iter()
                    .collect()
            }
            Tab::Chart(ci) => layout_chart_sheet(wb, ci).into_iter().collect(),
            // A macro sheet without cells prints nothing, like an empty worksheet.
            Tab::Macro(mi) => match wb.macro_sheets.get(mi) {
                Some(m) if !print_ranges(wb, &m.sheet).is_empty() => layout_macro_sheet(wb, mi, opts).into_iter().collect(),
                _ => continue,
            },
        };
        for mut l in lay {
            if pages >= MAX_PAGES {
                break;
            }
            l.pages.truncate(MAX_PAGES - pages);
            pages += l.pages.len();
            out.push(l);
        }
    }
    if out.is_empty() && opts.all_sheets {
        out.extend(layout_sheet(wb, fallback, opts, None));
    }
    out
}

/// One layout per range of a sheet's print area, in order (a print area of several ranges
/// prints each range starting on a new page); the sheet's default layout when `ranges` is empty.
fn sheet_layouts(wb: &Workbook, si: usize, opts: &PrintOptions, ranges: &[RangeRef]) -> Vec<SheetLayout> {
    // Excel prints a Fit To print area with nothing on paper as one blank page (the area's first)
    // rather than the fitted page count. Without Fit To every page of every range still prints.
    if opts.all_sheets && wb.sheet(si).is_some_and(|sh| fitted_area_prints_nothing(sh, opts, ranges)) {
        let corner = ranges.first().map_or(CellRef::new(0, 0), |r| r.start);
        return layout_sheet(wb, si, opts, Some(RangeRef::cell(corner)))
            .map(|mut l| {
                l.pages.truncate(1);
                l
            })
            .into_iter()
            .collect();
    }
    match ranges {
        [] | [_] => layout_sheet(wb, si, opts, None).into_iter().collect(),
        _ => ranges.iter().filter_map(|r| layout_sheet(wb, si, opts, Some(*r))).collect(),
    }
}

/// Whether `sh` prints its print area `ranges` with Fit To and nothing in them reaches paper: no
/// stored cell (of any kind), merge, spill range or table in the area, no printing drawing object on
/// the sheet, and no gridlines or headings.
fn fitted_area_prints_nothing(sh: &Sheet, opts: &PrintOptions, ranges: &[RangeRef]) -> bool {
    let fitted = match opts.fit_to_page {
        Some(f) => f,
        None => sh.print.fit_to.is_some_and(|(w, h)| w > 0 || h > 0),
    };
    let touches = |r: &RangeRef| ranges.iter().any(|a| a.intersects(r));
    fitted
        && !ranges.is_empty()
        && !sh.print.gridlines
        && !sh.print.headings
        && ranges.iter().all(|r| sh.cells.iter_range(*r).next().is_none())
        && !sh.merges.iter().any(touches)
        && !sh.spill_ranges.values().any(touches)
        && !sh.tables.iter().any(|t| touches(&t.range))
        && !has_drawn_objects(sh)
}

/// Whether the sheet holds a drawing object that prints (a visible chart, picture, shape, form
/// control, embedded object or diagram frame not marked do-not-print).
fn has_drawn_objects(sh: &Sheet) -> bool {
    sh.charts.iter().any(|o| !o.hidden && !o.no_print)
        || sh.images.iter().any(|o| !o.hidden && !o.no_print)
        || sh.shapes.iter().any(|o| !o.hidden && !o.no_print)
        || sh.controls.iter().any(|o| o.print)
        || sh.embedded_objects.iter().any(|o| o.print)
        || sh.diagram_frames.iter().any(|o| !o.hidden && !o.no_print)
}

/// Segments of a page along one axis: repeated titles (before the band) then the band.
pub(super) fn segments(titles: Option<(u32, u32)>, band: (u32, u32)) -> Vec<(u32, u32)> {
    let mut v = Vec::new();
    if let Some((a, b)) = titles
        && a < band.0
    {
        v.push((a, b.min(band.0 - 1)));
    }
    v.push(band);
    v
}

pub(super) fn seg_size(sh: &Sheet, seg: (u32, u32), rows: bool) -> f32 {
    if rows { (seg.0..=seg.1).map(|r| sh.row_height(r)).sum() } else { (seg.0..=seg.1).map(|c| sh.col_width(c)).sum() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dialogs_keep_their_order_among_macro_chart_and_worksheet_tabs() {
        use gridcraft_model::{ChartSheetPrint, DialogSheetPrint, FormControl, MacroSheetPrint};
        use std::sync::Arc;
        let mut session = crate::Session::new();
        session.new_workbook();
        session.execute("cell.set", serde_json::json!({"cell":"A1", "input":"1"})).unwrap();
        session.execute("insert.chart", serde_json::json!({"range":"A1:A1", "type":"column"})).unwrap();
        let mut wb = (*session.doc().unwrap().wb).clone();
        let chart = wb.sheet(0).unwrap().charts[0].clone();
        wb.chart_sheets = Arc::new(vec![ChartSheetPrint {
            name: "Chart".into(),
            visibility: Visibility::Visible,
            before: 0,
            chart,
            print: PrintSettings::default(),
        }]);
        wb.macro_sheets = Arc::new(vec![
            MacroSheetPrint::new("Macro A".into(), Visibility::Visible, 0, 0, wb.sheet(0).unwrap().clone()),
            MacroSheetPrint::new("Macro B".into(), Visibility::Visible, 0, 1, wb.sheet(0).unwrap().clone()),
        ]);
        let dialog = |name: &str, before, charts_before, macros_before| {
            let mut sheet = Sheet::new(name);
            sheet.controls.push(FormControl { text: name.into(), ..Default::default() });
            DialogSheetPrint { name: name.into(), visibility: Visibility::Visible, before, charts_before, macros_before, sheet }
        };
        wb.dialog_sheets = Arc::new(vec![
            dialog("Form A", 0, 0, 0),
            dialog("Form B", 0, 0, 1),
            dialog("Form C", 0, 0, 1),
            dialog("Form D", 0, 1, 1),
            dialog("Form E", 0, 1, 2),
            dialog("Form F", 1, 1, 2),
        ]);
        let opts = PrintOptions { all_sheets: true, ..Default::default() };
        let names = |wb: &Workbook| {
            layouts(wb, &opts)
                .iter()
                .map(|l| l.chart_sheet.map(|ci| wb.chart_sheets[ci].name.clone()).unwrap_or_else(|| l.sheet_in(wb).unwrap().name.clone()))
                .collect::<Vec<_>>()
        };
        let worksheet = wb.sheet(0).unwrap().name.clone();
        assert_eq!(names(&wb), ["Form A", "Macro A", "Form B", "Form C", "Chart", "Form D", "Macro B", "Form E", &worksheet, "Form F"]);
        Arc::make_mut(&mut wb.chart_sheets)[0].visibility = Visibility::VeryHidden;
        Arc::make_mut(&mut wb.macro_sheets)[0].visibility = Visibility::Hidden;
        assert_eq!(names(&wb), ["Form A", "Form B", "Form C", "Form D", "Macro B", "Form E", &worksheet, "Form F"]);
        Arc::make_mut(&mut wb.dialog_sheets)[0].sheet.controls.clear();
        Arc::make_mut(&mut wb.dialog_sheets)[1].sheet.controls[0].print = false;
        assert_eq!(names(&wb), ["Form C", "Form D", "Macro B", "Form E", &worksheet, "Form F"]);
    }

    #[test]
    fn a_print_area_past_the_grid_is_held_to_the_grid() {
        let mut wb = Workbook::new();
        let sh = wb.sheet_mut(0).unwrap();
        sh.default_row_height = 0.0;
        sh.print.print_area = Some(RangeRef { start: CellRef::new(0, 0), end: CellRef::new(u32::MAX, u32::MAX) });
        let lay = layout_sheet(&wb, 0, &PrintOptions::default(), None).unwrap();
        assert_eq!((lay.area.end.row, lay.area.end.col), (MAX_ROWS - 1, MAX_COLS - 1));
        assert!(lay.pages.len() <= MAX_PAGES);
    }

    #[test]
    fn a_wide_line_is_cut_to_the_room_and_the_next_starts_a_new_band() {
        // Room 100: line 0 is 250 wide, cut to 100; its text needs two more pages. Line 1 (40)
        // starts a new band and line 2 (40) joins it.
        let w = [250.0f32, 40.0, 40.0];
        let size = |c: u32| w.get(c as usize).copied().unwrap_or(0.0);
        let cut = |offset: f32| ColCut { offset, width: 100.0 };
        let (b, o) = bands_cut_wide(0, 2, size, |_| 100.0, &[], 100, |_, _| 2, 0.0);
        assert_eq!(b, [(0, 0), (0, 0), (0, 0), (1, 2)]);
        assert_eq!(o, [cut(0.0), cut(100.0), cut(200.0), ColCut::default()]);
        // Without long text the cut line takes one band; a manual break still applies.
        let (b, o) = bands_cut_wide(0, 2, size, |_| 100.0, &[2], 100, |_, _| 0, 0.0);
        assert_eq!(b, [(0, 0), (1, 1), (2, 2)]);
        assert_eq!(o, [cut(0.0), ColCut::default(), ColCut::default()]);
        // A wide line after a narrow one moves to a band of its own.
        let (b, _) = bands_cut_wide(0, 2, |c| [40.0f32, 250.0, 40.0].get(c as usize).copied().unwrap_or(0.0), |_| 100.0, &[], 100, |_, _| 0, 0.0);
        assert_eq!(b, [(0, 0), (1, 1), (2, 2)]);
        // No room means no cut; the page cap holds for continuation pages too.
        let (b, o) = bands_cut_wide(0, 2, size, |_| 0.0, &[], 100, |_, _| 0, 0.0);
        assert_eq!(b, bands(0, 2, size, |_| 1.0, &[], 100));
        assert!(o.iter().all(|x| *x == ColCut::default()));
        let (b, _) = bands_cut_wide(0, 2, size, |_| 100.0, &[], 3, |_, _| usize::MAX, 0.0);
        assert_eq!(b.len(), 3);
    }
}
