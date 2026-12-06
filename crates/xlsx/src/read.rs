//! Reading the workbook part and everything hanging off it.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use gridcraft_core::{DateSystem, PictureSizing, RangeRef};
use gridcraft_model::{
    CalcMode, Chart, ChartSheetPrint, DefinedName, DialogSheetPrint, MacroSheetPrint, PhoneticString, PrintSettings, Sheet, ShowObjects, Style,
    StyleId, StyleTable, UpdateLinks, Visibility, WindowRect, Workbook, WorkbookOptions, WorkbookView,
};
use gridcraft_model::{MAX_SHEET_NAME_UNITS, sheet_name_from, sheet_name_prefix, sheet_name_with_suffix};

use crate::package::{Package, Rel};
use crate::styles::{StylesIn, read_styles};
use crate::xml::{self, El};
use crate::{IoError, ReadReport};

/// State shared while reading one package.
pub struct Ctx<'a> {
    pub pkg: Package<'a>,
    pub report: ReadReport,
    /// The shared strings by index, `None` for a string that lost all its text at the element cap:
    /// a cell using it reads as one naming a string the table doesn't hold.
    pub sst: Vec<Option<Arc<str>>>,
    /// The shared strings longer than Excel allows in a cell, by index: a sheet counts each cell
    /// it reads that uses one, without scanning the text again.
    pub long_strings: std::collections::HashSet<usize>,
    /// Indexes into `sst` of the strings with a superscript or subscript run.
    pub sst_script_runs: std::collections::BTreeSet<usize>,
    /// The script-run fonts of the strings in `sst_script_runs` ([`xml::script_run_fonts`]).
    pub sst_script_run_fonts: std::collections::BTreeMap<usize, Vec<gridcraft_model::ScriptRunFont>>,
    /// Rich text runs of the shared strings that have them, by index into `sst`.
    pub sst_runs: HashMap<usize, Vec<gridcraft_model::Run>>,
    /// Rich text runs the workbook may still attach to cells
    /// ([`gridcraft_model::MAX_RUNS_PER_WORKBOOK`]); past it, cells are flat text.
    pub run_budget: usize,
    /// Phonetic (furigana) data of the shared strings, one entry per base text.
    pub phonetics: Vec<PhoneticString>,
    /// Cell format index → model style.
    pub xf_map: Vec<StyleId>,
    pub dxfs: Vec<Style>,
    pub palette: Vec<u32>,
    pub date_system: DateSystem,
    pub styles: StyleTable,
    /// Threaded-comment person id → display name.
    pub persons: std::collections::HashMap<String, String>,
    pub next_id: u32,
    /// Custom number formats from the styles part, by id.
    pub num_fmts: std::collections::HashMap<u32, String>,
    /// Value metadata blocks, indexed by the worksheet's one-based `vm` attribute.
    pub cell_pictures: Vec<Option<crate::richdata::RichCell>>,
    /// Cube-formula (MDX) value metadata, and the record each value-metadata block names.
    pub mdx: crate::mdx_metadata::MdxIn,
    /// Copies of the pictures in `cell_pictures` with another sizing (IMAGE formulas), one per
    /// picture and sizing, so cells that share a picture share its bytes. Keyed by the original's
    /// address, which `cell_pictures` keeps alive for the whole read.
    pub sized_pictures: HashMap<(usize, PictureSizing), Arc<gridcraft_model::CellPicture>>,
    /// Picture bytes held: the distinct `cell_pictures` plus `sized_pictures`, against one budget.
    pub sized_bytes: usize,
    /// x14 conditional-format ids of the current sheet's data bars, with the index of the rule in `cond_formats`.
    pub cf_ext_ids: Vec<(String, usize)>,
    /// PivotCharts (by chart id) and their series' cached points, checked against the cells once
    /// every sheet is read.
    pub pivot_charts: Vec<(u32, Vec<crate::chart::PivotSeriesCache>)>,
    /// Shared point-expansion budget across all charts in the workbook.
    pub chart_budget: crate::chart::ChartReadBudget,
    /// Kept extensions of the current sheet's `<extLst>` (URI, rebuilt XML), until attached.
    pub sheet_exts: Vec<(String, String)>,
    /// URIs of the current sheet's extensions that were dropped.
    pub sheet_exts_dropped: Vec<String>,
    /// Cells of the worksheet being read whose formulas lack dynamic-array metadata (legacy
    /// formulas, evaluated with implicit intersection), collected per sheet.
    pub legacy_formulas: Vec<gridcraft_core::CellRef>,
    /// Bytes charged so far for shared formulas expanded into dependent cells (see
    /// [`crate::sheet_read::MAX_SHARED_FORMULA_BYTES`]).
    pub shared_formula_bytes: u64,
    /// Whether GridCraft calculates a function, when the caller says: cell formulas wrapped by
    /// Google Sheets' export are then read as the formula inside (see [`crate::read_xlsx_with`]).
    pub known_function: Option<&'a dyn Fn(&str) -> bool>,
    /// The code of the workbook's Python cells, from its Python part.
    pub python: crate::python_part::ScriptsIn,
    /// The workbook theme's colours (lt1, dk1, lt2, dk2, accent1..6, hlink, folHlink), for
    /// drawing colours whose transforms resolve them to RGB.
    pub theme_colors: [u32; 12],
    /// The workbook theme's format scheme, for shapes styled by reference to it.
    pub format_scheme: crate::drawing::shape_style::FormatScheme,
    /// The current sheet's charts read from chart parts: (model chart id, chart part name). Their
    /// original XML is kept for saving (see `passthrough`).
    pub chart_parts: Vec<(u32, String)>,
    /// Cell elements read so far, across every sheet (capped by `sheet_read::MAX_CELLS`).
    pub cells: u64,
    /// Warnings raised so far, repeats included: a reader compares it before and after a part to
    /// tell whether anything in that part was left out.
    pub warned: usize,
}

impl<'a> Ctx<'a> {
    /// A fresh reading state for `pkg`: nothing read yet, the default palette and date system.
    pub fn new(pkg: Package<'a>) -> Self {
        Ctx {
            pkg,
            report: ReadReport::default(),
            sst: vec![],
            long_strings: Default::default(),
            sst_script_runs: Default::default(),
            sst_script_run_fonts: Default::default(),
            sst_runs: HashMap::new(),
            run_budget: gridcraft_model::MAX_RUNS_PER_WORKBOOK,
            phonetics: vec![],
            xf_map: vec![],
            dxfs: vec![],
            palette: crate::tables::INDEXED.to_vec(),
            date_system: DateSystem::D1900,
            styles: StyleTable::default(),
            persons: Default::default(),
            next_id: 1,
            num_fmts: Default::default(),
            cell_pictures: vec![],
            sized_pictures: HashMap::new(),
            sized_bytes: 0,
            mdx: Default::default(),
            cf_ext_ids: vec![],
            pivot_charts: vec![],
            chart_budget: crate::chart::ChartReadBudget::new(),
            sheet_exts: vec![],
            sheet_exts_dropped: vec![],
            legacy_formulas: vec![],
            shared_formula_bytes: 0,
            known_function: None,
            python: Default::default(),
            theme_colors: gridcraft_model::Theme::default().colors,
            format_scheme: Default::default(),
            chart_parts: vec![],
            cells: 0,
            warned: 0,
        }
    }
}

/// The most worksheets read from one workbook (as the XLS reader allows).
const MAX_SHEETS: usize = 4096;
/// The most shared strings read from one workbook (as the XLS reader allows): each is an
/// `Arc<str>` of its own, so a hundred million tiny `<si/>` would ask for gigabytes.
const MAX_STRINGS: usize = 4_000_000;

/// Sheet names taken while reading, compared as `Workbook::sheet_index` compares them (ASCII case
/// folded), with the next `(n)` suffix to try for each stem (the base cut to 25 UTF-16 units and
/// trimmed), so renaming duplicates stays linear.
#[derive(Default)]
pub(crate) struct SheetNames {
    taken: HashSet<String>,
    next_suffix: HashMap<String, usize>,
}

impl SheetNames {
    /// The names `wb`'s sheets already have, all taken.
    pub(crate) fn of(wb: &Workbook) -> Self {
        SheetNames { taken: wb.sheets.iter().map(|s| s.name.to_ascii_lowercase()).collect(), next_suffix: HashMap::new() }
    }

    /// Records `name` as taken; false when it already was.
    pub(crate) fn insert(&mut self, name: &str) -> bool {
        self.taken.insert(name.to_ascii_lowercase())
    }

    /// A valid name for the `i`-th sheet based on `name`, not yet taken; it is recorded as taken.
    /// Lengths are UTF-16 units, as Excel counts them (#4454).
    pub(crate) fn unique(&mut self, name: &str, i: usize) -> String {
        let mut base = sheet_name_from(name);
        if base.trim().is_empty() {
            base = format!("Sheet{}", i + 1);
        }
        if self.taken.insert(base.to_ascii_lowercase()) {
            return base;
        }
        // 25 units of the base, fewer once the suffix grows past ` (999)`, so the name stays
        // within 31 units however many duplicates there are.
        let stem = sheet_name_prefix(&base, MAX_SHEET_NAME_UNITS - 6).trim_end().to_string();
        let key = stem.to_ascii_lowercase();
        let mut n = self.next_suffix.get(&key).copied().unwrap_or(2);
        loop {
            let candidate = sheet_name_with_suffix(&stem, &format!(" ({n})"));
            n = n.saturating_add(1);
            if self.taken.insert(candidate.to_ascii_lowercase()) {
                self.next_suffix.insert(key, n);
                return candidate;
            }
            if n == usize::MAX {
                return base;
            }
        }
    }

    /// The `i`-th sheet's name: `name` itself when `owners` (from [`Self::reserve_valid`]) gives
    /// it to this sheet, otherwise a repaired [`Self::unique`] one.
    pub(crate) fn keep_or_repair(&mut self, owners: &HashMap<String, usize>, name: &str, i: usize) -> String {
        if owners.get(&name.to_ascii_lowercase()) == Some(&i) { name.to_string() } else { self.unique(name, i) }
    }

    /// Takes every name in `names` that is already valid, each held by the first sheet with it,
    /// and returns those owners by name (ASCII-lowercased). `None` is a sheet that gets no name
    /// here. Such a sheet keeps its name: a name another sheet is repaired to can't take it, so a
    /// valid name stays with its sheet (and with the formulas that name it, #4454). Both readers
    /// call it before naming any sheet.
    pub(crate) fn reserve_valid<'a>(&mut self, names: impl IntoIterator<Item = Option<&'a str>>) -> HashMap<String, usize> {
        let mut owners = HashMap::new();
        for (i, name) in names.into_iter().enumerate() {
            let Some(name) = name else { continue };
            let key = name.to_ascii_lowercase();
            if !name.trim().is_empty() && sheet_name_from(name) == name && !owners.contains_key(&key) {
                owners.insert(key, i);
                self.insert(name);
            }
        }
        owners
    }
}

/// [`SheetNames::reserve_valid`] for the worksheets of `sheet_els`; other sheets get no name.
fn valid_name_owners(sheet_els: &[&El], rel_by_id: &HashMap<&str, &Rel>, names: &mut SheetNames) -> HashMap<String, usize> {
    names.reserve_valid(sheet_els.iter().map(|se| {
        let worksheet = se.attr("id").and_then(|id| rel_by_id.get(id)).is_some_and(|r| r.kind == "worksheet");
        worksheet.then(|| se.attr("name").unwrap_or(""))
    }))
}

impl Ctx<'_> {
    pub fn warn(&mut self, m: impl Into<String>) {
        self.warned = self.warned.saturating_add(1);
        self.report.warn(m);
    }
    /// Stores the phonetic data read from `xl/sharedStrings.xml`.
    ///
    /// One entry per base text: the writer rebuilds the shared string table from the values the
    /// sheets use and holds each text once (the format's `uniqueCount`), so only one reading can be
    /// written per text. A later `<si>` with a text that is already there is dropped — with a
    /// warning when its data differs, so nothing is lost silently.
    pub fn keep_phonetics(&mut self, list: Vec<PhoneticString>) {
        let mut kept: Vec<PhoneticString> = Vec::new();
        let mut index: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        let mut conflicts = 0usize;
        for p in list {
            match index.get(p.text.as_str()) {
                Some(&i) => {
                    if kept.get(i).is_some_and(|k| *k != p) {
                        conflicts += 1;
                    }
                }
                None => {
                    index.insert(p.text.clone(), kept.len());
                    kept.push(p);
                }
            }
        }
        if conflicts > 0 {
            self.warn(format!("shared strings: {conflicts} phonetic readings were dropped because another <si> with the same text already had one"));
        }
        self.phonetics = kept;
    }
    /// A fresh id for a chart, picture, shape or table.
    pub fn next_object_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        id
    }
    pub fn style(&self, xf: Option<u32>) -> StyleId {
        xf.and_then(|i| self.xf_map.get(i as usize).copied()).unwrap_or_default()
    }
    /// Reads and parses an optional part: problems other than size limits become warnings.
    pub fn optional_xml(&mut self, part: &str) -> Result<Option<El>, IoError> {
        match self.pkg.read_xml(part) {
            Ok(Some(e)) => Ok(Some(e)),
            Ok(None) => {
                self.warn(format!("missing part {part}"));
                Ok(None)
            }
            Err(IoError::TooLarge(m)) => Err(IoError::TooLarge(m)),
            Err(e) => {
                self.warn(format!("skipped {part}: {e}"));
                Ok(None)
            }
        }
    }
}

pub fn find_rel<'r>(rels: &'r [Rel], kind: &str) -> Option<&'r Rel> {
    rels.iter().find(|r| r.kind == kind)
}

/// What one shared string (`si`) may hold: one `phoneticPr`, and its text without a count, as plain
/// text `t`, rich-text runs `r` and phonetic runs `rPh`. The schema allows one `t`, but a second one
/// is text the reader has always kept (joined to the first, as in an inline string), and dropping
/// text would lose the user's data at the next save, so a string past Excel's length is kept whole
/// and warned about instead (its size stays bounded by the part's size limit,
/// [`MAX_PART`](crate::package::MAX_PART) bytes). Of other names, the parser hands over up to
/// [`MAX_UNLISTED_CHILD_NAMES`](xml::MAX_UNLISTED_CHILD_NAMES) once each, which the reader leaves
/// out and counts in a warning, and drops the rest.
const STRING_CHILDREN: &[(&str, usize)] = &[("t", usize::MAX), ("phoneticPr", 1), ("r", usize::MAX), ("rPh", usize::MAX)];

fn read_shared_strings(cx: &mut Ctx<'_>, wb_rels: &[Rel]) -> Result<(), IoError> {
    // Shared strings, streamed item by item. Phonetic (furigana) runs are kept next to the text
    // they annotate, so an open + save does not delete them.
    if let Some(r) = find_rel(wb_rels, "sharedStrings").cloned() {
        match cx.pkg.read(&r.target)? {
            Some(b) => {
                let mut sst = Vec::new();
                let mut script_runs = std::collections::BTreeSet::new();
                let mut script_run_fonts = std::collections::BTreeMap::new();
                let mut phonetics = Vec::new();
                let mut dropped = 0usize;
                let mut sst_runs = HashMap::new();
                // Runs the table itself may hold, as many as the workbook may attach.
                let mut parse_budget = gridcraft_model::MAX_RUNS_PER_WORKBOOK;
                let mut long_strings = std::collections::HashSet::new();
                let mut cut = 0usize;
                let mut lost = 0usize;
                let mut unplaced = 0usize;
                let mut props_lost = 0usize;
                let res = xml::parse_streaming(&b, xml::Streaming { split: &["si"], children: STRING_CHILDREN }, &mut |si| {
                    if sst.len() >= MAX_STRINGS {
                        return Err(IoError::TooLarge(format!("the workbook has more than {MAX_STRINGS} shared strings")));
                    }
                    let text = xml::shared_string_text(&si);
                    // A string that lost a `t` or a run at the element cap lost text.
                    let text_lost = si.cut != 0 && (si.lost(STRING_CHILDREN, "t") || si.lost(STRING_CHILDREN, "r"));
                    let raw = si.kids("rPh").count();
                    if text_lost {
                        // Phonetic runs point into the text as the file held it; a part lost at the
                        // cap moves what came after it, so a run could land on other characters.
                        // All of them, damaged or not, are dropped and counted with the cut, and the
                        // string's phonetic properties go with them, so nothing is filed under the
                        // shortened text, where it would stand in for an intact string's reading.
                        unplaced += raw;
                        props_lost += usize::from(si.child("phoneticPr").is_some());
                    }
                    if si.cut != 0 {
                        cut += 1;
                        // One that lost text and kept none (an empty run kept before it holds
                        // none) counts as missing, as in a table cut short before it, and keeps
                        // its place so the strings after it keep their indexes. One that lost
                        // only phonetic parts keeps its text, empty or not.
                        if text_lost && text.is_empty() {
                            lost += 1;
                            sst.push(None);
                            return Ok(());
                        }
                    }
                    // Cut or not, text longer than Excel allows is counted by each sheet for the
                    // cells that use it.
                    if xml::exceeds_cell_text(&text) {
                        long_strings.insert(sst.len());
                    }
                    if !text_lost {
                        let (runs, props) = xml::phonetic_data(&si, &text);
                        dropped += raw.saturating_sub(runs.len());
                        if !runs.is_empty() || props.is_some() {
                            phonetics.push(PhoneticString { text: text.clone(), runs, props });
                        }
                    }
                    if xml::has_script_run(&si) {
                        script_runs.insert(sst.len());
                        script_run_fonts.insert(sst.len(), xml::script_run_fonts(&si));
                    }
                    if let Some(runs) = crate::runs::read_shared_runs(&si, &text).filter(|r| r.len() <= parse_budget) {
                        parse_budget -= runs.len();
                        sst_runs.insert(sst.len(), runs);
                    }
                    sst.push(Some(Arc::from(text)));
                    Ok(())
                });
                let (dropped_elements, ignored) = match res {
                    Ok(s) => (s.dropped, s.unlisted),
                    Err(xml::StreamFailure { error: IoError::TooLarge(m), .. }) => return Err(IoError::TooLarge(m)),
                    Err(f) => {
                        cx.warn(format!("shared strings are damaged ({}); kept {} strings", f.error, sst.len()));
                        (f.dropped, f.unlisted)
                    }
                };
                if dropped_elements > 0 {
                    cx.warn(format!(
                        "shared strings: dropped {dropped_elements} element(s), counting what they held, that a string may not hold (a second phoneticPr, unknown elements, or more elements than a part may hold)"
                    ));
                }
                if dropped > 0 {
                    cx.warn(format!("shared strings: {dropped} phonetic runs were dropped (bad sb/eb or no reading)"));
                }
                if ignored > 0 {
                    cx.warn(format!(
                        "shared strings: {ignored} element(s) GridCraft does not read (unknown elements) were left out and will not be saved"
                    ));
                }
                if cut > 0 {
                    // A string that kept nothing of its text is said to be missing, so its cells are
                    // not taken for cells that kept part of a string.
                    let missing = if lost > 0 { format!("; {lost} of them kept no text and count as missing strings") } else { String::new() };
                    let phonetic = if unplaced > 0 {
                        format!(
                            "; {unplaced} phonetic run(s) in strings that lost text were dropped, since their offsets point into the text as it was"
                        )
                    } else {
                        String::new()
                    };
                    let props = if props_lost > 0 {
                        format!("; {props_lost} of them dropped their phonetic properties with the text they lost")
                    } else {
                        String::new()
                    };
                    cx.warn(format!(
                        "shared strings: {cut} string(s) were being read when the part reached its element limit; each lost, whole, the parts that did not fit within that limit{missing}{phonetic}{props}"
                    ));
                }
                cx.sst = sst;
                cx.long_strings = long_strings;
                cx.sst_script_runs = script_runs;
                cx.sst_script_run_fonts = script_run_fonts;
                cx.sst_runs = sst_runs;
                cx.keep_phonetics(phonetics);
            }
            None => cx.warn(format!("missing part {}", r.target)),
        }
    }

    Ok(())
}

/// Excel's built-in default theme body (minor) face: what a scheme-linked font shows when the
/// package has no theme part (ECMA-376 §18.8.35 `scheme`).
const NO_THEME_MINOR_FONT: &str = "Aptos Narrow";
/// Excel's built-in default theme heading (major) face, used when the package has no theme part.
const NO_THEME_MAJOR_FONT: &str = "Aptos Display";

fn read_workbook_styles(cx: &mut Ctx<'_>, wb: &mut Workbook, wb_rels: &[Rel], kept: &mut crate::passthrough::KeptReader) -> Result<(), IoError> {
    // Theme, then styles: a font's link to the theme's heading or body font is read against it.
    let mut has_theme = false;
    if let Some(r) = find_rel(wb_rels, "theme").cloned()
        && let Some(x) = cx.optional_xml(&r.target)?
    {
        wb.theme = crate::theme::read_theme(&x);
        if let Some(bytes) = cx.pkg.read(&r.target)?
            && let Err(e) = crate::theme::keep_source_xml(&mut wb.theme, &bytes)
        {
            cx.warn(format!("theme source XML could not be kept: {e}"));
        }
        wb.theme.preserved = kept.theme(cx, &r.target);
        cx.theme_colors = wb.theme.colors;
        if let Some(fs) = x.path(&["themeElements", "fmtScheme"]) {
            cx.format_scheme = crate::drawing::shape_style::FormatScheme::read(fs, &cx.theme_colors);
        }
        has_theme = true;
    }
    if !has_theme {
        // No theme part: Excel links scheme fonts to its own built-in default theme's faces.
        wb.theme.minor_font = NO_THEME_MINOR_FONT.to_string();
        wb.theme.major_font = NO_THEME_MAJOR_FONT.to_string();
    }
    // Cell checkboxes live in the feature property bags, which styles refer to.
    let mut checkboxes = Vec::new();
    if let Some(r) = find_rel(wb_rels, "FeaturePropertyBag").cloned()
        && let Some(x) = cx.optional_xml(&r.target)?
    {
        checkboxes = crate::feature_bags::checkbox_complements(&x);
    }
    if let Some(r) = find_rel(wb_rels, "styles").cloned() {
        if let Some(x) = cx.optional_xml(&r.target)? {
            let StylesIn { xfs, dxfs, palette, named, named_ids, num_fmts, indexed_colors, mru_colors, table_styles } =
                read_styles(&x, &checkboxes, &wb.theme.minor_font, Some((&wb.theme.major_font, &wb.theme.minor_font)));
            cx.num_fmts = num_fmts;
            // Cell format 0 is the Normal cell format: everything on it (font, number format,
            // fill, borders, alignment, protection) is what a cell without its own format shows
            // (#1013).
            if let Some(normal) = xfs.first() {
                cx.styles = StyleTable::with_default(normal.clone());
            }
            cx.xf_map = xfs.into_iter().enumerate().map(|(i, s)| if i == 0 { StyleId::DEFAULT } else { cx.styles.intern(s) }).collect();
            cx.dxfs = dxfs;
            cx.palette = palette;
            wb.cell_styles = named;
            wb.cell_style_ids = named_ids;
            wb.indexed_colors = indexed_colors;
            wb.mru_colors = mru_colors;
            wb.table_styles = table_styles;
        }
    } else {
        cx.warn("no styles part");
    }
    Ok(())
}

/// Read the workbook XML selected by the package's root relationships.
fn workbook_xml(pkg: &mut Package<'_>, part: &str) -> Result<El, IoError> {
    let xml = match pkg.read_xml(part)? {
        Some(xml) => xml,
        None => {
            if pkg.has("xl/workbook.xml") && part != "xl/workbook.xml" {
                pkg.read_xml("xl/workbook.xml")?.ok_or_else(|| IoError::Format("no workbook part".into()))?
            } else if pkg.has("content.xml") {
                return Err(IoError::Format("this is an OpenDocument file, not XLSX".into()));
            } else {
                return Err(IoError::Format("no workbook part".into()));
            }
        }
    };
    if xml.name != "workbook" {
        return Err(IoError::Format(format!("unexpected root element <{}> in workbook part", xml.name)));
    }
    Ok(xml)
}

/// Only recognized, typed values enter the model; malformed values use schema defaults.
fn read_workbook_options(p: &El) -> WorkbookOptions {
    WorkbookOptions {
        auto_compress_pictures: p.attr_bool("autoCompressPictures"),
        discard_image_edit_data: p.attr_bool("discardImageEditData"),
        default_image_dpi: p.attr_u32("defaultImageDpi"),
        update_links: match p.attr("updateLinks") {
            Some("userSet") => Some(UpdateLinks::UserSet),
            Some("never") => Some(UpdateLinks::Never),
            Some("always") => Some(UpdateLinks::Always),
            _ => None,
        },
        show_ink_annotation: p.attr_bool("showInkAnnotation"),
        hide_pivot_field_list: p.attr_bool("hidePivotFieldList"),
        show_pivot_chart_filter: p.attr_bool("showPivotChartFilter"),
        show_border_unselected_tables: p.attr_bool("showBorderUnselectedTables"),
        check_compatibility: p.attr_bool("checkCompatibility"),
        date_compatibility: p.attr_bool("dateCompatibility"),
        default_theme_version: p.attr_u32("defaultThemeVersion"),
    }
}

/// Read workbook-level settings before processing the individual sheets.
fn read_workbook_properties(cx: &mut Ctx<'_>, wb: &mut Workbook, xml: &El) {
    if let Some(p) = xml.child("workbookPr") {
        if p.flag("date1904", false) {
            cx.date_system = DateSystem::D1904;
        }
        wb.remove_personal_info = p.flag("filterPrivacy", false);
        wb.show_objects = match p.attr("showObjects") {
            Some("none") => ShowObjects::None,
            Some("placeholders") => ShowObjects::Placeholders,
            _ => ShowObjects::All,
        };
        wb.code_name = p.attr("codeName").filter(|n| !n.is_empty()).map(str::to_string);
        wb.options = read_workbook_options(p);
    }
    wb.date_system = cx.date_system;
    if let Some(c) = xml.child("calcPr") {
        wb.calc.mode = match c.attr("calcMode") {
            Some("manual") => CalcMode::Manual,
            Some("autoNoTable") => CalcMode::AutomaticExceptTables,
            _ => CalcMode::Automatic,
        };
        wb.calc.iterative = c.flag("iterate", false);
        if let Some(n) = c.attr_u32("iterateCount") {
            wb.calc.set_max_iterations(n);
        }
        if let Some(d) = c.attr_f64("iterateDelta") {
            wb.calc.set_max_change(d);
        }
        wb.calc.precision_as_displayed = !c.flag("fullPrecision", true);
        wb.calc.r1c1 = c.attr("refMode") == Some("R1C1");
        wb.calc.recalculate_before_save = c.flag("calcOnSave", true);
    }
    if let Some(p) = xml.child("workbookProtection") {
        wb.protected_structure = p.flag("lockStructure", false);
        let workbook_password = crate::sheet_read::read_password(p, "workbook");
        wb.locks = gridcraft_model::WorkbookLocks {
            lock_structure: p.attr_bool("lockStructure").filter(|on| !on),
            lock_windows: p.attr_bool("lockWindows"),
            lock_revision: p.attr_bool("lockRevision"),
            workbook_password: if wb.protected_structure { None } else { workbook_password.clone() },
            revisions_password: crate::sheet_read::read_password(p, "revisions"),
        };
        wb.structure_password = if wb.protected_structure { workbook_password } else { None };
    }
    if let Some(f) = xml.child("fileSharing") {
        // The iterated hash has bare attribute names; the legacy one is `reservationPassword`.
        wb.write_reservation = Some(gridcraft_model::WriteReservation {
            user_name: f.attr("userName").unwrap_or("").to_string(),
            read_only_recommended: f.flag("readOnlyRecommended", false),
            password: crate::sheet_read::read_password(f, "").or_else(|| crate::sheet_read::read_password(f, "reservation")),
        });
    }
}

/// The window position and size a `<workbookView>` stores (`xWindow`, `yWindow`, `windowWidth`,
/// `windowHeight`, twips; ECMA-376 Part 1 §18.2.30). `None` unless all four are present and valid.
fn workbook_window_rect(v: &El) -> Option<WindowRect> {
    Some(WindowRect {
        x: v.attr("xWindow")?.trim().parse().ok()?,
        y: v.attr("yWindow")?.trim().parse().ok()?,
        width: v.attr("windowWidth")?.trim().parse().ok()?,
        height: v.attr("windowHeight")?.trim().parse().ok()?,
    })
}

/// The single window modelled by GridCraft: prefer the first visible window,
/// including the format's default visibility, and otherwise retain the first one.
fn selected_workbook_view(workbook: &El) -> Option<&El> {
    let views = workbook.child("bookViews")?;
    views.kids("workbookView").find(|view| view.attr("visibility").unwrap_or("visible") == "visible").or_else(|| views.child("workbookView"))
}

/// The window's display settings (Excel's "Display options for this workbook") of `<workbookView>`
/// `v`. Absent attributes take the format's defaults, which is also what a workbook without a
/// `<workbookView>` gets.
fn workbook_view(v: &El) -> WorkbookView {
    WorkbookView {
        show_sheet_tabs: v.flag("showSheetTabs", true),
        show_horizontal_scroll: v.flag("showHorizontalScroll", true),
        show_vertical_scroll: v.flag("showVerticalScroll", true),
        tab_ratio: v.attr_u32("tabRatio").unwrap_or(600).min(WorkbookView::MAX_TAB_RATIO),
        window: workbook_window_rect(v),
    }
}

#[allow(clippy::cognitive_complexity)] // One pass over the package: parts are read in dependency order.
pub fn read_xlsx<'a>(bytes: &'a [u8], opts: crate::ReadOptions<'a>) -> Result<(Workbook, ReadReport), IoError> {
    let functions = opts.functions;
    let known_function = opts.known_function;
    let pkg = Package::open_repairing(bytes)?;
    let recovered = pkg.recovered_parts();
    let mut cx = Ctx { known_function, ..Ctx::new(pkg) };
    if let Some(n) = recovered {
        cx.warn(crate::package::damaged_warning(n));
    }
    let root_rels = cx.pkg.rels("")?;
    let wb_part = find_rel(&root_rels, "officeDocument").map(|r| r.target.clone()).unwrap_or_else(|| "xl/workbook.xml".into());
    let wb_xml = workbook_xml(&mut cx.pkg, &wb_part)?;
    let wb_rels = cx.pkg.rels(&wb_part)?;
    let mut kept = crate::passthrough::KeptReader::new(&mut cx);
    kept.note_custom_views(&wb_xml);
    cx.cell_pictures = match crate::richdata::read(&mut cx, &wb_rels) {
        Ok(pictures) => pictures,
        Err(error) => {
            cx.warn(format!("cell-picture data could not be read ({error}); scalar fallbacks were retained"));
            vec![]
        }
    };
    cx.mdx = crate::mdx_metadata::read(&mut cx, &wb_rels);
    let mut seen = HashSet::new();
    cx.sized_bytes = cx
        .cell_pictures
        .iter()
        .flatten()
        .filter_map(|r| match r {
            crate::richdata::RichCell::Picture(p) => Some(p),
            _ => None,
        })
        .filter(|p| seen.insert(Arc::as_ptr(p)))
        .fold(0usize, |n, p| n.saturating_add(p.data.len()));
    // The code of Python cells, which their formulas name by index.
    cx.python = crate::python_part::read(&mut cx, &wb_rels)?;
    let mut wb = Workbook::new();
    wb.sheets.clear();
    wb.mdx_metadata = cx.mdx.metadata.clone();

    read_workbook_styles(&mut cx, &mut wb, &wb_rels, &mut kept)?;
    read_shared_strings(&mut cx, &wb_rels)?;

    if let Some(r) = find_rel(&wb_rels, "person").cloned()
        && let Ok(Some(x)) = cx.pkg.read_xml(&r.target)
    {
        for p in x.kids("person") {
            if let (Some(id), Some(n)) = (p.attr("id"), p.attr("displayName")) {
                cx.persons.insert(id.to_string(), n.to_string());
            }
        }
    }

    read_workbook_properties(&mut cx, &mut wb, &wb_xml);
    let view_el = selected_workbook_view(&wb_xml);
    let active_tab = view_el.and_then(|v| v.attr_u32("activeTab")).unwrap_or(0) as usize;
    if let Some(v) = view_el {
        wb.view = workbook_view(v);
    }

    // Sheets. `file_to_model[i]` maps the i-th <sheet> to a model sheet index.
    let mut file_to_model: Vec<Option<usize>> = vec![];
    let mut chart_sheets: Vec<ChartSheetPrint> = vec![];
    let mut macro_sheets: Vec<MacroSheetPrint> = vec![];
    let mut dialog_sheets = vec![];
    // Legacy formula cells per model sheet, rewritten once names and tables are known.
    let mut legacy_formulas: Vec<(usize, Vec<gridcraft_core::CellRef>)> = vec![];
    let mut pivot_caches = crate::pivot::CachesIn::new(&wb_xml, &wb_rels);
    pivot_caches.read_connections(&mut cx, &wb_rels);
    let sheet_els: Vec<&El> = wb_xml.child("sheets").map(|s| s.kids("sheet").collect()).unwrap_or_default();
    if sheet_els.len() > MAX_SHEETS {
        return Err(IoError::TooLarge(format!("the workbook has more than {MAX_SHEETS} sheets")));
    }
    let mut rel_by_id: HashMap<&str, &Rel> = HashMap::with_capacity(wb_rels.len());
    for r in &wb_rels {
        // The first of duplicate ids wins, as a linear search would find it.
        rel_by_id.entry(r.id.as_str()).or_insert(r);
    }
    let mut names = SheetNames::default();
    let owners = valid_name_owners(&sheet_els, &rel_by_id, &mut names);
    for (i, se) in sheet_els.iter().enumerate() {
        let name = se.attr("name").unwrap_or("").to_string();
        let rel = se.attr("id").and_then(|id| rel_by_id.get(id).copied()).cloned();
        let Some(rel) = rel else {
            cx.warn(format!("sheet \"{name}\" has no part; skipped"));
            file_to_model.push(None);
            continue;
        };
        if crate::passthrough::KEPT_SHEET_KINDS.iter().any(|k| k.eq_ignore_ascii_case(&rel.kind)) {
            // Chart, dialog and macro sheets are kept as they are and written back in place (see
            // `passthrough`); detached views also retain their printable content and page setup.
            dialog_sheets.extend(read_dialog_sheet(&mut cx, &rel, &name, visibility(se), (wb.sheets.len(), chart_sheets.len(), macro_sheets.len())));
            if rel.kind.eq_ignore_ascii_case("chartsheet")
                && let Some((chart, print)) = read_chart_sheet(&mut cx, &rel.target)?
            {
                chart_sheets.push(ChartSheetPrint { name, visibility: visibility(se), before: wb.sheets.len(), chart, print });
            } else if crate::passthrough::MACRO_SHEET_KINDS.iter().any(|k| k.eq_ignore_ascii_case(&rel.kind))
                && let Some(sheet) = read_print_sheet(&mut cx, &rel.target, &name)
            {
                macro_sheets.push(MacroSheetPrint::new(name, visibility(se), wb.sheets.len(), chart_sheets.len(), sheet));
            }
            file_to_model.push(None);
            continue;
        }
        if rel.kind != "worksheet" {
            cx.warn(format!("sheet \"{name}\" is a {} and was skipped", rel.kind));
            file_to_model.push(None);
            continue;
        }
        let unique = names.keep_or_repair(&owners, &name, i);
        if unique != name {
            cx.warn(format!("sheet \"{name}\" was renamed \"{unique}\": sheet names must be unique and fit Excel's limits"));
        }
        let name = unique;
        cx.legacy_formulas.clear();
        let (mut sheet, read_controls) = match crate::sheet_read::read_sheet(&mut cx, &rel.target, &name) {
            Ok(s) => s,
            Err(IoError::TooLarge(m)) => return Err(IoError::TooLarge(m)),
            Err(e) => {
                cx.warn(format!("sheet \"{name}\" could not be read: {e}"));
                cx.legacy_formulas.clear();
                (Sheet::new(name.clone()), Default::default())
            }
        };
        legacy_formulas.push((wb.sheets.len(), std::mem::take(&mut cx.legacy_formulas)));
        let mut kept_pivots = Vec::new();
        let mut external_pivots = vec![];
        match crate::pivot::read_pivots(&mut cx, &mut pivot_caches, &rel.target, &name) {
            Ok(p) => {
                sheet.pivots = p.tables;
                kept_pivots = p.kept;
                external_pivots = p.external;
            }
            Err(IoError::TooLarge(m)) => return Err(IoError::TooLarge(m)),
            Err(e) => cx.warn(format!("PivotTables on sheet \"{name}\" could not be read: {e}")),
        }
        sheet.preserved = kept.sheet(&mut cx, &rel.target, &name, &external_pivots, &read_controls);
        sheet.preserved = crate::extlist::keep_sheet(&mut cx, &name, sheet.preserved.take(), kept.keeps());
        if !kept_pivots.is_empty() {
            let pivots = gridcraft_model::Preserved { pivots: kept_pivots, ..Default::default() };
            crate::passthrough::merge_preserved(&mut sheet.preserved, Some(std::sync::Arc::new(pivots)));
        }
        sheet.file_id = se.attr_u32("sheetId").unwrap_or(0);
        kept.charts(&mut cx, &mut sheet);
        sheet.visibility = visibility(se);
        file_to_model.push(Some(wb.sheets.len()));
        wb.sheets.push(Arc::new(sheet));
    }
    if wb.sheets.is_empty() {
        cx.warn("the workbook has no worksheets; added an empty sheet");
        wb.sheets.push(Arc::new(Sheet::new("Sheet1")));
    }
    // A kept sheet (chart, dialog or macro sheet) as the active tab: the model's active sheet is
    // the nearest worksheet before it, and the kept sheet is remembered (see `PreservedActiveTab`).
    let active_model = match file_to_model.get(active_tab).copied() {
        Some(Some(m)) => m,
        Some(None) => file_to_model.get(..active_tab).and_then(|f| f.iter().rev().find_map(|m| *m)).unwrap_or(0),
        None => 0,
    };
    let kept_active_rel = match file_to_model.get(active_tab) {
        Some(None) => sheet_els.get(active_tab).and_then(|se| se.attr("id")).map(str::to_string),
        _ => None,
    };
    wb.set_active_sheet(active_model);
    // PivotChart series whose references don't hold their cached points plot the cache.
    crate::chart::plot_pivot_caches(&mut wb, &cx.pivot_charts);

    wb.external_books = Arc::new(crate::external::read(&mut cx, &wb_xml, &wb_rels)?);

    // Defined names. Chartex parts refer to their data through hidden `_xlchart.*` names.
    let mut chart_names: Vec<(String, String)> = vec![];
    if let Some(dn) = wb_xml.child("definedNames") {
        for d in dn.kids("definedName") {
            let Some(name) = d.attr("name") else { continue };
            let scope = match d.attr_u32("localSheetId") {
                Some(i) => match file_to_model.get(i as usize).copied().flatten() {
                    Some(m) => Some(m),
                    None => continue,
                },
                None => None,
            };
            let text = d.text.trim();
            let lname = name.to_ascii_lowercase();
            // Excel's hidden filter-range name. For a sheet's own AutoFilter it is rebuilt from the
            // filter on save; any other (an in-place Advanced Filter's list range) is kept, hidden.
            let filter_name = lname == "_xlnm._filterdatabase";
            if filter_name && scope.and_then(|si| wb.sheets.get(si)).is_some_and(|sh| crate::write::has_filter_name(sh)) {
                continue;
            }
            if lname.starts_with("_xlchart.") {
                chart_names.push((lname, crate::fmla::from_file(&crate::chart::chart_ref_from_file(text))));
                continue;
            }
            if lname == "_xlnm.print_area" || lname == "_xlnm.print_titles" {
                if let Some(si) = scope
                    && let Some(sheet) = wb.sheet_mut(si)
                {
                    if lname == "_xlnm.print_area" {
                        sheet.print.set_print_areas(parse_print_areas(text));
                    } else {
                        let (rows, cols) = parse_print_titles(text);
                        sheet.print.title_rows = rows;
                        sheet.print.title_cols = cols;
                    }
                }
                continue;
            }
            wb.names.push(DefinedName {
                name: name.to_string(),
                scope,
                formula: crate::fmla::from_file(text),
                comment: d.attr("comment").unwrap_or("").to_string(),
                hidden: filter_name || d.flag("hidden", false),
            });
        }
    }

    if !chart_names.is_empty() {
        let resolve = |f: &mut String| {
            if let Some((_, r)) = chart_names.iter().find(|(n, _)| f.eq_ignore_ascii_case(n)) {
                *f = r.clone();
            }
        };
        let sheet_charts = wb.sheets.iter_mut().filter(|s| !s.charts.is_empty()).flat_map(|s| Arc::make_mut(s).charts.iter_mut());
        for ch in sheet_charts.chain(chart_sheets.iter_mut().map(|c| &mut c.chart)) {
            for s in ch.series.iter_mut() {
                resolve(&mut s.values);
                s.categories.iter_mut().for_each(&resolve);
                s.name.iter_mut().for_each(&resolve);
            }
        }
    }
    wb.chart_sheets = Arc::new(chart_sheets);
    crate::chart::settle_literal_names(&mut wb);
    wb.macro_sheets = Arc::new(macro_sheets);
    wb.dialog_sheets = Arc::new(dialog_sheets);

    read_doc_props(&mut cx.pkg, &root_rels, &mut wb.props);

    // A VBA project is carried through unchanged: GridCraft never runs macros, but preserving the
    // binary keeps macro-enabled workbooks from being silently stripped on save.
    let mut vba_signature = None;
    if let Some(r) = find_rel(&wb_rels, "vbaProject").cloned() {
        match cx.pkg.read(&r.target) {
            Ok(Some(data)) => {
                let project = Arc::new(data);
                let mut warnings = Vec::new();
                vba_signature = crate::vba_signature::read(&mut cx.pkg, &r.target, &project, &mut |w| warnings.push(w))?;
                warnings.into_iter().for_each(|w| cx.warn(w));
                wb.vba_project = Some(project);
                cx.warn("macros (VBA project) were kept but not executed");
            }
            Ok(None) => cx.warn("macros (VBA project) reference a missing part and were dropped"),
            Err(IoError::TooLarge(m)) => return Err(IoError::TooLarge(m)),
            Err(e) => cx.warn(format!("macros (VBA project) could not be read and were dropped: {e}")),
        }
    }
    wb.preserved = kept.workbook(&mut cx, &wb_part, &wb_xml, &file_to_model, &pivot_caches);
    if let Some(rel_id) = kept_active_rel
        && let Some(p) = wb.preserved.as_mut()
        && p.sheets.iter().any(|s| s.rel_id == rel_id)
    {
        Arc::make_mut(p).active_tab = Some(gridcraft_model::preserved::PreservedActiveTab { rel_id, model_active: active_model });
    }
    if let Some(sig) = vba_signature {
        let mut p = wb.preserved.as_deref().cloned().unwrap_or_default();
        p.vba_signature = Some(sig);
        wb.preserved = Some(Arc::new(p));
    }
    // PivotTables whose cache is rebuilt on save don't need their original parts.
    crate::pivot::drop_rebuildable_kept(&mut wb);
    crate::web_publishing::read(&wb_xml, &mut wb);
    if let Some(w) = cx.python.warning() {
        cx.warn(w);
    }
    // Calls of LAMBDA names are spelled like the names (the parser upper-cases them).
    wb.apply_name_call_case();
    // Legacy formulas read as dynamic-array formulas with Excel's implicit `@`.
    crate::array_formula::apply_legacy(&mut wb, legacy_formulas, functions);
    wb.styles = cx.styles;
    wb.phonetics = cx.phonetics;
    crate::drawing::refresh_general_text_links(&mut wb);
    for part in cx.pkg.checksum_failures() {
        cx.report.warn(crate::package::checksum_warning(part));
    }
    Ok((wb, cx.report))
}

/// Imports the shared OPC core and extended document properties.
pub(crate) fn read_doc_props(pkg: &mut Package<'_>, root_rels: &[Rel], props: &mut gridcraft_model::DocProps) {
    // Document properties.
    if let Some(r) = find_rel(root_rels, "core-properties").cloned()
        && let Ok(Some(x)) = pkg.read_xml(&r.target)
    {
        let get = |n: &str| x.child(n).map(|e| e.text.clone()).unwrap_or_default();
        props.title = get("title");
        props.subject = get("subject");
        props.author = get("creator");
        props.keywords = get("keywords");
        props.description = get("description");
        props.category = get("category");
        props.language =
            Some(get("language")).filter(|l| l.len() <= 35 && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')).unwrap_or_default();
        props.last_modified_by = get("lastModifiedBy");
        // Bound revision text and retain only ASCII digits, without changing leading zeroes.
        props.revision = Some(get("revision")).filter(|r| (1..=10).contains(&r.len()) && r.bytes().all(|b| b.is_ascii_digit())).unwrap_or_default();
        // Dates are kept only when they look like W3CDTF, so a hostile file can't smuggle markup
        // or an unbounded string into what is written back.
        let date = |n: &str| Some(get(n)).filter(|d| is_w3cdtf(d)).unwrap_or_default();
        props.created = date("created");
        props.modified = date("modified");
    }
    if let Some(r) = find_rel(root_rels, "extended-properties").cloned()
        && let Ok(Some(x)) = pkg.read_xml(&r.target)
    {
        props.manager = x.child("Manager").map(|e| e.text.clone()).unwrap_or_default();
        props.company = x.child("Company").map(|e| e.text.clone()).unwrap_or_default();
        props.hyperlink_base = x.child("HyperlinkBase").map(|e| e.text.clone()).unwrap_or_default();
    }
}

fn visibility(se: &El) -> Visibility {
    match se.attr("state") {
        Some("hidden") => Visibility::Hidden,
        Some("veryHidden") => Visibility::VeryHidden,
        _ => Visibility::Visible,
    }
}

/// A detached macro or dialog sheet's layout and page setup for printing. The worksheet reader
/// handles their shared children (CT_Macrosheet: [MS-XLSX] 2.1.11; CT_Dialogsheet: ECMA-376
/// §18.3.1.34). Macro formulas are never evaluated. An unreadable part prints nothing; the
/// read adds no warnings (the kept part already has its own) and leaves object ids as they were.
fn read_print_sheet(cx: &mut Ctx<'_>, part: &str, name: &str) -> Option<Sheet> {
    let warnings = cx.report.warnings.len();
    let next_id = cx.next_id;
    let read = crate::sheet_read::read_sheet(cx, part, name);
    cx.report.warnings.truncate(warnings);
    cx.next_id = next_id;
    cx.legacy_formulas.clear();
    read.ok().map(|(sheet, _)| sheet)
}

/// Keep only inert controls in the dialog's print view. Index-dependent features belong to
/// editable worksheets and must not resolve against the worksheet at this tab position.
fn read_dialog_sheet(cx: &mut Ctx<'_>, rel: &Rel, name: &str, visibility: Visibility, order: (usize, usize, usize)) -> Option<DialogSheetPrint> {
    if !rel.kind.eq_ignore_ascii_case("dialogsheet") {
        return None;
    }
    let mut sheet = read_print_sheet(cx, &rel.target, name)?;
    crate::controls::read_dialog_frame(cx, &rel.target, &mut sheet);
    let mut controls = std::mem::take(&mut sheet.controls);
    for control in &mut controls {
        control.action = None;
        control.link = None;
        control.input_range = None;
    }
    let mut sheet = MacroSheetPrint::new(name.into(), visibility, 0, 0, sheet).sheet;
    sheet.controls = controls;
    Some(DialogSheetPrint { name: name.into(), visibility, before: order.0, charts_before: order.1, macros_before: order.2, sheet })
}

/// The chart and page setup of a chart sheet part (ECMA-376 Part 1 §18.3.1.12), for printing:
/// the chart behind its `<drawing>`, read with the embedded-chart reader, and its
/// `<pageSetup>` orientation and paper, `<pageMargins>` and `<headerFooter>`. `None` when the
/// sheet, its drawing or its chart is missing or unreadable. Problems are not reported: the
/// parts are kept for saving either way (see `passthrough`), which warns about them.
fn read_chart_sheet(cx: &mut Ctx<'_>, part: &str) -> Result<Option<(Chart, PrintSettings)>, IoError> {
    let warned = cx.report.warnings.len();
    let found = chart_sheet_parts(cx, part);
    cx.report.warnings.truncate(warned);
    found
}

fn chart_sheet_parts(cx: &mut Ctx<'_>, part: &str) -> Result<Option<(Chart, PrintSettings)>, IoError> {
    let Some(x) = cx.optional_xml(part)? else { return Ok(None) };
    let rels = match cx.pkg.rels(part) {
        Ok(r) => r,
        Err(IoError::TooLarge(m)) => return Err(IoError::TooLarge(m)),
        Err(_) => return Ok(None),
    };
    let Some(drawing) = x.child("drawing").and_then(|d| d.attr("id")).and_then(|id| rels.iter().find(|r| r.id == id && !r.external)) else {
        return Ok(None);
    };
    let mut holder = Sheet::new("");
    match crate::drawing::read_drawing(cx, &drawing.target, &mut holder) {
        Ok(()) => {}
        Err(IoError::TooLarge(m)) => return Err(IoError::TooLarge(m)),
        Err(_) => return Ok(None),
    }
    let Some(chart) = holder.charts.into_iter().next() else { return Ok(None) };
    // Excel prints a chart sheet in landscape unless its `<pageSetup>` says portrait (a missing
    // `<pageSetup>`, a missing `orientation` and `orientation="default"` are all landscape).
    let mut print = PrintSettings::default();
    for e in &x.children {
        match e.name.as_str() {
            "pageMargins" => crate::sheet_read::read_page_margins(e, &mut print),
            "pageSetup" => crate::sheet_read::read_paper(e, &mut print),
            "headerFooter" => crate::sheet_read::read_header_footer(e, &mut print),
            _ => {}
        }
    }
    let portrait = x.child("pageSetup").and_then(|e| e.attr("orientation")) == Some("portrait");
    print.orientation = if portrait { gridcraft_model::Orientation::Portrait } else { gridcraft_model::Orientation::Landscape };
    Ok(Some((chart, print)))
}

/// Repairs binary workbook sheet names before their index-based references are decoded.
pub(crate) fn repair_sheet_names<'a>(names: impl Iterator<Item = &'a mut String>, report: &mut ReadReport) {
    let mut used = SheetNames::default();
    let mut changed = false;
    for (i, name) in names.enumerate() {
        let repaired = used.unique(name, i);
        changed |= repaired != *name;
        *name = repaired;
    }
    if changed {
        report.warn("Some sheet names were shortened or renamed to valid, unique sheet names.");
    }
}

/// Strips a sheet qualifier (`'My Sheet'!$A$1` → `$A$1`).
fn strip_sheet(s: &str) -> &str {
    match s.rfind('!') {
        Some(i) => s.get(i + 1..).unwrap_or(""),
        None => s,
    }
}

/// Every range of a print area (`'S'!$A$1:$B$2,'S'!$D$3`) in order; parts that don't parse are
/// skipped. Commas inside a quoted sheet name (`'a, b'!$A$1`) don't separate ranges.
pub fn parse_print_areas(text: &str) -> Vec<RangeRef> {
    split_outside_quotes(text).into_iter().filter_map(|part| RangeRef::parse(&strip_sheet(part.trim()).replace('$', ""))).collect()
}

/// Splits on commas that are not inside a single-quoted sheet name (`''` is a quote inside one).
fn split_outside_quotes(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut quoted = false;
    let mut start = 0;
    for (i, ch) in text.char_indices() {
        match ch {
            '\'' => quoted = !quoted,
            ',' if !quoted => {
                out.push(text.get(start..i).unwrap_or(""));
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(text.get(start..).unwrap_or(""));
    out
}

/// A print-titles span: the first and last row (or column) repeated on each page.
type TitleSpan = Option<(u32, u32)>;

pub fn parse_print_titles(text: &str) -> (TitleSpan, TitleSpan) {
    let mut rows = None;
    let mut cols = None;
    for part in text.split(',') {
        let p = strip_sheet(part.trim()).replace('$', "");
        let Some((a, b)) = p.split_once(':') else { continue };
        if let (Ok(r0), Ok(r1)) = (a.parse::<u32>(), b.parse::<u32>()) {
            if r0 >= 1 && r1 >= r0 && r1 <= gridcraft_core::MAX_ROWS {
                rows = Some((r0 - 1, r1 - 1));
            }
        } else if let (Some(c0), Some(c1)) = (gridcraft_core::letters_to_col(a), gridcraft_core::letters_to_col(b))
            && c1 >= c0
        {
            cols = Some((c0, c1));
        }
    }
    (rows, cols)
}

/// A W3CDTF timestamp as Office writes it (`2026-10-31T09:15:00Z`, optionally with fractional
/// seconds or a `+hh:mm` offset): digits and the separators only, at most 40 characters.
pub(crate) fn is_w3cdtf(s: &str) -> bool {
    let b = s.as_bytes();
    (10..=40).contains(&b.len())
        && b.get(4) == Some(&b'-')
        && b.get(7) == Some(&b'-')
        && b.iter().take(4).all(u8::is_ascii_digit)
        && s.chars().all(|c| c.is_ascii_digit() || matches!(c, '-' | ':' | 'T' | 'Z' | '.' | '+'))
}
