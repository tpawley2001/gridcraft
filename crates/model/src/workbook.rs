//! Workbooks.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use gridcraft_core::{CellRef, DateSystem, RangeRef, Value};
use gridcraft_formula::Expr;
use serde::{Deserialize, Serialize};

use crate::cell::Formula;
use crate::sheet::Sheet;
use crate::style::{Style, StyleTable, Theme};

/// Most equation source, in bytes, one [`Workbook::refresh_equations`] lays out: about 2,500
/// typical equations, or a few seconds of the slowest 4 KB sources.
pub const MAX_EQUATION_LAYOUT_BYTES: usize = 128 * 1024;

/// Why an equation past [`MAX_EQUATION_LAYOUT_BYTES`] has no layout.
pub const EQUATION_BUDGET_MESSAGE: &str = "This workbook has more equations than are laid out at once; edit this equation to lay it out.";

/// The longest sheet name Excel accepts, in UTF-16 code units: a character outside the Basic
/// Multilingual Plane, such as most emoji, counts as two. Excel refuses an XLSX whose sheet name
/// is longer, even when it has no more than 31 characters (#4454).
pub const MAX_SHEET_NAME_UNITS: usize = 31;

/// The longest start of `name` that fits in `units` UTF-16 code units, without splitting a
/// character.
pub fn sheet_name_prefix(name: &str, units: usize) -> &str {
    let mut used = 0;
    for (i, c) in name.char_indices() {
        used += c.len_utf16();
        if used > units {
            return name.get(..i).unwrap_or_default();
        }
    }
    name
}

/// A sheet name made from any text, such as a file name or a sheet name read from a file: without
/// the characters a sheet name can't hold (`: \ / ? * [ ]`), cut to [`MAX_SHEET_NAME_UNITS`], and
/// without apostrophes at either end, which the cut can expose. Empty when nothing is left; the
/// caller picks a default name then.
pub fn sheet_name_from(text: &str) -> String {
    let clean: String = text.chars().filter(|c| !matches!(c, ':' | '\\' | '/' | '?' | '*' | '[' | ']')).collect();
    sheet_name_prefix(&clean, MAX_SHEET_NAME_UNITS).trim_matches('\'').to_string()
}

/// `base` followed by `suffix` (such as ` (2)`), with `base` shortened so the whole suffix fits in
/// [`MAX_SHEET_NAME_UNITS`] and stripped of trailing spaces. The suffix is kept as it is, so the
/// caller passes one without the characters a sheet name can't hold; the result is then no longer
/// than [`MAX_SHEET_NAME_UNITS`] UTF-16 units when the suffix is no longer than that. Whether the
/// name is free in a workbook is the caller's check.
pub fn sheet_name_with_suffix(base: &str, suffix: &str) -> String {
    let keep = MAX_SHEET_NAME_UNITS.saturating_sub(suffix.encode_utf16().count());
    format!("{}{suffix}", sheet_name_prefix(base, keep).trim_end())
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CalcMode {
    #[default]
    Automatic,
    AutomaticExceptTables,
    Manual,
}

/// Options › Advanced › "For objects, show" (`<workbookPr showObjects>`, ECMA-376 `ST_Objects`):
/// whether charts, pictures, shapes and slicers are drawn. Ctrl+6 switches between `All` and
/// `None`; `Placeholders` only comes from files and is kept as it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShowObjects {
    #[default]
    All,
    Placeholders,
    None,
}

/// External-link update policy stored in XLSX (`ST_UpdateLinks`).
/// Retaining this policy never refreshes or follows a link.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpdateLinks {
    UserSet,
    Never,
    Always,
}

/// The built-in identity of a named cell style (ECMA-376 Part 1 §18.8.7 `cellStyle`): which of
/// the application's built-in styles it is, and how it is listed. Kept across an open + save.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CellStyleId {
    /// `builtinId`: the built-in style this one is (0 Normal, 3 Comma, 8 Hyperlink, …).
    pub builtin_id: Option<u32>,
    /// `iLevel`: the outline level of a RowLevel_n / ColLevel_n style (builtinId 1 / 2), n - 1.
    pub i_level: Option<u32>,
    /// `hidden`: not shown in the style gallery.
    pub hidden: bool,
    /// `customBuiltin`: a built-in style the user changed.
    pub custom_builtin: bool,
}

/// The workbook's custom table and PivotTable styles (ECMA-376 Part 1 §18.8.42 `tableStyles`), kept
/// so an open + save keeps them. A table naming one is drawn from its elements
/// (`gridcraft_engine::tables::table_cell_style`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableStyles {
    /// `defaultTableStyle` as written, when the file stated it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_table_style: Option<String>,
    /// `defaultPivotStyle` as written, when the file stated it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_pivot_style: Option<String>,
    /// The custom styles, in file order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub styles: Vec<CustomTableStyle>,
}

impl TableStyles {
    /// Nothing to keep: no custom styles and no stated defaults.
    pub fn is_empty(&self) -> bool {
        self.styles.is_empty() && self.default_table_style.is_none() && self.default_pivot_style.is_none()
    }
}

/// One custom table style (§18.8.40 `tableStyle`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomTableStyle {
    pub name: String,
    /// Usable for PivotTables (`pivot`, default true).
    pub pivot: bool,
    /// Usable for tables (`table`, default true).
    pub table: bool,
    /// The style's elements, in file order.
    pub elements: Vec<TableStyleElement>,
}

impl Default for CustomTableStyle {
    fn default() -> Self {
        CustomTableStyle { name: String::new(), pivot: true, table: true, elements: vec![] }
    }
}

/// One element of a custom table style (§18.8.41 `tableStyleElement`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableStyleElement {
    /// `type` as written (§18.18.83 `ST_TableStyleType`; unknown values are kept).
    pub kind: String,
    /// `size`: the stripe band size (default 1).
    pub size: u32,
    /// The differential format `dxfId` pointed at; `None` when absent or out of range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dxf: Option<Style>,
}

impl Default for TableStyleElement {
    fn default() -> Self {
        TableStyleElement { kind: String::new(), size: 1, dxf: None }
    }
}

/// `workbookProtection` settings besides the structure lock ([`Workbook::protected_structure`]
/// and [`Workbook::structure_password`] stay the authority for it).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkbookLocks {
    /// An explicit `lockStructure="0"` (kept as written when the structure isn't protected).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock_structure: Option<bool>,
    /// `lockWindows`, when the attribute was present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock_windows: Option<bool>,
    /// `lockRevision`, when the attribute was present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock_revision: Option<bool>,
    /// The workbook password while the structure isn't protected (it then guards only windows).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workbook_password: Option<crate::PasswordHash>,
    /// The revisions password (`revisionsPassword` or the `revisions…` hash group).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revisions_password: Option<crate::PasswordHash>,
}

impl WorkbookLocks {
    pub fn is_default(&self) -> bool {
        *self == WorkbookLocks::default()
    }
}

/// Additional XLSX `workbookPr` settings (ECMA-376 Part 1 §18.2.28).
/// `None` leaves the attribute absent, using the schema default; `Some` retains
/// an explicit value, including false and defaults. These are preservation settings.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkbookOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_compress_pictures: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discard_image_edit_data: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_image_dpi: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update_links: Option<UpdateLinks>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_ink_annotation: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide_pivot_field_list: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_pivot_chart_filter: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_border_unselected_tables: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_compatibility: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_compatibility: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_theme_version: Option<u32>,
}

/// The workbook window's display settings from `<workbookView>` (Excel: File › Options ›
/// Advanced, "Display options for this workbook"): whether the window shows the sheet tabs
/// and the two scroll bars, and how much of the horizontal bar the tabs take (`tabRatio`,
/// thousandths of the bar; the format's default is 600). XLSX I/O normalizes this
/// share to 0–1000, including values supplied directly through the model.
///
/// The values are modelled so an open + save keeps them — a workbook Excel saved with the
/// tabs hidden must not come back with them shown and the settings gone. The app does not
/// act on them yet and there is no Options control for them; that is the other half of
/// storytold/gridcraft#3057.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkbookView {
    #[serde(default = "yes")]
    pub show_sheet_tabs: bool,
    #[serde(default = "yes")]
    pub show_horizontal_scroll: bool,
    #[serde(default = "yes")]
    pub show_vertical_scroll: bool,
    #[serde(default = "default_tab_ratio")]
    pub tab_ratio: u32,
    /// Where the workbook's window was and how big it was when the file was saved
    /// (`xWindow`, `yWindow`, `windowWidth`, `windowHeight`); `None` when the file stores none.
    #[serde(default)]
    pub window: Option<WindowRect>,
}

/// A workbook window's stored position and size, in twips (ECMA-376 Part 1 §18.2.30).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

fn yes() -> bool {
    true
}

fn default_tab_ratio() -> u32 {
    600
}

impl Default for WorkbookView {
    fn default() -> Self {
        WorkbookView { show_sheet_tabs: true, show_horizontal_scroll: true, show_vertical_scroll: true, tab_ratio: default_tab_ratio(), window: None }
    }
}

impl WorkbookView {
    /// The entire bar, in thousandths: the upper bound used by XLSX I/O.
    pub const MAX_TAB_RATIO: u32 = 1000;

    fn is_default(&self) -> bool {
        *self == WorkbookView::default()
    }
}

/// File › Options › Formulas › Calculation options, stored per workbook (`<calcPr>`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CalcSettings {
    pub mode: CalcMode,
    /// Enable iterative calculation: circular references are calculated repeatedly instead of
    /// reporting an error.
    pub iterative: bool,
    /// Maximum Iterations, 1 to [`CalcSettings::MAX_ITERATIONS`].
    pub max_iterations: u32,
    /// Maximum Change: iteration stops once no value in a circular reference changes by more.
    pub max_change: f64,
    /// Use precision as displayed.
    pub precision_as_displayed: bool,
    /// R1C1 reference style (`<calcPr refMode="R1C1"/>`): kept with the file and written back;
    /// GridCraft itself shows and takes A1 references.
    #[serde(default)]
    pub r1c1: bool,
    /// File › Options › Formulas › Recalculate workbook before saving (`calcPr calcOnSave`), on by
    /// default: in manual mode a save recalculates the workbook first, so the file holds current
    /// results. Kept but without effect while the workbook calculates automatically.
    #[serde(default = "default_true_calc_on_save")]
    pub recalculate_before_save: bool,
}

fn default_true_calc_on_save() -> bool {
    true
}

impl CalcSettings {
    /// Whether a save recalculates the workbook first: manual mode with the setting on.
    #[must_use]
    pub fn recalculates_on_save(&self) -> bool {
        self.mode == CalcMode::Manual && self.recalculate_before_save
    }
}

impl Default for CalcSettings {
    fn default() -> Self {
        CalcSettings {
            mode: CalcMode::Automatic,
            iterative: false,
            max_iterations: Self::DEFAULT_ITERATIONS,
            max_change: Self::DEFAULT_CHANGE,
            precision_as_displayed: false,
            r1c1: false,
            recalculate_before_save: true,
        }
    }
}

impl CalcSettings {
    pub const DEFAULT_ITERATIONS: u32 = 100;
    pub const DEFAULT_CHANGE: f64 = 0.001;
    /// The largest Maximum Iterations Excel accepts.
    pub const MAX_ITERATIONS: u32 = 32_767;

    /// Sets Maximum Iterations, kept within 1 to [`CalcSettings::MAX_ITERATIONS`].
    pub fn set_max_iterations(&mut self, n: u32) {
        self.max_iterations = n.clamp(1, Self::MAX_ITERATIONS);
    }

    /// Sets Maximum Change (its magnitude); a value that isn't finite is ignored.
    pub fn set_max_change(&mut self, d: f64) {
        if d.is_finite() {
            self.max_change = d.abs();
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DefinedName {
    pub name: String,
    /// `None` = workbook scope; otherwise the sheet index.
    pub scope: Option<usize>,
    /// Formula text without `=` (`Sheet1!$A$1:$A$10`, `0.07`, `LAMBDA(x,x*2)`).
    pub formula: String,
    pub comment: String,
    pub hidden: bool,
}

/// The language, script, country and font a document gives one script's text by default, each
/// `None` when unstated. Codes are as files spell them (`de`/`DE`; ODF states "no language" as
/// language `zxx` with country `none`). ODF 1.2 and later can also state a script code (`Latn` in `sr-Latn-RS`) and a full
/// BCP 47 tag for locales the separate codes cannot express (`ca-ES-valencia`); both are kept so
/// such a locale survives open and save.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ScriptDefault {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// ISO 15924 script code (ODF `fo:script`, `style:script-asian`, `style:script-complex`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// BCP 47 language tag (ODF `style:rfc-language-tag`, `-asian`, `-complex`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rfc_language_tag: Option<String>,
    /// The font family name (not an ODF `style:font-face` declaration name: a reader resolves
    /// `style:font-name-asian`/`-complex` to its family, a writer declares a face for it). Read
    /// for Asian and complex text only; Western text takes the default style's font, so
    /// `western.font` is unused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
}

impl ScriptDefault {
    pub fn is_empty(&self) -> bool {
        self.language.is_none() && self.script.is_none() && self.country.is_none() && self.rfc_language_tag.is_none() && self.font.is_none()
    }
}

/// Default language and fonts of Western, Asian (CJK) and complex (right-to-left, Indic) text.
/// Empty unless a reader for a format that states them fills them (OpenDocument puts them on
/// its default cell style); Excel has no equivalent, so XLSX neither reads nor writes them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TextDefaults {
    #[serde(default, skip_serializing_if = "ScriptDefault::is_empty")]
    pub western: ScriptDefault,
    #[serde(default, skip_serializing_if = "ScriptDefault::is_empty")]
    pub asian: ScriptDefault,
    #[serde(default, skip_serializing_if = "ScriptDefault::is_empty")]
    pub complex: ScriptDefault,
}

impl TextDefaults {
    pub fn is_empty(&self) -> bool {
        self.western.is_empty() && self.asian.is_empty() && self.complex.is_empty()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DocProps {
    pub title: String,
    pub subject: String,
    pub author: String,
    pub company: String,
    pub keywords: String,
    pub description: String,
    /// `cp:category`.
    #[serde(default)]
    pub category: String,
    /// `dc:language` (`en-US`).
    #[serde(default)]
    pub language: String,
    /// `cp:lastModifiedBy`: who saved the file last, as the file says.
    #[serde(default)]
    pub last_modified_by: String,
    /// `cp:revision`: revision text as read, without incrementing on save.
    #[serde(default)]
    pub revision: String,
    /// `dcterms:created` and `dcterms:modified`, W3CDTF text as read (`2026-10-31T09:15:00Z`), kept
    /// so a round trip doesn't erase when the workbook was made. Empty when the file had none.
    #[serde(default)]
    pub created: String,
    #[serde(default)]
    pub modified: String,
    /// app.xml `Manager` (.xls: DocumentSummaryInformation PIDSI_MANAGER).
    #[serde(default)]
    pub manager: String,
    /// app.xml `HyperlinkBase`: the base relative hyperlinks resolve against.
    #[serde(default)]
    pub hyperlink_base: String,
}

/// The values a linked workbook had when the file was last saved with the link updated
/// (`<externalLink>` `sheetDataSet`). `[n]` in a formula is the workbook's `external_books[n - 1]`.
/// GridCraft doesn't open linked files: references into them read these values, as Excel does
/// while the source is closed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExternalBook {
    /// The linked workbook's path as the link holds it (`C:\links\Source.xlsx`, or a bare file name for a
    /// relative link); empty when the file didn't say.
    pub path: String,
    /// Added here by a reference typed to another workbook, not read from the file: saving
    /// writes its link part from this model, where links read from the file are kept as they
    /// were.
    pub added: bool,
    pub sheets: Vec<ExternalSheet>,
    /// The linked workbook's defined names (`[1]!Rates`, `[1]Sheet1!Rates`).
    pub names: Vec<ExternalName>,
    /// The link isn't to a workbook (a DDE or OLE link), or its part is missing or unreadable.
    /// What formulas read through it can't be calculated, apart from `items`: the cells keep the
    /// values saved for them.
    pub opaque: bool,
    /// A DDE link's items with the values saved for them (`[1]!Price` reads item `Price`). An
    /// item saved without values isn't here.
    pub items: Vec<(String, Value)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExternalSheet {
    pub name: String,
    /// Cached cells, sorted by position (row, then column).
    pub cells: Vec<(CellRef, Value)>,
    /// The last update of the link couldn't read this sheet (`refreshError`): Excel keeps the
    /// cells it had saved, and references to anything else in it are `#REF!`.
    pub refresh_error: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExternalName {
    pub name: String,
    /// Index into the book's `sheets` of the sheet the name is scoped to; `None` = workbook scope.
    pub sheet: Option<usize>,
    /// What the name refers to (without `=`); its sheets are the linked workbook's. Empty when
    /// the file saved the name without a definition.
    pub refers_to: String,
}

impl ExternalBook {
    /// The linked file's name, without its folder.
    pub fn file_name(&self) -> &str {
        self.path.rsplit(['\\', '/']).next().unwrap_or(&self.path)
    }
    /// The linked file's folder with its trailing separator (`C:\links\`); empty for a bare
    /// file name.
    pub fn folder(&self) -> &str {
        self.path.get(..self.path.len() - self.file_name().len()).unwrap_or("")
    }
    pub fn sheet(&self, name: &str) -> Option<&ExternalSheet> {
        self.sheets.get(self.sheet_index(name)?)
    }
    /// The position in `sheets` of the sheet named `name`.
    pub fn sheet_index(&self, name: &str) -> Option<usize> {
        self.sheets.iter().position(|s| s.name.eq_ignore_ascii_case(name))
    }
    /// The name `name` as seen from sheet `sheet` (`None` = from the workbook): the sheet's own
    /// name first, then the workbook-scoped one.
    pub fn name(&self, name: &str, sheet: Option<&str>) -> Option<&ExternalName> {
        let si = sheet.and_then(|s| self.sheet_index(s));
        let find = |scope: Option<usize>| self.names.iter().find(|n| n.sheet == scope && n.name.eq_ignore_ascii_case(name));
        si.and_then(|i| find(Some(i))).or_else(|| find(None))
    }
    /// The value saved for DDE item `name` (`[1]!Price`).
    pub fn item(&self, name: &str) -> Option<&Value> {
        self.items.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v)
    }
}

impl ExternalSheet {
    /// The cached value at `c` (blank when the link didn't store the cell).
    pub fn value(&self, c: CellRef) -> Value {
        self.cells.binary_search_by(|(p, _)| p.cmp(&c)).ok().and_then(|i| self.cells.get(i)).map(|(_, v)| v.clone()).unwrap_or_default()
    }
    /// The cached cells inside `range`, in order.
    pub fn cells_in(&self, range: RangeRef) -> impl Iterator<Item = &(CellRef, Value)> {
        let from = self.cells.partition_point(|(p, _)| p.row < range.start.row);
        self.cells.get(from..).unwrap_or_default().iter().take_while(move |(p, _)| p.row <= range.end.row).filter(move |(p, _)| range.contains(*p))
    }
    /// The smallest range holding every cached cell.
    pub fn extent(&self) -> Option<RangeRef> {
        let (first, last) = (self.cells.first()?.0, self.cells.last()?.0);
        let (c0, c1) = self.cells.iter().fold((u32::MAX, 0), |(a, b), (p, _)| (a.min(p.col), b.max(p.col)));
        Some(RangeRef::new(CellRef::new(first.row, c0), CellRef::new(last.row, c1)))
    }
}
/// One phonetic (furigana) run of a string item (`<rPh>`): the reading `text` and the range of the
/// base text it annotates.
///
/// `start` and `end` are zero-based offsets into the base text (`sb` and `eb` in the file) with
/// `start < end`; reading keeps them within the text's length in UTF-16 code units. Behaviour
/// reference: ISO/IEC 29500-1 §18.4.6 `rPh` and the Microsoft Learn `PhoneticRun` class.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhoneticRun {
    pub start: u32,
    pub end: u32,
    pub text: String,
}

/// The `<phoneticPr>` of a string item: how its phonetic runs are displayed. `kind` (`type`) and
/// `alignment` only ever hold values ISO/IEC 29500-1 §18.18.57 `ST_PhoneticType` / §18.18.56
/// `ST_PhoneticAlignment` define, so damaged files cannot be written back invalid.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhoneticProps {
    /// `fontId`: a required attribute, an index into the style sheet's fonts. A file without one
    /// gets 0 — the Normal style's font, which an out-of-range index falls back to anyway.
    #[serde(default)]
    pub font_id: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alignment: Option<String>,
}

/// The phonetic (furigana) data of one shared string: its `<rPh>` runs, in document order, and its
/// `<phoneticPr>` when the file had one.
///
/// `text` is the string's base text — the only handle a cell keeps on its shared string — and is
/// the key the writer uses to re-emit the runs next to the right `<si>`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhoneticString {
    pub text: String,
    pub runs: Vec<PhoneticRun>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub props: Option<PhoneticProps>,
}

fn is_all(s: &ShowObjects) -> bool {
    *s == ShowObjects::All
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Workbook {
    pub sheets: Vec<Arc<Sheet>>,
    pub names: Vec<DefinedName>,
    pub styles: StyleTable,
    pub theme: Theme,
    pub date_system: DateSystem,
    pub calc: CalcSettings,
    #[serde(default, skip_serializing_if = "is_all")]
    pub show_objects: ShowObjects,
    /// Image, link, display and compatibility options retained from XLSX.
    #[serde(default)]
    pub options: WorkbookOptions,
    /// The workbook's VBA code name (`ThisWorkbook`, or one set in the VBA editor). `None` = not stored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code_name: Option<String>,
    /// Trust Center › Privacy Options › "Remove personal information from file properties on save"
    /// (`<workbookPr filterPrivacy="1"/>`): kept with the file, and while it is on the author and
    /// company are left out of the XLSX files GridCraft writes, as Excel leaves them empty. Other
    /// formats aren't filtered: the workbook's own serialization still holds them.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub remove_personal_info: bool,
    /// Read and set with [`Workbook::active_sheet`] and [`Workbook::set_active_sheet`].
    pub active_sheet: ActiveSheet,
    /// Set when a worksheet is activated (by command) after the workbook was opened: a kept chart,
    /// dialog or macro sheet that was the file's active tab then stops being it on save. View
    /// state, set in place like `active_sheet`; not in JSON.
    #[serde(skip)]
    pub worksheet_activated: ViewFlag,
    /// The workbook window's display settings (`<workbookView>`), kept across an open + save.
    #[serde(default, skip_serializing_if = "WorkbookView::is_default")]
    pub view: WorkbookView,
    pub props: DocProps,
    /// Workbook structure protection.
    pub protected_structure: bool,
    /// Hash of the structure protection's password, never the password. XLSX
    /// `workbookProtection` writes its Excel form ([`crate::PasswordHash::excel`]); a digest
    /// alone has none and is not written there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub structure_password: Option<crate::PasswordHash>,
    /// The rest of `workbookProtection`: window and revision locks and passwords that structure
    /// protection doesn't own, kept across an open + save (not enforced).
    #[serde(default, skip_serializing_if = "WorkbookLocks::is_default")]
    pub locks: WorkbookLocks,
    /// "Password to modify" (XLSX `fileSharing`): the file opens read-only unless it is given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub write_reservation: Option<WriteReservation>,
    /// Custom fill lists (Options › Custom Lists) beyond the built-in ones.
    pub custom_lists: Vec<Vec<String>>,
    /// Named cell styles (Cell Styles gallery): name → style.
    pub cell_styles: Vec<(String, crate::style::Style)>,
    /// Built-in identity of named cell styles read from a file, by style name (styles without
    /// an entry are written with the identity their name implies).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cell_style_ids: Vec<(String, CellStyleId)>,
    /// Phonetic (furigana) data of shared strings (`xl/sharedStrings.xml`), one entry per string
    /// text, so that an open + save keeps a Japanese workbook's readings. Written back next to the
    /// `<si>` holding the same text.
    ///
    /// Keyed by text because that is all a cell keeps of its shared string: the saved table holds
    /// each text once (the format's `uniqueCount`), so two `<si>` items that share a base text can
    /// only keep one reading — the reader keeps the first and warns. Empty for workbooks without
    /// phonetic data; not present in older JSON. Modelled data (unlike [`Workbook::preserved`],
    /// which holds unmodelled parts), so it is saved to JSON as well as to XLSX.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub phonetics: Vec<PhoneticString>,
    /// The workbook's custom legacy colour palette (XLSX `colors/indexedColors`), ARGB, exactly 64
    /// entries when present. `None` = the built-in palette. Kept so an open + save keeps it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indexed_colors: Option<Vec<u32>>,
    /// The workbook's Recent Colors (XLSX `colors/mruColors`), ARGB, most recent first, kept as read.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mru_colors: Vec<u32>,
    /// The workbook's custom table / PivotTable styles (XLSX `tableStyles`), kept as read.
    #[serde(default, skip_serializing_if = "TableStyles::is_empty")]
    pub table_styles: TableStyles,
    /// VBA project (`xl/vbaProject.bin`) carried through unchanged. GridCraft does not run
    /// macros; the blob is preserved so that saving a macro-enabled workbook never destroys the
    /// macros it arrived with. base64 in JSON. `None` = the workbook has no macros. Shared, so a
    /// copy of the workbook (every edit's undo step) doesn't copy it.
    #[serde(default, with = "crate::b64::opt")]
    pub vba_project: Option<Arc<Vec<u8>>>,
    /// Field separator of the CSV this workbook was read from, so saving it as CSV writes the same
    /// separator back (a `;` file stays a `;` file). `None` = not read from CSV: CSV saves use `,`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub csv_delimiter: Option<u8>,
    /// GridCraft macros (typed command lists, not VBA), in the order the macro list shows them.
    /// The JSON format keeps them as this field; xlsx keeps them in hidden defined names.
    #[serde(default, skip_serializing_if = "crate::macros::Macros::is_empty", skip_deserializing)]
    pub macros: crate::macros::Macros,
    /// The `macros` entries of a JSON file as read, before the engine checks each one on its own
    /// and moves it into `macros`, so one damaged or newer macro doesn't stop the file opening.
    /// Never written.
    #[serde(rename = "macros", default, skip_serializing, deserialize_with = "crate::macros::entries")]
    pub macros_read: Vec<serde_json::Value>,
    /// Macros in a newer format than this build reads, as the file held them. They are never read,
    /// listed or run; a save writes them back unchanged, so the newer build gets them back whole.
    /// Shared between snapshots, as nothing changes them.
    #[serde(skip)]
    pub macros_unread: Arc<Vec<serde_json::Value>>,
    /// The language and fonts the document gives text of each script by default (an
    /// OpenDocument file's default cell style). Empty until a reader for a format that states
    /// them fills them.
    #[serde(default, skip_serializing_if = "TextDefaults::is_empty")]
    pub text_defaults: TextDefaults,
    /// Unmodelled file content kept for saving (package root and workbook level). Not in JSON.
    #[serde(skip)]
    pub preserved: Option<Arc<crate::preserved::Preserved>>,
    /// Cube-formula (MDX) value metadata read from the file, which the sheets' `cell_mdx` refer
    /// to by record index. Shared between snapshots. Not in JSON.
    #[serde(skip)]
    pub mdx_metadata: Option<Arc<crate::preserved::MdxMetadata>>,
    /// Chart sheets of the file it was read from, in tab order, for printing only (they are not
    /// in `sheets`; their parts are in `preserved`). Shared between snapshots. Not in JSON.
    #[serde(skip)]
    pub chart_sheets: Arc<Vec<crate::ChartSheetPrint>>,
    /// Excel 4.0 macro sheets of the file it was read from, in tab order, for printing only (they
    /// are not in `sheets`; their parts are in `preserved`). Shared between snapshots. Not in JSON.
    #[serde(skip)]
    pub macro_sheets: Arc<Vec<crate::MacroSheetPrint>>,
    /// Detached dialog sheets for printing only; original parts stay in `preserved`.
    #[serde(skip)]
    pub dialog_sheets: Arc<Vec<crate::DialogSheetPrint>>,
    /// The folder the workbook was read from, which relative paths to linked workbooks in
    /// `preserved` are relative to. Saving into another folder rewrites them from there. Not in JSON.
    #[serde(skip)]
    pub source_dir: Option<std::path::PathBuf>,
    /// Linked workbooks' cached values, in `<externalReferences>` order (`[1]` is the first).
    /// Read from the file; the link parts themselves are kept for saving in `preserved`. Shared,
    /// as sheets are: edits and undo history clone the workbook, never this cache. Not in JSON,
    /// like the link parts: a workbook without them has no links, so a typed `[1]` is refused
    /// rather than saved into a file that has no link for it.
    #[serde(skip)]
    pub external_books: Arc<Vec<ExternalBook>>,
    /// The region whose formats this workbook is typed and shown in (Options › Region). A runtime
    /// setting of the application, not of the file: it is not saved, and the engine session sets
    /// it on every document it holds. en-US until then.
    #[serde(skip, default = "gridcraft_core::region::default_region")]
    pub region: &'static gridcraft_core::Region,
    /// The file this workbook reports as its own, which is what `CELL("filename")` returns.
    /// `None` = no file yet, which Excel reports as an empty string until the workbook has been
    /// saved once. Deliberately separate from `source_dir`: that one names the folder relative
    /// links are relative to and must keep naming it after a Save As into another folder, since
    /// the links in memory are still written for the old one. Not in JSON.
    #[serde(skip)]
    pub source_path: Option<std::path::PathBuf>,
    /// The password the file was decrypted with when it was opened, so saving it as `.xlsx` or
    /// `.xlsm` encrypts it with the same password, as Excel does. `None` for a workbook that was
    /// not encrypted, or that opened with Excel's default password. Memory only: never in JSON,
    /// session files or messages, and redacted in `Debug`.
    #[serde(skip)]
    pub open_password: Option<crate::OpenPassword>,
}

impl Default for Workbook {
    fn default() -> Self {
        Workbook::new()
    }
}

/// The write-reservation of a file (XLSX `fileSharing`): who reserved it, whether it asks to open
/// read-only, and the hash of its password to modify, never the password.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WriteReservation {
    pub user_name: String,
    pub read_only_recommended: bool,
    pub password: Option<crate::PasswordHash>,
}

/// The active sheet index of a [`Workbook`].
///
/// Every other part of a workbook value is immutable once shared (the engine keeps versions as
/// `Arc<Workbook>` and tells unsaved changes by pointer). The active sheet is the exception: it
/// is the view state of the window showing the workbook, and several windows on one workbook
/// swap their own sheet into it whenever one of them becomes the one commands act on. Keeping it
/// in an atomic lets that swap happen through the shared `Arc` without cloning the workbook.
/// Copies (undo versions, a cloned workbook) take the value at the time of the copy.
#[derive(Default, Serialize, Deserialize)]
#[serde(from = "usize", into = "usize")]
pub struct ActiveSheet(AtomicUsize);

impl ActiveSheet {
    pub fn get(&self) -> usize {
        self.0.load(Ordering::Relaxed)
    }
    pub fn set(&self, i: usize) {
        self.0.store(i, Ordering::Relaxed);
    }
}

impl From<usize> for ActiveSheet {
    fn from(i: usize) -> ActiveSheet {
        ActiveSheet(AtomicUsize::new(i))
    }
}

impl From<ActiveSheet> for usize {
    fn from(a: ActiveSheet) -> usize {
        a.get()
    }
}

impl Clone for ActiveSheet {
    fn clone(&self) -> ActiveSheet {
        ActiveSheet::from(self.get())
    }
}

impl PartialEq for ActiveSheet {
    fn eq(&self, other: &ActiveSheet) -> bool {
        self.get() == other.get()
    }
}

/// A flag of view state that can be set through a shared `Arc<Workbook>` (see [`ActiveSheet`]).
#[derive(Default)]
pub struct ViewFlag(std::sync::atomic::AtomicBool);

impl ViewFlag {
    pub fn get(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
    pub fn set(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

impl Clone for ViewFlag {
    fn clone(&self) -> ViewFlag {
        ViewFlag(std::sync::atomic::AtomicBool::new(self.get()))
    }
}

impl PartialEq for ViewFlag {
    fn eq(&self, other: &ViewFlag) -> bool {
        self.get() == other.get()
    }
}

impl std::fmt::Debug for ViewFlag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.get().fmt(f)
    }
}

impl std::fmt::Debug for ActiveSheet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.get().fmt(f)
    }
}

/// Where a reference is held, for [`Workbook::rewrite_references`].
#[derive(Clone, Copy, Debug)]
pub struct RefHost<'a> {
    /// The sheet holding it, or a defined name's scope (`None`: the workbook).
    pub sheet: Option<usize>,
    /// The name unqualified references in it are on: its sheet's (a sheet-level defined name's
    /// scope sheet, where they are read), or [`NAME_HOST`] for a workbook-level defined name
    /// (read on whichever sheet uses it).
    pub name: &'a str,
}

/// [`RefHost::name`] for a workbook-level defined name: `[` and `]` can't be in a sheet's name, so
/// no sheet's references are taken for a name's.
pub const NAME_HOST: &str = "[]";

/// Formula text with `f` applied to its references; text that isn't a formula, or that `f`
/// doesn't change, stays as it is (a leading `=` is kept). Whether it changed.
fn rewrite_with<E>(t: &mut String, f: &dyn Fn(Expr) -> Expr, parse: fn(&str) -> Result<Expr, E>) -> bool {
    let body = t.trim_start_matches('=');
    let Ok(e) = parse(body) else { return false };
    let before = gridcraft_formula::print(&e);
    let after = gridcraft_formula::print(&f(e));
    if after == before {
        return false;
    }
    *t = if t.starts_with('=') { format!("={after}") } else { after };
    true
}

fn rewrite_text(t: &mut String, f: &dyn Fn(Expr) -> Expr) -> bool {
    rewrite_with(t, f, gridcraft_formula::parse)
}

impl Workbook {
    /// Width of a digit of the Normal style's font in pixels: the unit of column widths in
    /// characters (see [`crate::digit_width`]).
    pub fn digit_width(&self) -> f64 {
        crate::digit_width(&self.styles.get(crate::StyleId::DEFAULT).font)
    }

    /// Rewrites every reference the workbook holds with `f`, given where each is held, in one
    /// place: cell formulas (keeping their array and spill kind), defined names, conditional
    /// formats and data validation (written for their range's top-left cell, so they move as
    /// a cell formula there does), chart series (a chart's source block
    /// the edit breaks is dropped; one already broken is kept), sparklines, PivotTable sources
    /// (not one that is a table's name alone, which reads the table first) and form controls'
    /// linked cells. The engine's reference-moving edits (renaming sheets and names, deleting sheets,
    /// renaming tables, inserting and deleting lines and cells, cut-moves) go through it. Not
    /// visited: table calculated-column and totals formulas, a PivotChart's link to its
    /// PivotTable, a slicer's table, and Python cells' `xl()` references (the engine rewrites
    /// the last itself, and a PivotChart's link on a sheet rename). A legacy array's own range is the
    /// caller's to move. Internal
    /// hyperlinks keep the place they name as typed, as Excel's do. A sheet nothing changes on
    /// stays shared.
    pub fn rewrite_references(&mut self, f: &dyn Fn(RefHost<'_>, Expr) -> Expr) {
        let sheet_names: Vec<String> = self.sheets.iter().map(|s| s.name.clone()).collect();
        for n in &mut self.names {
            let name = n.scope.and_then(|i| sheet_names.get(i)).map_or(NAME_HOST, String::as_str);
            let host = RefHost { sheet: n.scope, name };
            rewrite_with(&mut n.formula, &|e| f(host, e), gridcraft_formula::parse_name);
        }
        // A series name is read by the chart as a reference when it starts with `=`, names a
        // sheet (`!`) or is a defined name its sheet sees; anything else (a word, a table's
        // name, `Q1`) is a label and is left as written.
        let names: Vec<(String, Option<usize>)> = self.names.iter().map(|n| (n.name.to_lowercase(), n.scope)).collect();
        // A PivotTable source that is a table's name alone reads the table before any defined
        // name of that name (`pivot::resolve_source`), so a name's edit doesn't reach it.
        let tables: Vec<String> = self.sheets.iter().flat_map(|s| s.tables.iter().map(|t| t.name.to_lowercase())).collect();
        let table_source = |t: &str| tables.contains(&t.trim().trim_start_matches('=').trim().to_lowercase());
        let label = |t: &str, si: usize| {
            let t = t.trim();
            let defined = || names.iter().any(|(n, scope)| scope.is_none_or(|s| s == si) && *n == t.to_lowercase());
            !t.starts_with('=') && !t.contains('!') && !defined()
        };
        for (si, shared) in self.sheets.iter_mut().enumerate() {
            // Worked out on the shared sheet; a list is copied only when something in it
            // changes, and a sheet nothing changes on stays shared with undo snapshots.
            let sh: &Sheet = shared;
            let host = RefHost { sheet: Some(si), name: &sh.name };
            let f = |e: Expr| f(host, e);
            let changes = |t: &str| rewrite_with(&mut t.to_string(), &f, gridcraft_formula::parse);
            let cells: Vec<(gridcraft_core::CellRef, Formula)> = sh
                .cells
                .iter()
                .filter_map(|(c, cell)| {
                    // Trees are compared, not printed text: a formula the edit leaves alone keeps
                    // its stored text, even text that isn't canonical, and isn't printed.
                    let old = cell.formula.as_ref()?;
                    let new = old.with_expr(|e| Some(f(e.clone())).filter(|n| n != e))??;
                    Some((c, Formula { array: old.array, ..old.rewritten(new) }))
                })
                .collect();
            let cond_formats = sh.cond_formats.iter().any(|cf| cf.rule.formulas().into_iter().any(|t| changes(t))).then(|| {
                let mut v = sh.cond_formats.clone();
                v.iter_mut().flat_map(|cf| cf.rule.formulas_mut()).for_each(|t| {
                    rewrite_text(t, &f);
                });
                v
            });
            let validations = sh.validations.iter().any(|dv| dv.formulas().into_iter().any(|t| changes(t))).then(|| {
                let mut v = sh.validations.clone();
                v.iter_mut().flat_map(|dv| dv.formulas_mut()).for_each(|t| {
                    rewrite_text(t, &f);
                });
                v
            });
            // A chart's source block that no longer exists is dropped.
            // (Read from the tree: a sheet may be named `#REF!`.)
            let dead = |src: Option<&str>| {
                src.and_then(|s| gridcraft_formula::parse(s.trim_start_matches('=')).ok()).is_some_and(|e| {
                    let mut hit = false;
                    e.walk(&mut |x| hit |= matches!(x, Expr::Error(gridcraft_core::CellError::Ref)));
                    hit
                })
            };
            let charts = sh
                .charts
                .iter()
                .any(|ch| {
                    ch.source.as_deref().is_some_and(changes)
                        || ch.series.iter().any(|se| {
                            changes(&se.values)
                                || [&se.categories, &se.bubble_sizes].into_iter().flatten().any(|t| changes(t))
                                || se.name.as_deref().is_some_and(|t| !label(t, si) && changes(t))
                        })
                })
                .then(|| {
                    let mut v = sh.charts.clone();
                    for ch in &mut v {
                        for se in &mut ch.series {
                            rewrite_text(&mut se.values, &f);
                            for t in [&mut se.categories, &mut se.bubble_sizes].into_iter().flatten() {
                                rewrite_text(t, &f);
                            }
                            if let Some(t) = se.name.as_mut().filter(|t| !label(t, si)) {
                                rewrite_text(t, &f);
                            }
                        }
                        // A source this edit breaks is dropped; one already broken before it
                        // (from a file, or an earlier edit) is kept as it was.
                        let was_dead = dead(ch.source.as_deref());
                        if let Some(src) = &mut ch.source {
                            rewrite_text(src, &f);
                        }
                        if !was_dead && dead(ch.source.as_deref()) {
                            ch.source = None;
                        }
                    }
                    v
                });
            let sparklines = sh.sparklines.iter().any(|sp| changes(&sp.source)).then(|| {
                let mut v = sh.sparklines.clone();
                v.iter_mut().for_each(|sp| {
                    rewrite_text(&mut sp.source, &f);
                });
                v
            });
            let pivots = sh.pivots.iter().any(|pt| !table_source(&pt.source) && changes(&pt.source)).then(|| {
                let mut v = sh.pivots.clone();
                v.iter_mut().filter(|pt| !table_source(&pt.source)).for_each(|pt| {
                    rewrite_text(&mut pt.source, &f);
                });
                v
            });
            // A form control's linked cell.
            let controls = sh.controls.iter().any(|c| c.link.as_deref().is_some_and(changes)).then(|| {
                let mut v = sh.controls.clone();
                v.iter_mut().flat_map(|c| c.link.as_mut()).for_each(|t| {
                    rewrite_text(t, &f);
                });
                v
            });
            if cells.is_empty()
                && cond_formats.is_none()
                && validations.is_none()
                && charts.is_none()
                && sparklines.is_none()
                && pivots.is_none()
                && controls.is_none()
            {
                continue;
            }
            let sh = Arc::make_mut(shared);
            for (c, formula) in cells {
                if let Some(cell) = sh.cells.get_mut(c) {
                    cell.formula = Some(Arc::new(formula));
                }
            }
            if let Some(v) = cond_formats {
                sh.cond_formats = v;
            }
            if let Some(v) = validations {
                sh.validations = v;
            }
            if let Some(v) = charts {
                sh.charts = v;
            }
            if let Some(v) = sparklines {
                sh.sparklines = v;
            }
            if let Some(v) = pivots {
                sh.pivots = v;
            }
            if let Some(v) = controls {
                sh.controls = v;
            }
        }
    }

    /// A new workbook with one sheet, "Sheet1".
    pub fn new() -> Workbook {
        Workbook {
            sheets: vec![Arc::new(Sheet::new("Sheet1"))],
            names: vec![],
            styles: StyleTable::default(),
            theme: Theme::default(),
            date_system: DateSystem::D1900,
            calc: CalcSettings::default(),
            show_objects: ShowObjects::All,
            options: WorkbookOptions::default(),
            code_name: None,
            remove_personal_info: false,
            active_sheet: ActiveSheet::default(),
            worksheet_activated: ViewFlag::default(),
            view: WorkbookView::default(),
            props: DocProps::default(),
            protected_structure: false,
            structure_password: None,
            locks: WorkbookLocks::default(),
            write_reservation: None,
            custom_lists: vec![],
            cell_styles: vec![],
            cell_style_ids: vec![],
            phonetics: vec![],
            indexed_colors: None,
            mru_colors: vec![],
            table_styles: TableStyles::default(),
            vba_project: None,
            csv_delimiter: None,
            macros: crate::macros::Macros::default(),
            macros_read: vec![],
            macros_unread: Arc::default(),
            text_defaults: TextDefaults::default(),
            preserved: None,
            mdx_metadata: None,
            chart_sheets: Arc::default(),
            macro_sheets: Arc::default(),
            dialog_sheets: Arc::default(),
            source_dir: None,
            external_books: Arc::default(),
            region: gridcraft_core::region::default_region(),
            open_password: None,
            source_path: None,
        }
    }
    pub fn sheet(&self, i: usize) -> Option<&Sheet> {
        self.sheets.get(i).map(|s| s.as_ref())
    }
    pub fn sheet_mut(&mut self, i: usize) -> Option<&mut Sheet> {
        self.sheets.get_mut(i).map(Arc::make_mut)
    }
    pub fn sheet_index(&self, name: &str) -> Option<usize> {
        self.sheets.iter().position(|s| s.name.eq_ignore_ascii_case(name))
    }
    /// The cell a shape's text link (`xdr:sp textlink`) names, for a shape on sheet `host`: a cell
    /// or range reference, maybe on another sheet (`$A$1`, `Data!$B$2`, `'My sheet'!B2:C3`), of
    /// which only the first cell counts. `None` for anything else (a name, a formula, `#REF!`, a
    /// sheet that doesn't exist).
    pub fn text_link_cell(&self, host: usize, link: &str) -> Option<(usize, CellRef)> {
        let link = link.trim();
        let link = link.strip_prefix('=').unwrap_or(link);
        if link.is_empty() || link.contains("#REF!") {
            return None;
        }
        let (sheet, body) = gridcraft_core::addr::split_sheet(link);
        let si = match sheet {
            Some(name) => self.sheet_index(&name)?,
            None => host,
        };
        self.sheets.get(si)?;
        let first = body.split(':').next().unwrap_or(body);
        let cell = CellRef::parse(first)?;
        // The rest must be a range the first cell starts (`A1:B2`), not other text.
        RangeRef::parse(body)?;
        Some((si, cell))
    }
    /// The index of the sheet the workbook's window shows (the file's active tab).
    pub fn active_sheet(&self) -> usize {
        self.active_sheet.get()
    }
    /// Changes the active sheet in place, also through a shared `Arc<Workbook>`: it is view state,
    /// so switching sheets or windows neither copies the workbook nor makes it a new version.
    pub fn set_active_sheet(&self, i: usize) {
        self.active_sheet.set(i);
    }
    pub fn active(&self) -> Option<&Sheet> {
        self.sheet(self.active_sheet())
    }
    /// The nearest visible sheet strictly beyond `from` in the direction `dir` (+1 after, -1
    /// before), skipping hidden and very hidden sheets.
    pub fn next_visible_sheet(&self, from: usize, dir: isize) -> Option<usize> {
        let mut i = from;
        while let Some(next) = i.checked_add_signed(dir) {
            let sheet = self.sheets.get(next)?;
            if sheet.visibility == crate::Visibility::Visible {
                return Some(next);
            }
            i = next;
        }
        None
    }
    /// The sheet to show in place of sheet `i`: `i` itself if it is visible, else the nearest
    /// visible sheet after it, else the nearest before it. Past the last sheet: the first
    /// visible sheet. `None` when no sheet is visible.
    pub fn visible_sheet_from(&self, i: usize) -> Option<usize> {
        match self.sheets.get(i) {
            Some(sh) if sh.visibility == crate::Visibility::Visible => Some(i),
            Some(_) => self.next_visible_sheet(i, 1).or_else(|| self.next_visible_sheet(i, -1)),
            None => self.sheets.iter().position(|sh| sh.visibility == crate::Visibility::Visible),
        }
    }
    /// A fresh sheet name `SheetN` not in use.
    pub fn next_sheet_name(&self) -> String {
        (1..).map(|n| format!("Sheet{n}")).find(|n| self.sheet_index(n).is_none()).unwrap_or_else(|| "Sheet".into())
    }
    /// Validates a sheet name like Excel: 1–31 UTF-16 units ([`MAX_SHEET_NAME_UNITS`]), none of
    /// `: \ / ? * [ ]`, not starting or ending with `'`, unique (case-insensitive) unless it is
    /// `except`'s own name.
    pub fn check_sheet_name(&self, name: &str, except: Option<usize>) -> Result<(), String> {
        if name.is_empty() {
            return Err("A sheet name can't be blank.".into());
        }
        if name.encode_utf16().count() > MAX_SHEET_NAME_UNITS {
            return Err("A sheet name can't be longer than 31 characters; most emoji count as two.".into());
        }
        if name.chars().any(|c| matches!(c, ':' | '\\' | '/' | '?' | '*' | '[' | ']')) {
            return Err("A sheet name can't contain any of these characters: : \\ / ? * [ ]".into());
        }
        if name.starts_with('\'') || name.ends_with('\'') {
            return Err("A sheet name can't begin or end with an apostrophe.".into());
        }
        if name.eq_ignore_ascii_case("History") {
            return Err("\"History\" is a reserved name.".into());
        }
        if let Some(i) = self.sheet_index(name)
            && Some(i) != except
        {
            return Err("That name is already taken. Try a different one.".into());
        }
        Ok(())
    }
    /// Finds a defined name visible from `sheet`: sheet scope first, then workbook scope.
    pub fn name(&self, name: &str, sheet: usize) -> Option<&DefinedName> {
        self.names
            .iter()
            .find(|n| n.scope == Some(sheet) && n.name.eq_ignore_ascii_case(name))
            .or_else(|| self.names.iter().find(|n| n.scope.is_none() && n.name.eq_ignore_ascii_case(name)))
    }
    /// Spells calls of LAMBDA names the way the names are defined (`Double(4)`, where the
    /// parser gives `DOUBLE(4)`: it upper-cases function names, as built-in ones are shown).
    pub fn name_call_case(&self, e: Expr) -> Expr {
        spell_calls(e, &self.lambda_names())
    }
    /// [`Workbook::name_call_case`] for every cell formula and defined name (after reading a
    /// file).
    pub fn apply_name_call_case(&mut self) {
        let lambdas = self.lambda_names();
        if lambdas.is_empty() {
            return;
        }
        for sheet in self.sheets.iter_mut() {
            let fixed: Vec<_> = sheet
                .cells
                .iter()
                .filter_map(|(c, cell)| {
                    let f = cell.formula.as_ref()?;
                    let e = f.expr()?;
                    let ne = spell_calls(e.clone(), &lambdas);
                    (ne != e).then(|| (c, Formula { array: f.array, ..f.rewritten(ne) }))
                })
                .collect();
            if fixed.is_empty() {
                continue;
            }
            let sheet = Arc::make_mut(sheet);
            for (c, f) in fixed {
                if let Some(cell) = sheet.cells.get_mut(c) {
                    cell.formula = Some(Arc::new(f));
                }
            }
        }
        for n in self.names.iter_mut() {
            if let Ok(e) = gridcraft_formula::parse_name(&n.formula) {
                let ne = spell_calls(e.clone(), &lambdas);
                if ne != e {
                    n.formula = gridcraft_formula::print(&ne);
                }
            }
        }
    }
    /// Names of the defined names holding a LAMBDA (callable like functions).
    fn lambda_names(&self) -> Vec<String> {
        let is_lambda = |f: &str| f.trim_start_matches('=').trim_start().get(..7).is_some_and(|p| p.eq_ignore_ascii_case("LAMBDA("));
        self.names.iter().filter(|n| is_lambda(&n.formula)).map(|n| n.name.clone()).collect()
    }
    /// Table by name across sheets: (sheet index, table index).
    pub fn table(&self, name: &str) -> Option<(usize, usize)> {
        for (si, s) in self.sheets.iter().enumerate() {
            if let Some(ti) = s.tables.iter().position(|t| t.name.eq_ignore_ascii_case(name)) {
                return Some((si, ti));
            }
        }
        None
    }
    /// Rebuilds the cached layout of every equation whose source changed (or was never laid
    /// out, as after loading a file). One call lays out at most [`MAX_EQUATION_LAYOUT_BYTES`] of
    /// source: one equation can take a tenth of a second to lay out, so a file with thousands of
    /// them would otherwise hold the app for minutes. Equations past the budget get an error
    /// instead (they show their source; editing one lays it out).
    pub fn refresh_equations(&mut self) {
        let stale = |s: &crate::Shape| s.kind == crate::ShapeKind::Equation && s.math.get(&s.text).is_none();
        let mut budget = MAX_EQUATION_LAYOUT_BYTES;
        // Only sheets with a stale equation are copied (sheets are shared with undo snapshots).
        for sh in self.sheets.iter_mut().filter(|sh| sh.shapes.iter().any(stale)) {
            for s in Arc::make_mut(sh).shapes.iter_mut().filter(|s| stale(s)) {
                // A source over the length cap never gets here: the cache answers for it without
                // a lookup. An empty source still costs a call.
                let cost = s.text.len().max(1);
                if cost > budget {
                    s.math.refuse(&s.text, EQUATION_BUDGET_MESSAGE);
                    continue;
                }
                budget -= cost;
                s.math.refresh(&s.text);
            }
        }
    }

    /// A free id for a new chart, picture, shape, table, slicer or form control: one more than the largest in
    /// use, or, when that is `u32::MAX` (a file can carry any id), the lowest free one.
    pub fn next_object_id(&self) -> u32 {
        self.free_object_ids(1).first().copied().unwrap_or(u32::MAX)
    }

    /// `count` distinct ids no object in the workbook uses, sorted: the ones above the largest id
    /// in use while they last, then the lowest free ones. Fewer come back only when the id space
    /// is exhausted.
    pub fn free_object_ids(&self, count: usize) -> Vec<u32> {
        let mut used: Vec<u32> = self
            .sheets
            .iter()
            .flat_map(|s| {
                s.charts
                    .iter()
                    .map(|o| o.id)
                    .chain(s.images.iter().map(|o| o.id))
                    .chain(s.shapes.iter().map(|o| o.id))
                    .chain(s.tables.iter().map(|o| o.id))
                    .chain(s.slicers.iter().map(|o| o.id))
                    .chain(s.controls.iter().map(|o| o.id))
            })
            .collect();
        used.sort_unstable();
        used.dedup();
        let max = used.last().copied().unwrap_or(0);
        let mut out = Vec::with_capacity(count.min(1 << 16));
        let mut next = max.checked_add(1);
        while out.len() < count
            && let Some(id) = next
        {
            out.push(id);
            next = id.checked_add(1);
        }
        // Past the top: the gaps below the largest id, from 1 (0 is never an object's id).
        let mut taken = used.iter().copied().peekable();
        let mut id = 1u32;
        while out.len() < count && id < max {
            while taken.next_if(|&t| t < id).is_some() {}
            if taken.peek() == Some(&id) {
                taken.next();
            } else {
                out.push(id);
            }
            id += 1;
        }
        out.sort_unstable();
        out
    }
}

/// Calls of the names in `lambdas` spelled as the names are.
fn spell_calls(e: Expr, lambdas: &[String]) -> Expr {
    if lambdas.is_empty() {
        return e;
    }
    e.map(&mut |x| match x {
        Expr::Call(n, args) => match lambdas.iter().find(|l| l.eq_ignore_ascii_case(&n)) {
            Some(l) => Expr::Call(l.clone(), args),
            None => Expr::Call(n, args),
        },
        other => other,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visible_sheet_lookups_skip_hidden_sheets() {
        let mut wb = Workbook::new();
        wb.sheets = "VHXV"
            .chars()
            .enumerate()
            .map(|(i, k)| {
                let mut sh = Sheet::new(format!("{k}{i}"));
                sh.visibility = match k {
                    'H' => crate::Visibility::Hidden,
                    'X' => crate::Visibility::VeryHidden,
                    _ => crate::Visibility::Visible,
                };
                Arc::new(sh)
            })
            .collect();
        assert_eq!(wb.next_visible_sheet(0, 1), Some(3));
        assert_eq!(wb.next_visible_sheet(3, -1), Some(0));
        assert_eq!(wb.next_visible_sheet(3, 1), None);
        assert_eq!(wb.next_visible_sheet(0, -1), None);
        assert_eq!(wb.visible_sheet_from(0), Some(0));
        assert_eq!(wb.visible_sheet_from(1), Some(3), "after it first");
        Arc::make_mut(&mut wb.sheets[3]).visibility = crate::Visibility::Hidden;
        assert_eq!(wb.visible_sheet_from(2), Some(0), "else before it");
        assert_eq!(wb.visible_sheet_from(9), Some(0), "out of range: the first visible sheet");
    }

    #[test]
    fn workbook_locks_are_additive_in_json() -> Result<(), Box<dyn std::error::Error>> {
        let mut wb = Workbook::new();
        assert!(wb.locks.is_default());
        wb.locks = WorkbookLocks {
            lock_structure: Some(false),
            lock_windows: Some(true),
            lock_revision: Some(false),
            workbook_password: Some(crate::PasswordHash::Legacy(0xCBEB)),
            revisions_password: Some(crate::PasswordHash::Legacy(0x1234)),
        };
        let json = serde_json::to_string(&wb)?;
        assert_eq!(serde_json::from_str::<Workbook>(&json)?.locks, wb.locks);
        // JSON written before the field existed still loads.
        let mut value: serde_json::Value = serde_json::from_str(&json)?;
        value.as_object_mut().ok_or("none")?.remove("locks");
        assert!(serde_json::from_value::<Workbook>(value)?.locks.is_default());
        Ok(())
    }

    #[test]
    fn phonetics_are_additive_in_json() -> Result<(), Box<dyn std::error::Error>> {
        let mut wb = Workbook::new();
        assert!(wb.phonetics.is_empty(), "new workbooks have no phonetic data");
        wb.phonetics.push(PhoneticString {
            text: "東".into(),
            runs: vec![PhoneticRun { start: 0, end: 1, text: "ヒガシ".into() }],
            props: Some(PhoneticProps { font_id: 3, kind: Some("Hiragana".into()), alignment: None }),
        });
        let json = serde_json::to_string(&wb)?;
        assert_eq!(serde_json::from_str::<Workbook>(&json)?.phonetics, wb.phonetics);
        // JSON written before the field existed still loads.
        let mut value: serde_json::Value = serde_json::from_str(&json)?;
        value.as_object_mut().ok_or("none")?.remove("phonetics");
        assert!(serde_json::from_value::<Workbook>(value)?.phonetics.is_empty());
        Ok(())
    }

    /// A rewrite copies only the sheets it changes: the others stay shared (with undo snapshots).
    #[test]
    fn rewrite_references_leaves_untouched_sheets_shared() -> Result<(), Box<dyn std::error::Error>> {
        let mut wb = Workbook::new();
        let mut other = Sheet::new("Other");
        other.set_cell(gridcraft_core::CellRef::new(0, 0), crate::Cell::formula(Formula::new("Sheet1!A1+1")));
        wb.sheets.push(Arc::new(other));
        let mut third = Sheet::new("Third");
        third.set_cell(gridcraft_core::CellRef::new(0, 0), crate::Cell::formula(Formula::new("A1+1")));
        // A rule that doesn't name the sheet leaves its sheet shared; one that does is rewritten.
        third.validations.push(crate::Validation { f1: "=A1>0".into(), ..Default::default() });
        wb.sheets.push(Arc::new(third));
        let mut fourth = Sheet::new("Fourth");
        fourth.validations.push(crate::Validation { f1: "=Sheet1!A1>0".into(), ..Default::default() });
        wb.sheets.push(Arc::new(fourth));
        let snapshot = wb.clone();
        wb.rewrite_references(&|_, e| gridcraft_formula::adjust::rename_sheet(e, "Sheet1", "Data"));
        let shared = |i: usize| -> Result<bool, Box<dyn std::error::Error>> {
            Ok(Arc::ptr_eq(wb.sheets.get(i).ok_or("sheet")?, snapshot.sheets.get(i).ok_or("sheet")?))
        };
        assert!(shared(0)?, "nothing on Sheet1 names it");
        assert!(!shared(1)?, "Other's formula names Sheet1");
        assert!(shared(2)?, "Third's formula and rule are unqualified");
        assert!(!shared(3)?, "Fourth's rule names Sheet1");
        assert_eq!(wb.sheets.get(3).and_then(|s| s.validations.first()).map(|v| v.f1.as_str()), Some("=Data!A1>0"));
        let f = wb.sheets.get(1).and_then(|s| s.cell(gridcraft_core::CellRef::new(0, 0))).and_then(|c| c.formula.clone()).ok_or("formula")?;
        assert_eq!(f.text, "Data!A1+1");
        Ok(())
    }

    #[test]
    fn text_defaults_round_trip_in_json_and_are_skipped_when_empty() -> Result<(), Box<dyn std::error::Error>> {
        let mut wb = Workbook::new();
        assert!(wb.text_defaults.is_empty(), "new workbooks state no text defaults");
        // A workbook without them serialises exactly as before the field existed.
        let json = serde_json::to_string(&wb)?;
        let value: serde_json::Value = serde_json::from_str(&json)?;
        assert!(value.get("text_defaults").is_none(), "empty text defaults are not written");
        // JSON written before the field existed still loads, with empty defaults.
        assert!(serde_json::from_str::<Workbook>(&json)?.text_defaults.is_empty());

        wb.text_defaults = TextDefaults {
            western: ScriptDefault {
                language: Some("sr".into()),
                script: Some("Latn".into()),
                country: Some("RS".into()),
                rfc_language_tag: Some("sr-Latn-RS".into()),
                font: None,
            },
            asian: ScriptDefault {
                language: Some("ja".into()),
                country: Some("JP".into()),
                font: Some("Noto Sans CJK JP".into()),
                ..Default::default()
            },
            complex: ScriptDefault { font: Some("Noto Naskh Arabic".into()), ..Default::default() },
        };
        assert!(!wb.text_defaults.is_empty());
        let json = serde_json::to_string(&wb)?;
        assert_eq!(serde_json::from_str::<Workbook>(&json)?.text_defaults, wb.text_defaults);
        // Unstated parts stay out of the JSON.
        let value: serde_json::Value = serde_json::from_str(&json)?;
        let td = value.get("text_defaults").ok_or("text_defaults written")?;
        assert!(td["western"].get("font").is_none());
        assert!(td["complex"].get("language").is_none());
        assert!(td["asian"].get("script").is_none() && td["asian"].get("rfc_language_tag").is_none());
        assert_eq!(td["western"]["script"], "Latn");
        assert_eq!(td["western"]["rfc_language_tag"], "sr-Latn-RS");
        // A script that states only a script code or only a language tag is not empty.
        assert!(!ScriptDefault { script: Some("Latn".into()), ..Default::default() }.is_empty());
        assert!(!ScriptDefault { rfc_language_tag: Some("ca-ES-valencia".into()), ..Default::default() }.is_empty());

        // Only one script stated: the others are skipped and load back empty.
        wb.text_defaults =
            TextDefaults { asian: ScriptDefault { font: Some("Noto Serif CJK SC".into()), ..Default::default() }, ..Default::default() };
        let json = serde_json::to_string(&wb)?;
        let value: serde_json::Value = serde_json::from_str(&json)?;
        let td = value.get("text_defaults").ok_or("text_defaults written")?;
        assert!(td.get("western").is_none() && td.get("complex").is_none());
        assert_eq!(serde_json::from_str::<Workbook>(&json)?.text_defaults, wb.text_defaults);
        Ok(())
    }

    #[test]
    fn sheet_names() {
        let wb = Workbook::new();
        assert_eq!(wb.next_sheet_name(), "Sheet2");
        assert!(wb.check_sheet_name("sheet1", None).is_err());
        assert!(wb.check_sheet_name("sheet1", Some(0)).is_ok());
        assert!(wb.check_sheet_name("a/b", None).is_err());
        assert!(wb.check_sheet_name(&"x".repeat(32), None).is_err());
        assert!(wb.check_sheet_name("Budget 2026", None).is_ok());
    }

    #[test]
    fn object_ids_never_overflow_or_repeat() {
        let mut wb = Workbook::new();
        let image = |id| crate::Image {
            macro_name: None,
            crop: [0.0; 4],
            camera: None,
            locks: None,
            hidden: false,
            no_print: false,
            hyperlink: None,
            name: None,
            id,
            anchor: Default::default(),
            data: Default::default(),
            mime: String::new(),
            alt: String::new(),
            blip_ext: vec![],
            border: None,
            link: None,
        };
        assert_eq!(wb.next_object_id(), 1);
        if let Some(sh) = wb.sheet_mut(0) {
            sh.images.push(image(7));
        }
        assert_eq!(wb.next_object_id(), 8);
        if let Some(sh) = wb.sheet_mut(0) {
            sh.controls.push(crate::FormControl { id: 12, ..Default::default() });
        }
        assert_eq!(wb.next_object_id(), 13, "form controls take ids from the same sequence");
        if let Some(sh) = wb.sheet_mut(0) {
            sh.images.push(image(u32::MAX));
        }
        // An id read from a file at the maximum: the lowest free id, not the maximum again.
        assert_eq!(wb.next_object_id(), 1);
        if let Some(sh) = wb.sheet_mut(0) {
            sh.images.push(image(1));
            sh.images.push(image(3));
        }
        assert_eq!(wb.next_object_id(), 2);
        assert_eq!(wb.free_object_ids(4), vec![2, 4, 5, 6], "the gaps, skipping 1, 3 and 7");
        let mut wb = Workbook::new();
        if let Some(sh) = wb.sheet_mut(0) {
            sh.images.push(image(u32::MAX - 1));
        }
        assert_eq!(wb.free_object_ids(3), vec![1, 2, u32::MAX], "the top first, then from 1");
    }

    /// A form control's id is in use like any object's: the free ids skip it, also when it is the
    /// largest id a file could carry.
    #[test]
    fn free_object_ids_skip_a_form_controls_id() {
        let mut wb = Workbook::new();
        if let Some(sh) = wb.sheet_mut(0) {
            sh.controls.push(crate::FormControl { id: 3, ..Default::default() });
            sh.controls.push(crate::FormControl { id: u32::MAX, ..Default::default() });
        }
        assert_eq!(wb.free_object_ids(4), vec![1, 2, 4, 5], "3 and the largest id are taken");
        assert_eq!(wb.next_object_id(), 1);
    }

    /// A file can use the largest id and the one below it: nothing is free above them, so the free
    /// ids are the lowest unused ones from 1 (0 is never an object's id), and a large request is
    /// served in time linear in the count and the ids in use.
    #[test]
    fn free_object_ids_come_from_below_when_nothing_is_free_above() {
        let mut wb = Workbook::new();
        let image = |id| crate::Image {
            macro_name: None,
            crop: [0.0; 4],
            camera: None,
            locks: None,
            hidden: false,
            no_print: false,
            hyperlink: None,
            name: None,
            id,
            anchor: Default::default(),
            data: Default::default(),
            mime: String::new(),
            alt: String::new(),
            blip_ext: vec![],
            border: None,
            link: None,
        };
        if let Some(sh) = wb.sheet_mut(0) {
            sh.images.push(image(u32::MAX));
            sh.images.push(image(u32::MAX - 1));
            sh.images.push(image(0));
        }
        assert_eq!(wb.free_object_ids(3), vec![1, 2, 3]);
        assert_eq!(wb.next_object_id(), 1);
        // The 100,000 lowest free ids: distinct, ascending, none of them in use.
        let many = wb.free_object_ids(100_000);
        assert_eq!(many.len(), 100_000);
        assert!(many.windows(2).all(|w| w[0] < w[1]), "ascending without repeats");
        assert!(!many.contains(&0) && !many.contains(&(u32::MAX - 1)) && !many.contains(&u32::MAX));
        assert_eq!(wb.free_object_ids(0), Vec::<u32>::new());
    }
}
