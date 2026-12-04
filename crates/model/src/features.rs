//! Sheet features beyond cells: tables, conditional formatting, data validation, comments,
//! hyperlinks, charts, images, autofilter, print settings.

use gridcraft_core::{CellRef, RangeRef};
use serde::{Deserialize, Serialize};

use crate::style::{Color, Style};

mod ignored_errors;
mod pivot;
mod preset_geometry;
mod print;
mod scenarios;
mod table_sort;

pub use ignored_errors::{IgnoredError, IgnoredErrorRules};
pub use pivot::{
    PIVOT_INDEXER, PivotArea, PivotAreaField, PivotAreaItem, PivotAreaReference, PivotCalcField, PivotConditionalFormat, PivotDataCell,
    PivotDateGroup, PivotField, PivotFilter, PivotFormat, PivotFunc, PivotIndexer, PivotItemRef, PivotLayout, PivotLookup, PivotScopeItem,
    PivotShowAs, PivotSort, PivotTable, PivotValue, pivot_key,
};
pub use preset_geometry::preset_paths;
pub use print::{
    ChartSheetPrint, DialogSheetPrint, EditRange, HfPage, LineInfo, MacroSheetPrint, Orientation, PageOrder, PrintComments, PrintErrors, PrintOutput,
    PrintSettings, SheetProtection, password_hash,
};
pub use scenarios::{ScenarioDef, ScenarioInputCell, Scenarios};
pub use table_sort::{MAX_CUSTOM_LIST_CHARS, MAX_SORT_CONDITIONS, SortBy, SortCondition, TableSort};

// ---------------------------------------------------------------- tables

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TotalsFn {
    #[default]
    None,
    Average,
    Count,
    CountNums,
    Max,
    Min,
    Sum,
    StdDev,
    Var,
    Custom,
}

impl TotalsFn {
    /// SUBTOTAL function number.
    pub fn subtotal_code(&self) -> Option<u32> {
        Some(match self {
            TotalsFn::Average => 101,
            TotalsFn::Count => 103,
            TotalsFn::CountNums => 102,
            TotalsFn::Max => 104,
            TotalsFn::Min => 105,
            TotalsFn::Sum => 109,
            TotalsFn::StdDev => 107,
            TotalsFn::Var => 110,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TableColumn {
    pub name: String,
    pub totals: TotalsFn,
    /// Totals row label (first column) or custom formula.
    pub totals_label: Option<String>,
    /// Calculated column formula.
    pub formula: Option<String>,
    /// `uniqueName`: the name XML maps know the column by.
    #[serde(default)]
    pub unique_name: Option<String>,
    /// `queryTableFieldId`: the field of the table's query table this column shows. It moves with
    /// the column; inserted columns have none.
    #[serde(default)]
    pub query_field_id: Option<u32>,
    /// Binding to an element of an XML map. It moves with the column and goes when the column is
    /// deleted; inserted columns are unmapped.
    #[serde(default)]
    pub xml: Option<XmlColumnPr>,
    /// Differential formats (`headerRowDxfId`, `dataDxfId`, `totalsRowDxfId`) applied to this
    /// column's header cell, data cells and totals cell. They move with the column.
    #[serde(default)]
    pub header_row_dxf: Option<Style>,
    #[serde(default)]
    pub data_dxf: Option<Style>,
    #[serde(default)]
    pub totals_row_dxf: Option<Style>,
    /// Named cell styles (`headerRowCellStyle`, `dataCellStyle`, `totalsRowCellStyle`) of this
    /// column's header cell, data cells and totals cell, by name. They move with the column.
    #[serde(default)]
    pub header_row_cell_style: Option<String>,
    #[serde(default)]
    pub data_cell_style: Option<String>,
    #[serde(default)]
    pub totals_row_cell_style: Option<String>,
}

/// A table column's binding to an XML map (`<xmlColumnPr>`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct XmlColumnPr {
    pub map_id: u32,
    pub xpath: String,
    /// `xmlDataType` as written in the file (`string`, `boolean`, `integer`…).
    pub data_type: String,
    pub denormalized: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Table {
    pub id: u32,
    pub name: String,
    /// Whole table including header and totals rows.
    pub range: RangeRef,
    pub header_row: bool,
    pub totals_row: bool,
    pub columns: Vec<TableColumn>,
    pub style: String,
    pub banded_rows: bool,
    pub banded_cols: bool,
    pub first_col: bool,
    pub last_col: bool,
    pub filter_button: bool,
    /// Criteria of the table's AutoFilter (column offset within the table → criterion). With
    /// criteria present, hidden data rows are filtered out rather than hidden by hand, which
    /// SUBTOTAL distinguishes.
    #[serde(default)]
    pub filter: Vec<(u32, FilterCriterion)>,
    /// `tableType` when it isn't a plain worksheet table: `xml` for a table bound to an XML map.
    #[serde(default)]
    pub table_type: Option<String>,
    /// The connection (`xl/connections.xml`) an XML table is bound through.
    #[serde(default)]
    pub connection_id: Option<u32>,
    /// Differential formats of the header row, data area and totals row (`headerRowDxfId`,
    /// `dataDxfId`, `totalsRowDxfId`).
    #[serde(default)]
    pub header_row_dxf: Option<Style>,
    #[serde(default)]
    pub data_dxf: Option<Style>,
    #[serde(default)]
    pub totals_row_dxf: Option<Style>,
    /// Named cell styles of the header row, data area and totals row (`headerRowCellStyle`,
    /// `dataCellStyle`, `totalsRowCellStyle`), by name.
    #[serde(default)]
    pub header_row_cell_style: Option<String>,
    #[serde(default)]
    pub data_cell_style: Option<String>,
    #[serde(default)]
    pub totals_row_cell_style: Option<String>,
    /// Border formats of the header row, the whole table and the totals row
    /// (`headerRowBorderDxfId`, `tableBorderDxfId`, `totalsRowBorderDxfId`).
    #[serde(default)]
    pub header_row_border_dxf: Option<Style>,
    #[serde(default)]
    pub table_border_dxf: Option<Style>,
    #[serde(default)]
    pub totals_row_border_dxf: Option<Style>,
    /// Saved sort settings (`<sortState>`), kept for the round trip.
    #[serde(default)]
    pub sort: Option<TableSort>,
    /// The table's `comment` (at most 32767 characters), kept for the round trip.
    #[serde(default)]
    pub comment: Option<String>,
    /// `insertRow`, `insertRowShift` and `published` as saved; `None` when the file didn't say.
    #[serde(default)]
    pub insert_row: Option<bool>,
    #[serde(default)]
    pub insert_row_shift: Option<bool>,
    #[serde(default)]
    pub published: Option<bool>,
    /// Accessibility title (`x14:table` `altText`); XLSX saves at most 25,000 characters.
    #[serde(default)]
    pub alt_text: Option<String>,
    /// Accessibility description (`x14:table` `altTextSummary`); XLSX saves at most 50,000 characters.
    #[serde(default)]
    pub alt_text_summary: Option<String>,
    /// The XML of the table's query table part (`xl/queryTables/…`), kept as read so the table
    /// stays attached to its data connection. Never refreshed.
    #[serde(default)]
    pub query_table: Option<String>,
}

impl Table {
    pub fn data_range(&self) -> Option<RangeRef> {
        let r0 = self.range.start.row + self.header_row as u32;
        let r1 = self.range.end.row.checked_sub(self.totals_row as u32)?;
        if r1 < r0 {
            return None;
        }
        Some(RangeRef::new(CellRef::new(r0, self.range.start.col), CellRef::new(r1, self.range.end.col)))
    }
    pub fn header_range(&self) -> Option<RangeRef> {
        self.header_row.then(|| RangeRef::new(self.range.start, CellRef::new(self.range.start.row, self.range.end.col)))
    }
    pub fn totals_range(&self) -> Option<RangeRef> {
        self.totals_row.then(|| RangeRef::new(CellRef::new(self.range.end.row, self.range.start.col), self.range.end))
    }
    /// The range an AutoFilter covers: the header row through the last data row, excluding the
    /// totals row. `None` when the table has no header row (Excel then has no filter buttons).
    pub fn filter_range(&self) -> Option<RangeRef> {
        if !self.header_row {
            return None;
        }
        let end = self.range.end.row.checked_sub(self.totals_row as u32)?;
        (end >= self.range.start.row).then(|| RangeRef::new(self.range.start, CellRef::new(end, self.range.end.col)))
    }
    pub fn column_index(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|c| c.name.eq_ignore_ascii_case(name))
    }
}

// ---------------------------------------------------------------- conditional formatting

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CfOperator {
    Between,
    NotBetween,
    Equal,
    NotEqual,
    Greater,
    Less,
    GreaterOrEqual,
    LessOrEqual,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum CfValueKind {
    Min,
    Max,
    Number(f64),
    Percent(f64),
    Percentile(f64),
    Formula(String),
    /// A formula in a stop that keeps its kind: `<cfvo type="num" val="$Z$2"/>`. Excel reads such a
    /// stop as its kind with a formula for a value, so the type survives the round trip and the
    /// formula is evaluated where the threshold is needed.
    FormulaNumber(String),
    /// `<cfvo type="percent" val="$Z$1*10"/>`: the formula's result is a percent of the span.
    FormulaPercent(String),
    /// `<cfvo type="percentile" val="$Z$3"/>`: the formula's result is a percentile of the values.
    FormulaPercentile(String),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum CfRule {
    /// Cell value compared with one or two formulas.
    CellIs {
        op: CfOperator,
        a: String,
        b: Option<String>,
        style: Box<Style>,
    },
    /// Custom formula (relative to the top-left cell of the range).
    Expression {
        formula: String,
        style: Box<Style>,
    },
    ContainsText {
        text: String,
        style: Box<Style>,
    },
    NotContainsText {
        text: String,
        style: Box<Style>,
    },
    BeginsWith {
        text: String,
        style: Box<Style>,
    },
    EndsWith {
        text: String,
        style: Box<Style>,
    },
    Blanks {
        style: Box<Style>,
    },
    NoBlanks {
        style: Box<Style>,
    },
    Errors {
        style: Box<Style>,
    },
    NoErrors {
        style: Box<Style>,
    },
    Duplicate {
        style: Box<Style>,
    },
    Unique {
        style: Box<Style>,
    },
    /// Top/bottom N or N percent.
    Top10 {
        bottom: bool,
        percent: bool,
        rank: u32,
        style: Box<Style>,
    },
    AboveAverage {
        below: bool,
        equal: bool,
        std_dev: u8,
        style: Box<Style>,
    },
    /// `yesterday`, `today`, `tomorrow`, `last7Days`, `lastWeek`, `thisWeek`, `nextWeek`, `lastMonth`, `thisMonth`, `nextMonth`.
    TimePeriod {
        period: String,
        style: Box<Style>,
    },
    ColorScale {
        stops: Vec<(CfValueKind, Color)>,
    },
    DataBar {
        min: CfValueKind,
        max: CfValueKind,
        color: Color,
        gradient: bool,
        show_value: bool,
    },
    /// Icon set name (`3Arrows`, `3TrafficLights1`, `4Rating`, `5Quarters`…).
    IconSet {
        set: String,
        thresholds: Vec<CfValueKind>,
        reverse: bool,
        show_value: bool,
    },
}

impl CfRule {
    /// The formulas written for the rule's range's top-left cell (and read at each cell
    /// relative to it): a cell-value rule's values and an expression. What moving the rule
    /// re-hosts. Thresholds (colour scale, data bar, icon set) are read as written.
    pub fn relative_formulas_mut(&mut self) -> Vec<&mut String> {
        match self {
            CfRule::CellIs { a, b, .. } => std::iter::once(a).chain(b.as_mut()).collect(),
            CfRule::Expression { formula, .. } => vec![formula],
            _ => Vec::new(),
        }
    }

    /// [`CfRule::formulas_mut`], read only.
    pub fn formulas(&self) -> Vec<&String> {
        let kinds: Vec<&CfValueKind> = match self {
            CfRule::CellIs { a, b, .. } => return std::iter::once(a).chain(b.as_ref()).collect(),
            CfRule::Expression { formula, .. } => return vec![formula],
            CfRule::ColorScale { stops } => stops.iter().map(|(k, _)| k).collect(),
            CfRule::DataBar { min, max, .. } => vec![min, max],
            CfRule::IconSet { thresholds, .. } => thresholds.iter().collect(),
            _ => Vec::new(),
        };
        kinds
            .into_iter()
            .filter_map(|k| match k {
                CfValueKind::Formula(t) => Some(t),
                _ => None,
            })
            .collect()
    }

    /// All the rule's formulas, thresholds included: what an edit that moves references
    /// rewrites.
    pub fn formulas_mut(&mut self) -> Vec<&mut String> {
        let kinds: Vec<&mut CfValueKind> = match self {
            CfRule::CellIs { a, b, .. } => return std::iter::once(a).chain(b.as_mut()).collect(),
            CfRule::Expression { formula, .. } => return vec![formula],
            CfRule::ColorScale { stops } => stops.iter_mut().map(|(k, _)| k).collect(),
            CfRule::DataBar { min, max, .. } => vec![min, max],
            CfRule::IconSet { thresholds, .. } => thresholds.iter_mut().collect(),
            _ => Vec::new(),
        };
        kinds
            .into_iter()
            .filter_map(|k| match k {
                CfValueKind::Formula(t) => Some(t),
                _ => None,
            })
            .collect()
    }

    /// The differential style a matching rule applies; colour scales, data bars and icon sets have none.
    pub fn style(&self) -> Option<&Style> {
        match self {
            CfRule::CellIs { style, .. }
            | CfRule::Expression { style, .. }
            | CfRule::ContainsText { style, .. }
            | CfRule::NotContainsText { style, .. }
            | CfRule::BeginsWith { style, .. }
            | CfRule::EndsWith { style, .. }
            | CfRule::Blanks { style }
            | CfRule::NoBlanks { style }
            | CfRule::Errors { style }
            | CfRule::NoErrors { style }
            | CfRule::Duplicate { style }
            | CfRule::Unique { style }
            | CfRule::Top10 { style, .. }
            | CfRule::AboveAverage { style, .. }
            | CfRule::TimePeriod { style, .. } => Some(style),
            CfRule::ColorScale { .. } | CfRule::DataBar { .. } | CfRule::IconSet { .. } => None,
        }
    }
}

impl Validation {
    /// The validation's formulas (for its range's top-left cell).
    pub fn formulas_mut(&mut self) -> Vec<&mut String> {
        std::iter::once(&mut self.f1).chain(self.f2.as_mut()).collect()
    }

    /// [`Validation::formulas_mut`], read only.
    pub fn formulas(&self) -> Vec<&String> {
        std::iter::once(&self.f1).chain(self.f2.as_ref()).collect()
    }
}

/// Number of icons in an icon set (`3Arrows` → 3, `5Quarters` → 5), always 3 to 5.
pub fn icon_count(set: &str) -> usize {
    set.chars().next().and_then(|c| c.to_digit(10)).unwrap_or(3).clamp(3, 5) as usize
}

/// Excel's default icon-set thresholds: one per icon, the first being the lower bound,
/// then even percent steps (`0, 33, 67` for three icons).
pub fn default_icon_thresholds(set: &str) -> Vec<CfValueKind> {
    let k = icon_count(set);
    (0..k).map(|i| CfValueKind::Percent((i as f64 * 100.0 / k as f64).round())).collect()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CondFormat {
    pub ranges: Vec<RangeRef>,
    pub rule: CfRule,
    pub priority: u32,
    pub stop_if_true: bool,
    /// The rule belongs to a PivotTable (`<conditionalFormatting pivot="1">`, ECMA-376 Part 1,
    /// 18.3.1.18); the PivotTable part links to it by `priority`.
    #[serde(default)]
    pub pivot: bool,
}

// ---------------------------------------------------------------- data validation

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValidationKind {
    #[default]
    Any,
    Whole,
    Decimal,
    List,
    Date,
    Time,
    TextLength,
    Custom,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErrorStyle {
    #[default]
    Stop,
    Warning,
    Information,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Validation {
    pub ranges: Vec<RangeRef>,
    pub kind: ValidationKind,
    pub op: CfOperator,
    /// Formula 1 (list source: `"a,b,c"` literal list or `=$A$1:$A$5`).
    pub f1: String,
    pub f2: Option<String>,
    pub allow_blank: bool,
    pub in_cell_dropdown: bool,
    pub input_title: String,
    pub input_message: String,
    pub show_input: bool,
    pub error_title: String,
    pub error_message: String,
    pub error_style: ErrorStyle,
    pub show_error: bool,
    /// The choices in Excel's quoted-item form (`1,"2,3",4`), kept when a choice contains a comma
    /// (`x12ac:list`); `None` otherwise. The literal list choices then come from this, not `f1`.
    pub list_quoted: Option<String>,
}

impl Default for Validation {
    fn default() -> Self {
        Validation {
            ranges: vec![],
            kind: ValidationKind::Any,
            op: CfOperator::Between,
            f1: String::new(),
            f2: None,
            allow_blank: true,
            in_cell_dropdown: true,
            input_title: String::new(),
            input_message: String::new(),
            show_input: true,
            error_title: String::new(),
            error_message: String::new(),
            error_style: ErrorStyle::Stop,
            show_error: true,
            list_quoted: None,
        }
    }
}

// ---------------------------------------------------------------- comments, links

/// A note (classic comment) or a threaded comment.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Comment {
    pub author: String,
    pub text: String,
    /// Replies of a threaded comment (author, text).
    pub replies: Vec<(String, String)>,
    pub threaded: bool,
    pub resolved: bool,
    pub visible: bool,
    /// Threaded comments: when the thread (first entry) and each reply were written, ISO 8601 as
    /// read from the file (`dT`); empty when unknown, e.g. for comments made here.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dates: Vec<String>,
    /// Where the note's box sits and how big it is, as read from the file; `None` (a note made
    /// here, or a file without the shape) writes the default box next to the cell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note_box: Option<NoteBox>,
    /// A picture filling the note's box (VML `<v:fill o:relid>`), as read from the file; `None`
    /// writes the default plain fill.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture_fill: Option<NotePictureFill>,
    /// The note shape's VML colours, outline and placement flags, as read from the file; `None`
    /// (a note made here, or one with the default look) writes the default shape.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note_shape: Option<NoteShape>,
    /// A note's formatted text runs as read from the file (bold author line, font, size, colour),
    /// with the plain text they were derived from; `None` for a plain note or one made here.
    /// `text` stays the source of truth: the runs are only written back while it is unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note_runs: Option<NoteRuns>,
}

/// A note's formatted text (`<comment><text>` runs, ECMA-376 Part 1 §18.7.7 and §18.4.4).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NoteRuns {
    /// The note's plain text ([`Comment::text`]) as derived from these runs when they were read.
    pub text: String,
    /// The runs in order, including Excel's leading author line.
    pub runs: Vec<NoteRun>,
}

/// One formatted run of a note's text.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NoteRun {
    pub text: String,
    /// The run properties (`<rPr>` children, §18.4.7) as element name and attributes, e.g.
    /// `("sz", [("val", "9")])` or `("color", [("indexed", "81")])`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub props: Vec<(String, Vec<(String, String)>)>,
}

/// A note shape's VML appearance and placement, kept from the file so a save doesn't reset them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NoteShape {
    /// `fillcolor` as six-digit `#rrggbb`; `None` writes the default note colour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill_color: Option<String>,
    /// `strokecolor` as six-digit `#rrggbb`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke_color: Option<String>,
    /// `strokeweight` in points.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke_weight_pt: Option<f64>,
    /// `filled`: `Some(false)` when the box has no fill.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filled: Option<bool>,
    /// `stroked`: `Some(false)` when the box has no outline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroked: Option<bool>,
    /// `<x:MoveWithCells>` is present and on. Despite its name, the element means the box does
    /// *not* move with the cells under it (as for form controls); `false` writes no element.
    #[serde(default, alias = "move_with_cells")]
    pub fixed_position: bool,
    /// `<x:SizeWithCells>` is present and on: the box does *not* resize with the cells under it;
    /// `false` writes no element.
    #[serde(default, alias = "size_with_cells")]
    pub fixed_size: bool,
}

impl NoteShape {
    /// The look and placement written for a note without kept metadata.
    pub const DEFAULT: NoteShape = NoteShape {
        fill_color: None,
        stroke_color: None,
        stroke_weight_pt: None,
        filled: None,
        stroked: None,
        fixed_position: true,
        fixed_size: true,
    };
}

/// A picture used as a note box's fill, with the VML `<v:fill>` settings that go with it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NotePictureFill {
    /// Encoded picture bytes, base64 in JSON; shared so copies of the sheet don't copy them.
    #[serde(with = "crate::b64::shared")]
    pub data: std::sync::Arc<Vec<u8>>,
    /// MIME type from the picture part's name (empty when unknown: the bytes tell the format).
    pub mime: String,
    /// `<v:fill>` attributes kept as written: `o:title`, `type`, `recolor`, `color2`, `aspect`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attrs: Vec<(String, String)>,
}

/// A note box's place and size, from the note's VML shape: Excel's `<x:Anchor>` with its corners
/// stored relative to the note's cell, so the box moves with the note when rows or columns are
/// inserted or deleted, and the shape's width and height.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct NoteBox {
    /// Top-left corner: columns and rows from the note's cell (negative = left of or above it),
    /// then the pixel offset into that column and row.
    pub from: NoteCorner,
    /// Bottom-right corner, the same way.
    pub to: NoteCorner,
    /// The shape's width and height in points (the VML style's `width`/`height`), when given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size_pt: Option<(f64, f64)>,
}

/// One corner of a [`NoteBox`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteCorner {
    pub col: i64,
    pub col_px: u32,
    pub row: i64,
    pub row_px: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hyperlink {
    /// URL, `mailto:`, a file path (`Book.xlsx`, `Book.xlsx#Sheet1!A2`), or an in-workbook location
    /// like `Sheet2!A1`.
    pub target: String,
    pub tooltip: Option<String>,
    /// The target is outside this workbook (Excel's "Existing File or Web Page"): a relationship in
    /// the file, not a `location`. A bare file name can't be told from a defined name by its text.
    #[serde(default)]
    pub external: bool,
    /// The display string the file stored with the link (XLSX `<hyperlink display>`, Excel's "Text
    /// to display"), written back on save. `None` for links made or retargeted in the app.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
}

// ---------------------------------------------------------------- drawing objects

/// How a floating object is pinned to the grid when its cells move or resize. Mirrors Excel's
/// Format ▸ Size and Properties ▸ Properties, stored in the file as the anchor's `editAs`:
/// `twoCell` (absent `editAs`), `oneCell` and `absolute`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AnchorMode {
    /// Move and size with cells (Excel's default; `<xdr:twoCellAnchor>`).
    #[default]
    MoveAndSize,
    /// Move but don't size with cells (`<xdr:twoCellAnchor editAs="oneCell">` / `<xdr:oneCellAnchor>`).
    MoveOnly,
    /// Don't move or size with cells (`editAs="absolute"` / `<xdr:absoluteAnchor>`).
    Absolute,
}

/// Position of a floating object: top-left cell plus offset, size in points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Anchor {
    pub cell: CellRef,
    pub dx: f32,
    pub dy: f32,
    pub width: f32,
    pub height: f32,
    /// How the object follows its anchor cell when rows/columns move (sort, insert, delete).
    #[serde(default)]
    pub mode: AnchorMode,
    /// The far marker while its row or column is hidden, so unhiding can restore it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden_end: Option<AnchorEnd>,
}

/// Far marker (bottom-right cell and offset into it) of an object whose end cell is hidden.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnchorEnd {
    pub cell: CellRef,
    pub dx: f32,
    pub dy: f32,
}

/// A drawing frame whose content GridCraft keeps as the file has it without modelling it (a
/// SmartArt diagram): not drawn here, but its place on the sheet counts toward the printed range
/// like any other drawing object. The file's own XML is what gets saved.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiagramFrame {
    pub anchor: Anchor,
    /// Hidden in the file (`cNvPr hidden="1"`).
    pub hidden: bool,
    /// "Print object" turned off (`clientData fPrintsWithSheet="0"`).
    pub no_print: bool,
}

/// What an [`EmbeddedObject`] is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EmbeddedObjectKind {
    /// An embedded or linked OLE object (Insert > Object).
    #[default]
    Ole,
    /// An ActiveX control.
    ActiveX,
}

/// An embedded or linked OLE object, or an ActiveX control: not drawn or edited here, but its
/// place on the sheet counts toward the printed range like any other object. The file keeps the
/// object itself; this is only what printing needs to know about it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EmbeddedObject {
    pub anchor: Anchor,
    /// "Print object" (on unless the file turns it off).
    pub print: bool,
    pub kind: EmbeddedObjectKind,
    /// The object's program id (`Word.Document.12`); empty for ActiveX controls and when the file
    /// gives none.
    pub prog_id: String,
    /// The preview picture saved with the object (what Excel draws when the source program
    /// isn't running); `None` when the file has none that can be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview: Option<ObjectPreview>,
}

/// An embedded object's or ActiveX control's saved preview picture.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ObjectPreview {
    pub data: std::sync::Arc<Vec<u8>>,
    /// `image/png`, `image/jpeg`, `image/x-emf`, `image/x-wmf`, ... as for [`Image::mime`].
    pub mime: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChartKind {
    #[default]
    ColumnClustered,
    ColumnStacked,
    ColumnStacked100,
    BarClustered,
    BarStacked,
    BarStacked100,
    Line,
    LineMarkers,
    LineStacked,
    LineStacked100,
    LineStacked100Markers,
    Pie,
    Doughnut,
    /// Pie of pie (`c:ofPieChart` with `ofPieType val="pie"`): some points move to a second pie.
    PieOfPie,
    /// Bar of pie (`c:ofPieChart` with `ofPieType val="bar"`): some points move to a stacked bar.
    BarOfPie,
    Area,
    AreaStacked,
    AreaStacked100,
    Scatter,
    ScatterLines,
    Bubble,
    Radar,
    /// Radar with a marker at every data point (Excel's "Radar with Markers").
    RadarMarkers,
    /// Filled radar (`c:radarChart` with `radarStyle val="filled"`): each series is a filled polygon.
    RadarFilled,
    Histogram,
    Pareto,
    Waterfall,
    Funnel,
    Treemap,
    Sunburst,
    BoxWhisker,
    Stock,
    Combo,
    /// 3-D Surface (`c:surface3DChart`, filled).
    Surface,
    /// Wireframe 3-D Surface (`c:surface3DChart` with `c:wireframe`).
    SurfaceWireframe,
    /// Contour: a surface seen from above (`c:surfaceChart`, filled).
    Contour,
    /// Wireframe Contour (`c:surfaceChart` with `c:wireframe`).
    ContourWireframe,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LegendPos {
    None,
    #[default]
    Bottom,
    Top,
    Left,
    Right,
}

/// Quartile calculation for a box & whisker series.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuartileMethod {
    #[default]
    Exclusive,
    Inclusive,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Series {
    /// Formula text for the series name (`Sheet1!$B$1`) or a literal.
    pub name: Option<String>,
    pub categories: Option<String>,
    pub values: String,
    /// X values for scatter / bubble sizes.
    pub bubble_sizes: Option<String>,
    pub color: Option<Color>,
    /// Combo charts: this series drawn as a line on the secondary axis.
    pub secondary: bool,
    pub kind: Option<ChartKind>,
    /// Draw line segments as a smoothed (spline) curve.
    #[serde(default)]
    pub smooth: bool,
    /// Box & whisker quartiles; Excel defaults to exclusive.
    #[serde(default)]
    pub quartiles: QuartileMethod,
    /// Trendlines fitted to this series (Excel allows several per series).
    #[serde(default)]
    pub trendlines: Vec<Trendline>,
    /// Pie and doughnut: every slice pulled out from the centre by this percent of the radius
    /// (`c:explosion`, 0 = closed, at most [`Series::MAX_EXPLOSION`]).
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub explosion: u32,
    /// 3-D column/bar: this series' own bar shape (`c:ser/c:shape`): box, cylinder, cone,
    /// coneToMax, pyramid or pyramidToMax; `None` uses the group's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bar_shape: Option<String>,
    /// Error bars: at most one set per direction (Y only on column, bar, line and area series).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub error_bars: Vec<ErrorBars>,
    /// Format Data Point overrides (`c:dPt`), sorted by point index. Indexes are positions in
    /// the series data, as in Excel: they don't move when rows are inserted.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<DataPoint>,
    /// Invert if Negative (`c:invertIfNegative`): negative bars are drawn in `invert_color`, or
    /// white when the series has no fill of its own. Bar and bubble series only.
    #[serde(default)]
    pub invert_if_negative: bool,
    /// The fill for inverted negative bars (the c14 `invertSolidFillFmt` extension); `None`
    /// is white. Excel uses it only when the series has an explicit fill (`color`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invert_color: Option<Color>,
    /// Combo charts: the `c:varyColors` of the chart group this series was read from, so each
    /// group writes back its own flag; `None` follows [`Chart::vary_colors`] (first group) or the
    /// group's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_vary_colors: Option<bool>,
    /// Width in points of the series line (line, scatter and radar series); `None` = default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_width: Option<f32>,
    /// Number format of literal values (an array constant, such as a PivotChart's cached
    /// points). Values that reference cells use the cells' format instead.
    #[serde(default)]
    pub number_format: Option<String>,
    /// The categories are a multi-level block (a PivotChart's `multiLvlStrRef`): a column (or
    /// row) of cells per level, the innermost last. Only the innermost level is drawn, one
    /// label per point. The reference is kept, and XLSX saves it as a `multiLvlStrRef` with a
    /// cache of every level; a PivotChart reads that back with this flag set again.
    #[serde(default)]
    pub innermost_categories: bool,
}

/// One point's own formatting (Format Data Point, `c:dPt`). `None` fields follow the series.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DataPoint {
    /// Position of the point in the series data (0-based).
    pub index: u32,
    /// Fill: bars, slices, areas, bubbles.
    pub fill: Option<Color>,
    /// Line colour: the border of a bar or slice; for line and scatter series, the segment that
    /// ends at this point.
    pub line: Option<Color>,
    /// Marker (line, scatter and radar series).
    pub marker: Option<MarkerFormat>,
    /// Pie and doughnut: how far the slice is pulled out, in percent of the radius.
    pub explosion: Option<u32>,
    /// Overrides the series' Invert if Negative for this point.
    pub invert_if_negative: Option<bool>,
}

/// Marker shape (`c:symbol`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MarkerSymbol {
    #[default]
    Auto,
    None,
    Circle,
    Square,
    Diamond,
    Triangle,
    X,
    Star,
    Dot,
    Dash,
    Plus,
}

/// A marker's look (`c:marker`). `None` fields follow the series.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MarkerFormat {
    pub symbol: MarkerSymbol,
    /// Size in points (2..=72).
    pub size: Option<u8>,
    pub fill: Option<Color>,
    pub line: Option<Color>,
}

fn is_zero_u32(v: &u32) -> bool {
    *v == 0
}

impl Series {
    /// Largest explosion percent kept (the most Excel's Format Data Series pane accepts).
    pub const MAX_EXPLOSION: u32 = 400;

    /// Explosion percent of slice `point`: its own value if it has one, else the series value.
    /// Clamped to [`Series::MAX_EXPLOSION`].
    pub fn explosion_of(&self, point: usize) -> u32 {
        u32::try_from(point).ok().and_then(|i| self.point(i)).and_then(|p| p.explosion).unwrap_or(self.explosion).min(Self::MAX_EXPLOSION)
    }

    /// Largest explosion of any slice (clamped), for sizing the pie.
    pub fn max_explosion(&self) -> u32 {
        self.points.iter().filter_map(|p| p.explosion).chain([self.explosion]).max().unwrap_or(0).min(Self::MAX_EXPLOSION)
    }
}

/// Which axis error bars run along (`c:errDir`). On a bar chart, `Y` bars run along the
/// horizontal value axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErrorBarDirection {
    X,
    #[default]
    Y,
}

/// Which sides of the point error bars extend to (`c:errBarType`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErrorBarSides {
    #[default]
    Both,
    Plus,
    Minus,
}

/// How long error bars are (`c:errValType` with `c:val`, `c:plus`, `c:minus`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum ErrorAmount {
    /// The same amount for every point.
    Fixed(f64),
    /// This percentage of each point's value.
    Percentage(f64),
    /// This many standard deviations of the series, centred on the series mean.
    StdDev(f64),
    /// The standard error of the series.
    #[default]
    StdErr,
    /// Per-point amounts from references (`Sheet1!$C$2:$C$9`) or array constants (`{1,2}`).
    Custom { plus: Option<String>, minus: Option<String> },
}

/// A series' error bars (Add Chart Element ▸ Error Bars, Format Error Bars pane).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ErrorBars {
    pub direction: ErrorBarDirection,
    pub sides: ErrorBarSides,
    pub amount: ErrorAmount,
    /// End Style: No Cap.
    pub no_end_cap: bool,
    /// Line colour; `None` = automatic (dark grey).
    pub color: Option<Color>,
    /// Line width in points; `None` = default.
    pub width: Option<f32>,
    /// Line dash; `None` = solid.
    pub dash: Option<LineDash>,
}

/// Regression a trendline fits (`c:trendlineType`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrendlineKind {
    #[default]
    Linear,
    /// `y = c·e^(b·x)`.
    Exponential,
    /// `y = c·ln(x) + b`.
    Logarithmic,
    /// Polynomial of this order (2..=6).
    Polynomial(u8),
    /// `y = c·x^b`.
    Power,
    /// Average of this many consecutive points (2..=255).
    MovingAverage(u32),
}

/// DrawingML preset line dash (`a:prstDash`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LineDash {
    #[default]
    Solid,
    Dot,
    Dash,
    LgDash,
    DashDot,
    LgDashDot,
    LgDashDotDot,
    SysDash,
    SysDot,
    SysDashDot,
    SysDashDotDot,
}

impl LineDash {
    /// The dash's on/off runs in units of the line width (ECMA-376 Part 1 §20.1.10.48), starting
    /// with an on-run; empty for a solid line.
    pub fn pattern(self) -> &'static [f32] {
        match self {
            LineDash::Solid => &[],
            LineDash::Dot => &[1.0, 3.0],
            LineDash::Dash => &[4.0, 3.0],
            LineDash::LgDash => &[8.0, 3.0],
            LineDash::DashDot => &[4.0, 3.0, 1.0, 3.0],
            LineDash::LgDashDot => &[8.0, 3.0, 1.0, 3.0],
            LineDash::LgDashDotDot => &[8.0, 3.0, 1.0, 3.0, 1.0, 3.0],
            LineDash::SysDash => &[3.0, 1.0],
            LineDash::SysDot => &[1.0, 1.0],
            LineDash::SysDashDot => &[3.0, 1.0, 1.0, 1.0],
            LineDash::SysDashDotDot => &[3.0, 1.0, 1.0, 1.0, 1.0, 1.0],
        }
    }
}

/// Most dashes [`dash_polyline`] cuts one outline into, so a tiny dash on a huge outline cannot
/// exhaust memory; past it the rest of the outline is left undrawn.
pub const MAX_DASHES: usize = 100_000;

/// The on-runs of `pattern` (alternating on and off lengths, starting with on, in the units of
/// `pts`) along the polyline `pts`, closed back to its first point when `closed`. An empty
/// pattern, or one without a positive finite length, gives the whole polyline as one run.
pub fn dash_polyline(pts: &[[f32; 2]], closed: bool, pattern: &[f32]) -> Vec<Vec<[f32; 2]>> {
    let mut path: Vec<[f32; 2]> = pts.iter().copied().filter(|p| p[0].is_finite() && p[1].is_finite()).collect();
    if closed && let Some(&first) = path.first() {
        path.push(first);
    }
    let pattern: Vec<f32> = pattern.iter().map(|v| if v.is_finite() { v.max(0.0) } else { 0.0 }).collect();
    let period: f32 = pattern.iter().sum();
    if path.len() < 2 || pattern.is_empty() || !(period > 0.0 && period.is_finite()) {
        return if path.len() >= 2 { vec![path] } else { Vec::new() };
    }
    let mut out: Vec<Vec<[f32; 2]>> = Vec::new();
    let (mut idx, mut left) = (0usize, pattern.first().copied().unwrap_or(0.0));
    let mut cur: Vec<[f32; 2]> = Vec::new();
    let on = |i: usize| i.is_multiple_of(2);
    // Every step ends a run or a segment; the cap also stops a run that rounding never ends.
    let mut steps = 0usize;
    for w in path.windows(2) {
        let (Some(&a), Some(&b)) = (w.first(), w.get(1)) else { continue };
        let len = (b[0] - a[0]).hypot(b[1] - a[1]);
        let mut t = 0.0f32;
        while len - t > 0.0 {
            steps += 1;
            if out.len() >= MAX_DASHES || steps > MAX_DASHES.saturating_mul(8) {
                return out;
            }
            let at = |d: f32| {
                let f = if len > 0.0 { d / len } else { 0.0 };
                [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f]
            };
            if on(idx) && cur.is_empty() {
                cur.push(at(t));
            }
            let step = left.min(len - t);
            t += step;
            left -= step;
            if left <= 0.0 {
                if on(idx) {
                    cur.push(at(t));
                    if cur.len() >= 2 {
                        out.push(std::mem::take(&mut cur));
                    }
                    cur.clear();
                }
                idx = (idx + 1) % pattern.len();
                left = pattern.get(idx).copied().unwrap_or(0.0);
            } else if on(idx) {
                cur.push(b);
            }
        }
    }
    if cur.len() >= 2 {
        out.push(cur);
    }
    out
}

/// A line's end cap (`a:ln cap`, ST_LineCap, ECMA-376 Part 1 §20.1.10.31).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LineCap {
    Round,
    Square,
    Flat,
}

/// How a line's segments join (`a:round`, `a:bevel`, `a:miter`, ECMA-376 Part 1 §20.1.2.2.24).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LineJoin {
    Round,
    Bevel,
    /// A miter join with its limit (`lim`, in thousandths of a percent) when the file gave one.
    Miter(Option<i32>),
}

/// A shape's effect list (`a:effectLst`, ECMA-376 Part 1 §20.1.8.26) as far as it is kept.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ShapeEffects {
    /// `<a:effectLst/>`: no effects, whatever the shape's style would give.
    None,
    /// One outer shadow and nothing else.
    OuterShadow(OuterShadow),
}

/// An outer shadow (`a:outerShdw`, ECMA-376 Part 1 §20.1.8.45): each attribute as the file
/// stated it, `None` when it left it to the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OuterShadow {
    /// Blur radius in EMU.
    pub blur_rad: Option<i64>,
    /// Distance from the shape in EMU.
    pub dist: Option<i64>,
    /// Direction in 60000ths of a degree.
    pub dir: Option<i32>,
    /// Horizontal and vertical scale, in thousandths of a percent.
    pub sx: Option<i32>,
    pub sy: Option<i32>,
    /// Horizontal and vertical skew, in 60000ths of a degree.
    pub kx: Option<i32>,
    pub ky: Option<i32>,
    /// Alignment (ST_RectAlignment: `tl`, `t`, `tr`, `l`, `ctr`, `r`, `bl`, `b`, `br`).
    pub algn: Option<String>,
    pub rot_with_shape: Option<bool>,
    /// The colour element (with its transforms) as the file gave it.
    pub color: Option<KeptDmlColor>,
}

impl OuterShadow {
    /// How far the shadow is moved from the shape, in points: x to the right, y down the page.
    /// `dir` turns clockwise from the right (ECMA-376 Part 1 §20.1.8.45). `None` when `dist` is
    /// absent or not positive, so there is nothing to draw.
    pub fn offset_pt(&self) -> Option<(f32, f32)> {
        let dist = self.dist.filter(|d| *d > 0)? as f64 / 12_700.0;
        let dir = (f64::from(self.dir.unwrap_or(0)) / 60_000.0).to_radians();
        // A shadow further than any sheet is wide is still finite.
        let clamp = |v: f64| v.clamp(-1.0e6, 1.0e6) as f32;
        Some((clamp(dist * dir.cos()), clamp(dist * dir.sin())))
    }

    /// The shadow's colour and its opacity (0 to 1): `a:srgbClr` and `a:schemeClr` through
    /// `theme`, `a:prstClr` white or else black, `a:sysClr` its last colour or else black; the
    /// opacity is the colour's `a:alpha` child (fully opaque without one). Other transforms are
    /// not applied. `None` without a colour.
    pub fn rgba(&self, theme: &crate::style::Theme) -> Option<([u8; 3], f32)> {
        let kept = self.color.as_ref()?;
        let xml = kept.xml.as_str();
        let tag = xml.strip_prefix("<a:").and_then(|t| t.split([' ', '/', '>']).next()).unwrap_or("");
        let rgb = match tag {
            "prstClr" if xml_attr(xml, "val") == Some("white") => [255, 255, 255],
            "prstClr" => [0, 0, 0],
            "sysClr" => kept.color.resolve(theme).unwrap_or([0, 0, 0]),
            _ => kept.color.resolve(theme)?,
        };
        let alpha = match xml.find("<a:alpha ") {
            Some(at) => xml.get(at..).and_then(|t| xml_attr(t, "val")).and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(100_000.0),
            None => 100_000.0,
        };
        Some((rgb, (alpha / 100_000.0).clamp(0.0, 1.0) as f32))
    }
}

/// The value of the first `name="…"` attribute in the first element of `xml`.
fn xml_attr<'a>(xml: &'a str, name: &str) -> Option<&'a str> {
    let head = xml.split('>').next()?;
    let pat = format!(" {name}=\"");
    let rest = head.get(head.find(&pat)? + pat.len()..)?;
    rest.get(..rest.find('"')?)
}

/// A chart trendline (Add Chart Element ▸ Trendline, Format Trendline pane).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Trendline {
    pub kind: TrendlineKind,
    /// Custom name shown in the legend; `None` = automatic ("Linear (Sales)").
    pub name: Option<String>,
    /// Forecast past the last point, in x units (categories on a category axis).
    pub forward: f64,
    /// Forecast before the first point, in x units.
    pub backward: f64,
    /// Set Intercept: fixed y at x = 0 (linear, exponential, polynomial).
    pub intercept: Option<f64>,
    pub display_equation: bool,
    pub display_r_squared: bool,
    /// Line colour; `None` = the series colour.
    pub color: Option<Color>,
    /// Line width in points; `None` = default.
    pub width: Option<f32>,
    /// Line dash; `None` = default.
    pub dash: Option<LineDash>,
    /// Number format of the equation / R-squared label; `None` = General.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label_format: Option<TrendlineLabelFormat>,
}

/// Number format of a trendline's equation / R-squared label (`c:trendlineLbl/c:numFmt`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrendlineLabelFormat {
    /// Format code, e.g. `0.000` or `General`.
    pub code: String,
    /// Linked to the source data's format.
    pub source_linked: bool,
}

impl Trendline {
    /// Longest forward / backward forecast kept from a file or a command, in x units. Excel's own
    /// limit is unconfirmed; the renderer additionally bounds the forecast by the plot's slot budget.
    pub const MAX_FORECAST: f64 = 100_000.0;

    /// A forecast distance as stored: finite, not negative (NaN and infinity become 0) and at most
    /// [`Self::MAX_FORECAST`].
    pub fn clamp_forecast(v: f64) -> f64 {
        if v.is_finite() && v > 0.0 { v.min(Self::MAX_FORECAST) } else { 0.0 }
    }
}

/// Charts saved before `hole_size` existed were drawn with a 50% hole. New charts and charts read
/// from XLSX set 75 explicitly (Excel's default), so only a missing JSON field keeps the old look.
fn default_hole_size() -> u8 {
    50
}

/// Which points of a pie of pie or bar of pie go to the second plot (`c:splitType`,
/// ECMA-376 Part 1 §21.2.2.179, with `c:splitPos` and `c:custSplit`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum OfPieSplit {
    /// Excel's automatic split: the last third of the points (rounded up).
    #[default]
    Auto,
    /// The last `n` points.
    Position(f64),
    /// Points whose value is less than this.
    Value(f64),
    /// Points whose share of the total is less than this percentage.
    Percent(f64),
    /// These zero-based point indexes.
    Custom(Vec<u32>),
}

/// The second plot of a pie of pie or bar of pie (`c:ofPieChart`, §21.2.2.126).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OfPie {
    /// Gap between the pie and the second plot, as a percentage of the pie's radius (0–500).
    pub gap_width: u16,
    pub split: OfPieSplit,
    /// Size of the second plot as a percentage of the pie's (5–200).
    pub second_size: u16,
    /// Series lines from the combined slice to the second plot (`c:serLines`).
    pub series_lines: bool,
}

impl Default for OfPie {
    /// Excel's settings for a new chart and for a file that leaves them out.
    fn default() -> Self {
        Self { gap_width: 100, split: OfPieSplit::Auto, second_size: 75, series_lines: true }
    }
}

/// A chart's data table (`c:dTable`), independent of the chart legend.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChartDataTable {
    pub show_keys: bool,
    pub horizontal_border: bool,
    pub vertical_border: bool,
    pub outline: bool,
}

impl Default for ChartDataTable {
    fn default() -> Self {
        Self { show_keys: true, horizontal_border: true, vertical_border: true, outline: true }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Chart {
    /// Opaque DrawingML theme override copied with this chart; preserved without rendering.
    #[serde(default, with = "crate::b64::opt", skip_serializing_if = "Option::is_none")]
    pub theme_override: Option<std::sync::Arc<Vec<u8>>>,
    /// Hidden drawing objects stay in the workbook but are not displayed or printed.
    #[serde(default)]
    pub hidden: bool,
    /// "Print object" turned off (`xdr:clientData fPrintsWithSheet="0"`): the object still shows
    /// on screen but is left out of print, print preview and PDF export.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_print: bool,
    /// "Locked" turned off (`xdr:clientData fLocksWithSheet="0"`, Format Shape > Properties): the
    /// object can still be selected and changed on a protected sheet.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unlocked: bool,
    /// The title of the object's alternative text (`xdr:cNvPr title`); empty when it has none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub alt_title: String,
    /// Rounded chart-area corners (`c:roundedCorners`, ECMA-376 Part 1 §21.2.2.156). A chart part
    /// without the element has rounded corners in Excel; new charts are square-cornered.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub rounded_corners: bool,
    /// The chart's editing language (`c:lang`, §21.2.2.82, e.g. `de-DE`), kept on save.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    /// Alternative text (`xdr:cNvPr descr`); empty when the chart has none.
    #[serde(default)]
    pub alt: String,
    pub id: u32,
    pub kind: ChartKind,
    pub anchor: Anchor,
    pub title: Option<String>,
    pub series: Vec<Series>,
    pub legend: LegendPos,
    pub data_labels: bool,
    #[serde(default)]
    pub data_table: Option<ChartDataTable>,
    pub gridlines: bool,
    pub style: u32,
    /// Doughnut hole size as a percentage of the plot radius (Excel's 10–90 range). New charts and
    /// XLSX imports use Excel's 75; a document saved before this field existed reads as 50.
    #[serde(default = "default_hole_size")]
    pub hole_size: u8,
    /// Pie/doughnut first slice angle in degrees clockwise from 12 o'clock (0–359).
    #[serde(default)]
    pub first_slice_angle: u16,
    pub x_title: Option<String>,
    pub y_title: Option<String>,
    /// Source range when created from a selection (for Switch Row/Column).
    pub source: Option<String>,
    pub by_rows: bool,
    /// A PivotChart's PivotTable (`Sheet2!PivotTable1`): its series are rebuilt from the report
    /// whenever the PivotTable is refreshed or its layout changes.
    #[serde(default)]
    pub pivot: Option<String>,
    /// Fixed axis bounds and units (Format Axis ▸ Bounds/Units); automatic when unset.
    #[serde(default, skip_serializing_if = "ChartScale::is_auto")]
    pub scale: ChartScale,
    /// Pie of pie / bar of pie second-plot settings; `None` uses [`OfPie::default`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of_pie: Option<OfPie>,
    /// A 3-D column, bar, line, area or pie chart's settings (`c:view3D`, the `c:*3DChart` group's
    /// `gapDepth` and `shape`, series in depth); `None` for a flat chart.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view_3d: Option<Chart3d>,
    /// The chart's own print settings (`c:printSettings`, ECMA-376 Part 1 §21.2.2.149), used when the
    /// chart is printed on its own; `None` when the chart part had none (new charts).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub print_settings: Option<ChartPrintSettings>,
    /// Select Data > Hidden and Empty Cells > Show data in hidden rows and columns (`c:plotVisOnly`
    /// off, ECMA-376 Part 1 §21.2.2.143). Off (the default, as in Excel) plots visible cells only:
    /// rows hidden by hand or by a filter, and hidden columns, leave the chart.
    #[serde(default)]
    pub show_hidden_data: bool,
    /// Vary colors by point (`c:varyColors`); `None` is the default for the kind (on for pie,
    /// doughnut and of-pie charts, off otherwise). Excel draws it only for pie-like charts and for
    /// charts with a single bar, line, scatter, bubble or radar series.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vary_colors: Option<bool>,
    /// A line chart's up/down bars (`c:upDownBars`, ECMA-376 Part 1 §21.2.2.218): in each
    /// category, a bar from the first line series' value to the last one's. `None` draws none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub up_down_bars: Option<ChartUpDownBars>,
    /// Drop lines (`c:dropLines`, ECMA-376 Part 1 §21.2.2.53) of a line, area or stock chart: from
    /// each data point down to the category axis. `None` draws none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drop_lines: Option<ChartLines>,
    /// High-low lines (`c:hiLowLines`, §21.2.2.80) of a line or stock chart: in each category, a
    /// line from the highest to the lowest value of the series. `None` draws none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hi_low_lines: Option<ChartLines>,
}

/// The format of a chart's drop lines or high-low lines (`CT_ChartLines`). `None` fields are the
/// default line: thin and dark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChartLines {
    #[serde(default)]
    pub color: Option<Color>,
    /// Width in points.
    #[serde(default)]
    pub width: Option<f32>,
    #[serde(default)]
    pub dash: Option<LineDash>,
}

/// Up/down bars of a line chart (`c:upDownBars`). Up bars are drawn where the last line series is
/// higher than the first, down bars where it is lower. `None` colours are the default fills.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChartUpDownBars {
    /// Space between bars as a percentage of a bar's width (`c:gapWidth`, 0..=500, default 150).
    pub gap_width: u16,
    pub up: Option<Color>,
    pub down: Option<Color>,
    /// Fill opacity in percent (`a:alpha`); `None` is opaque.
    #[serde(default)]
    pub up_opacity: Option<u8>,
    #[serde(default)]
    pub down_opacity: Option<u8>,
    #[serde(default)]
    pub up_outline: BarOutline,
    #[serde(default)]
    pub down_outline: BarOutline,
    #[serde(default)]
    pub up_shadow: Option<InnerShadow>,
    #[serde(default)]
    pub down_shadow: Option<InnerShadow>,
}

impl Default for ChartUpDownBars {
    fn default() -> Self {
        Self {
            gap_width: 150,
            up: None,
            down: None,
            up_opacity: None,
            down_opacity: None,
            up_outline: BarOutline::Auto,
            down_outline: BarOutline::Auto,
            up_shadow: None,
            down_shadow: None,
        }
    }
}

/// The outline of a bar (`a:ln` of its shape properties).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum BarOutline {
    /// No `a:ln`: the default outline.
    #[default]
    Auto,
    /// `a:ln/a:noFill`: no outline.
    None,
    /// A line of its own; `None` parts are the default colour and width (width in points).
    Solid { color: Option<Color>, width: Option<f32> },
}

/// An inner shadow (`a:innerShdw`): lengths in points, direction in degrees clockwise from the
/// positive x axis, opacity in percent.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct InnerShadow {
    pub blur: f32,
    pub distance: f32,
    pub direction: f32,
    pub color: Color,
    pub opacity: u8,
}

/// A chart's print settings (`c:printSettings`, §21.2.2.149), kept as the file had them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChartPrintSettings {
    /// `c:headerFooter` (§21.2.2.79).
    pub header_footer: Option<ChartHeaderFooter>,
    /// `c:pageMargins` (§21.2.2.133) in inches: left, right, top, bottom, header, footer.
    pub margins: Option<[f64; 6]>,
    /// `c:pageSetup` (§21.2.2.135).
    pub page_setup: Option<ChartPageSetup>,
}

/// A chart's header and footer (`c:headerFooter`, §21.2.2.79). Each field is `None` unless the file
/// had it; texts keep their `&` formatting codes verbatim.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChartHeaderFooter {
    pub align_with_margins: Option<bool>,
    pub different_odd_even: Option<bool>,
    pub different_first: Option<bool>,
    pub odd_header: Option<String>,
    pub odd_footer: Option<String>,
    pub even_header: Option<String>,
    pub even_footer: Option<String>,
    pub first_header: Option<String>,
    pub first_footer: Option<String>,
}

/// A chart's page setup (`c:pageSetup`, §21.2.2.135). Each attribute is `None` when not written.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChartPageSetup {
    pub paper_size: Option<u32>,
    pub paper_height: Option<String>,
    pub paper_width: Option<String>,
    pub first_page_number: Option<u32>,
    /// `default`, `portrait` or `landscape` (ST_PageSetupOrientation, §21.2.3.31).
    pub orientation: Option<String>,
    pub black_and_white: Option<bool>,
    pub draft: Option<bool>,
    pub use_first_page_number: Option<bool>,
    pub horizontal_dpi: Option<i32>,
    pub vertical_dpi: Option<i32>,
    pub copies: Option<u32>,
}

/// A 3-D chart's view (`c:view3D`) and group settings. Each view value is kept exactly as the file
/// had it: `None` when the file left it out, so it stays out on save.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Chart3d {
    /// X rotation (elevation) in degrees, -90..=90 (`rotX`).
    pub rot_x: Option<i16>,
    /// Height as a percentage of the chart width, 5..=500 (`hPercent`).
    pub h_percent: Option<u16>,
    /// Y rotation in degrees, 0..=359 (`rotY`).
    pub rot_y: Option<u16>,
    /// Depth as a percentage of the chart width, 20..=2000 (`depthPercent`).
    pub depth_percent: Option<u16>,
    /// Right-angle axes (`rAngAx`).
    pub right_angle_axes: Option<bool>,
    /// Field of view in degrees, 0..=240 (`perspective`).
    pub perspective: Option<u8>,
    /// Gap between series in depth as a percentage of the column width, 0..=500 (`gapDepth`).
    pub gap_depth: Option<u16>,
    /// The bar shape (`shape`): box, cylinder, cone, coneToMax, pyramid or pyramidToMax.
    pub shape: Option<String>,
    /// The series stand one behind the other (standard grouping with a series axis).
    pub series_in_depth: bool,
}

/// One value axis's scaling: `c:scaling` (min, max, log base, orientation) and the major/minor
/// units. `None` is Excel's "Auto".
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AxisScale {
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub major_unit: Option<f64>,
    pub minor_unit: Option<f64>,
    pub log_base: Option<f64>,
    /// Values in reverse order (`orientation maxMin`).
    pub reverse: bool,
    /// Display units of a value axis (Format Axis ▸ Display units); `None` shows full values.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_units: Option<DisplayUnits>,
    /// Where this axis crosses the perpendicular axis, in that axis's units (`c:crosses` /
    /// `c:crossesAt`): a category number on a category chart's value axis, an X value on a
    /// scatter chart's Y axis, a Y value on its X axis.
    #[serde(default, skip_serializing_if = "AxisCrosses::is_auto")]
    pub crosses: AxisCrosses,
}

impl AxisScale {
    pub fn is_auto(&self) -> bool {
        *self == AxisScale::default()
    }
}

/// Where an axis crosses its perpendicular axis (ECMA-376 §21.2.2 `crosses` / `crossesAt`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum AxisCrosses {
    /// At zero (or the nearest end when zero is outside the axis), at the first category.
    #[default]
    AutoZero,
    /// At the perpendicular axis's minimum.
    Min,
    /// At the perpendicular axis's maximum.
    Max,
    /// At this value (category number) of the perpendicular axis.
    At(f64),
}

impl AxisCrosses {
    pub fn is_auto(&self) -> bool {
        *self == AxisCrosses::AutoZero
    }
}

/// A value axis's display unit (`c:builtInUnit` / `c:custUnit`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum DisplayUnit {
    Hundreds,
    Thousands,
    TenThousands,
    HundredThousands,
    Millions,
    TenMillions,
    HundredMillions,
    Billions,
    Trillions,
    Custom(f64),
}

impl DisplayUnit {
    /// Built-in units with their `ST_BuiltInUnit` names, smallest first.
    pub const BUILT_IN: [(DisplayUnit, &'static str); 9] = [
        (DisplayUnit::Hundreds, "hundreds"),
        (DisplayUnit::Thousands, "thousands"),
        (DisplayUnit::TenThousands, "tenThousands"),
        (DisplayUnit::HundredThousands, "hundredThousands"),
        (DisplayUnit::Millions, "millions"),
        (DisplayUnit::TenMillions, "tenMillions"),
        (DisplayUnit::HundredMillions, "hundredMillions"),
        (DisplayUnit::Billions, "billions"),
        (DisplayUnit::Trillions, "trillions"),
    ];

    /// What axis values are divided by; 1 for an unusable custom unit (not finite or not positive).
    pub fn factor(&self) -> f64 {
        match self {
            DisplayUnit::Hundreds => 1e2,
            DisplayUnit::Thousands => 1e3,
            DisplayUnit::TenThousands => 1e4,
            DisplayUnit::HundredThousands => 1e5,
            DisplayUnit::Millions => 1e6,
            DisplayUnit::TenMillions => 1e7,
            DisplayUnit::HundredMillions => 1e8,
            DisplayUnit::Billions => 1e9,
            DisplayUnit::Trillions => 1e12,
            DisplayUnit::Custom(f) if f.is_finite() && *f > 0.0 => *f,
            DisplayUnit::Custom(_) => 1.0,
        }
    }
}

/// A value axis's display units and whether their label is shown (`c:dispUnitsLbl`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct DisplayUnits {
    pub unit: DisplayUnit,
    #[serde(default)]
    pub show_label: bool,
}

/// The scaling of a chart's value axes: `y` is the primary value axis; `x` is the horizontal value
/// axis of a scatter or bubble chart (category axes have no bounds).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChartScale {
    #[serde(default)]
    pub x: AxisScale,
    #[serde(default)]
    pub y: AxisScale,
    /// Where a category chart's category axis crosses the value axis (a value).
    #[serde(default, skip_serializing_if = "AxisCrosses::is_auto")]
    pub cat_crosses: AxisCrosses,
    /// The primary category axis is a date axis (`c:dateAx`, ECMA-376 Part 1 §21.2.2) with these
    /// options; `None` for a text (category) axis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_axis: Option<DateAxis>,
    /// Category axis "Interval between labels" (`c:tickLblSkip`); `None` = automatic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tick_label_skip: Option<u32>,
    /// Category axis "Interval between marks" (`c:tickMarkSkip`); `None` = automatic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tick_mark_skip: Option<u32>,
    /// Category axis "Categories in reverse order" (`c:catAx`/`c:dateAx` `c:orientation val="maxMin"`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cat_reverse: bool,
}

impl ChartScale {
    pub fn is_auto(&self) -> bool {
        self.x.is_auto()
            && self.y.is_auto()
            && self.cat_crosses.is_auto()
            && self.date_axis.is_none()
            && self.tick_label_skip.is_none()
            && self.tick_mark_skip.is_none()
            && !self.cat_reverse
    }
}

/// A time unit of a date axis (ST_TimeUnit, ECMA-376 Part 1 §21.2.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeUnit {
    Days,
    Months,
    Years,
}

impl TimeUnit {
    /// The ST_TimeUnit token (`days`, `months`, `years`).
    pub fn token(self) -> &'static str {
        match self {
            TimeUnit::Days => "days",
            TimeUnit::Months => "months",
            TimeUnit::Years => "years",
        }
    }

    /// Parses an ST_TimeUnit token; anything else is `None`.
    pub fn from_token(s: &str) -> Option<TimeUnit> {
        match s.trim() {
            "days" => Some(TimeUnit::Days),
            "months" => Some(TimeUnit::Months),
            "years" => Some(TimeUnit::Years),
            _ => None,
        }
    }
}

/// A date axis's options (CT_DateAx): automatic axis type, base/major/minor time units, its major
/// and minor units (positive) and its bounds (date serials, `min` below `max`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DateAxis {
    /// `c:auto`: Excel picks the axis type from the data.
    #[serde(default)]
    pub auto: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_time_unit: Option<TimeUnit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub major_unit: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub major_time_unit: Option<TimeUnit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minor_unit: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minor_time_unit: Option<TimeUnit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    /// The file's axis ids (`c:axId` of the date axis, and of the value axis it crosses), kept on
    /// save as Excel does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub axis_ids: Option<(u32, u32)>,
}

/// A drawing object's click hyperlink (DrawingML `a:hlinkClick`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrawingHyperlink {
    /// External URL, or a workbook location prefixed with `#`.
    pub target: String,
    #[serde(default)]
    pub tooltip: Option<String>,
}

impl Chart {
    /// Whether points are coloured one by one: the explicit setting, else on for pie-like kinds.
    pub fn vary_colors_on(&self) -> bool {
        self.vary_colors.unwrap_or(Self::default_vary_colors(self.kind))
    }

    /// The varyColors a chart of `kind` gets when the file or the user sets none: on for pie,
    /// doughnut and of-pie charts, off otherwise.
    pub fn default_vary_colors(kind: ChartKind) -> bool {
        matches!(kind, ChartKind::Pie | ChartKind::Doughnut | ChartKind::PieOfPie | ChartKind::BarOfPie)
    }
}

impl Series {
    /// The point override at `index`, if any.
    pub fn point(&self, index: u32) -> Option<&DataPoint> {
        self.points.binary_search_by_key(&index, |p| p.index).ok().and_then(|i| self.points.get(i))
    }

    /// The point override at `index`, created (in index order) when missing.
    pub fn point_mut(&mut self, index: u32) -> Option<&mut DataPoint> {
        let i = self.points.partition_point(|p| p.index < index);
        if self.points.get(i).is_none_or(|p| p.index != index) {
            self.points.insert(i, DataPoint { index, ..Default::default() });
        }
        self.points.get_mut(i)
    }
}

/// Whether a series of kind `b` can be drawn in a chart of kind `a` without making it a combo:
/// the same kind, or a line or 100% stacked line with or without markers, or a scatter with or
/// without lines.
pub fn same_family(a: ChartKind, b: ChartKind) -> bool {
    use ChartKind::*;
    a == b
        || matches!(
            (a, b),
            (Line | LineMarkers, Line | LineMarkers)
                | (LineStacked100 | LineStacked100Markers, LineStacked100 | LineStacked100Markers)
                | (Scatter | ScatterLines, Scatter | ScatterLines)
        )
}

/// The kind a combo chart's series `i` with its own kind `own` is drawn as.
fn combo_series_kind(own: Option<ChartKind>, i: usize) -> ChartKind {
    match own {
        // A combination chart's bars stand upright: its categories run across.
        Some(ChartKind::BarClustered) => ChartKind::ColumnClustered,
        Some(ChartKind::BarStacked) => ChartKind::ColumnStacked,
        Some(ChartKind::BarStacked100) => ChartKind::ColumnStacked100,
        // A combination chart is drawn on category axes: its pies, doughnuts, bubbles and chartex
        // kinds (histogram, waterfall, funnel, treemap, sunburst, box & whisker) as clustered
        // columns, its scatter and radar series as lines (a markers-only scatter with markers).
        Some(
            ChartKind::Pie
            | ChartKind::Doughnut
            | ChartKind::Bubble
            | ChartKind::Histogram
            | ChartKind::Waterfall
            | ChartKind::Funnel
            | ChartKind::Treemap
            | ChartKind::Sunburst
            | ChartKind::BoxWhisker,
        ) => ChartKind::ColumnClustered,
        Some(ChartKind::Scatter) => ChartKind::LineMarkers,
        Some(ChartKind::ScatterLines | ChartKind::Radar) => ChartKind::Line,
        Some(k) if k != ChartKind::Combo => k,
        _ if i == 0 => ChartKind::ColumnClustered,
        _ => ChartKind::Line,
    }
}

/// The types whose series on one pair of axes share one grouping (clustered or stacked).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Grouped {
    Column,
    Line,
    Area,
}

fn grouped(k: ChartKind) -> Option<Grouped> {
    use ChartKind::*;
    match k {
        ColumnClustered | ColumnStacked | ColumnStacked100 => Some(Grouped::Column),
        Line | LineMarkers | LineStacked | LineStacked100 | LineStacked100Markers => Some(Grouped::Line),
        Area | AreaStacked | AreaStacked100 => Some(Grouped::Area),
        _ => None,
    }
}

/// Kind `k` drawn in the grouping of `first`, the first series of its type on its axes: columns
/// and areas take its kind; a line is stacked when it is, stacked to 100% (keeping its own
/// markers) when it is, and unstacked (keeping its own markers) when it isn't.
fn regroup(k: ChartKind, first: ChartKind) -> ChartKind {
    use ChartKind::*;
    let marked = matches!(k, LineMarkers | LineStacked100Markers);
    match (grouped(k), first) {
        (Some(Grouped::Line), LineStacked) => LineStacked,
        (Some(Grouped::Line), LineStacked100 | LineStacked100Markers) => {
            if marked {
                LineStacked100Markers
            } else {
                LineStacked100
            }
        }
        (Some(Grouped::Line), _) => {
            if marked {
                LineMarkers
            } else {
                Line
            }
        }
        _ => first,
    }
}

impl Chart {
    /// The kind series `i` is drawn as, and saved as (the one rule the renderer and every file
    /// format share).
    ///
    /// In a combo chart: the series' own kind, else a column for the first series and a line
    /// for the rest. A combo is drawn on category axes, so bars stand upright as columns; pies,
    /// doughnuts, bubbles and chartex kinds are clustered columns; scatter series are lines with
    /// markers, and scatter-with-lines and radar series plain lines. The series of one type on
    /// one pair of axes share the first one's grouping (as Excel keeps them): a stacked column
    /// after a clustered one is clustered.
    ///
    /// In any other chart: the chart's kind, or the series' own kind where it is of the same
    /// family ([`same_family`]: a line's own markers, a scatter's own lines).
    pub fn series_kind(&self, i: usize) -> ChartKind {
        let own = self.series.get(i).and_then(|s| s.kind).filter(|k| *k != ChartKind::Combo);
        match (self.kind, own) {
            (ChartKind::Combo, own) => {
                let k = combo_series_kind(own, i);
                let Some(t) = grouped(k) else { return k };
                let secondary = self.series.get(i).is_some_and(|s| s.secondary);
                let first = self.series.iter().enumerate().take(i).find_map(|(j, s)| {
                    #[cfg(any(test, feature = "test-support"))]
                    work::visit();
                    let kj = combo_series_kind(s.kind, j);
                    (s.secondary == secondary && grouped(kj) == Some(t)).then_some(kj)
                });
                first.map_or(k, |f| regroup(k, f))
            }
            (k, Some(own)) if same_family(k, own) => own,
            (k, _) => k,
        }
    }

    /// The kind every series is drawn as ([`Chart::series_kind`]), in one pass.
    pub fn series_kinds(&self) -> Vec<ChartKind> {
        if self.kind != ChartKind::Combo {
            return (0..self.series.len()).map(|i| self.series_kind(i)).collect();
        }
        let mut firsts: Vec<(Grouped, bool, ChartKind)> = Vec::new();
        self.series
            .iter()
            .enumerate()
            .map(|(i, s)| {
                #[cfg(any(test, feature = "test-support"))]
                work::visit();
                let k = combo_series_kind(s.kind, i);
                let Some(t) = grouped(k) else { return k };
                match firsts.iter().find(|(ft, sec, _)| *ft == t && *sec == s.secondary) {
                    Some((_, _, f)) => regroup(k, *f),
                    None => {
                        firsts.push((t, s.secondary, k));
                        k
                    }
                }
            })
            .collect()
    }

    /// Sets the chart's kind and each series' own kind from the kinds a file draws its series
    /// as (XLSX chart groups, ODS `chart:class`), one per series in order; `empty` is the
    /// chart's kind when it has no series. Series of one family make a chart of the first's
    /// kind, a series keeping its own kind only where it differs (a line's own markers, a
    /// scatter's own lines); series of other families make a combination chart, every series
    /// keeping its kind, except that the series of one type on one pair of axes share the first
    /// one's grouping, as [`Chart::series_kinds`] draws and every format saves them (a stacked
    /// column after a clustered one on the same axes is kept clustered; on the other axes it
    /// stays stacked). Each series' own kind is then the kind it is drawn as. Set the series'
    /// axes (`secondary`) first.
    pub fn set_drawn_kinds(&mut self, drawn: &[ChartKind], empty: ChartKind) {
        let first = drawn.first().copied().unwrap_or(empty);
        let combo = drawn.iter().any(|k| !same_family(*k, first));
        self.kind = if combo { ChartKind::Combo } else { first };
        for (s, k) in self.series.iter_mut().zip(drawn) {
            s.kind = (combo || *k != first).then_some(*k);
        }
        if combo {
            let kinds = self.series_kinds();
            for (s, k) in self.series.iter_mut().zip(kinds) {
                s.kind = Some(k);
            }
        }
    }

    /// Data tables belong to category-axis column, bar, line and area charts.
    pub fn supports_data_table(&self) -> bool {
        let eligible = |kind| {
            matches!(
                kind,
                ChartKind::ColumnClustered
                    | ChartKind::ColumnStacked
                    | ChartKind::ColumnStacked100
                    | ChartKind::BarClustered
                    | ChartKind::BarStacked
                    | ChartKind::BarStacked100
                    | ChartKind::Line
                    | ChartKind::LineMarkers
                    | ChartKind::LineStacked
                    | ChartKind::LineStacked100
                    | ChartKind::LineStacked100Markers
                    | ChartKind::Area
                    | ChartKind::AreaStacked
                    | ChartKind::AreaStacked100
            )
        };
        eligible(self.kind) || (self.kind == ChartKind::Combo && self.series_kinds().into_iter().all(eligible))
    }
}

/// Picture editing locks (`a:picLocks`, ECMA-376 Part 1 §20.1.2.2.31).
/// Each flag prohibits the named operation; omitted flags default to false.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PictureLocks {
    pub no_grp: bool,
    pub no_select: bool,
    pub no_rot: bool,
    pub no_change_aspect: bool,
    pub no_move: bool,
    pub no_resize: bool,
    pub no_edit_points: bool,
    pub no_adjust_handles: bool,
    pub no_change_arrowheads: bool,
    pub no_change_shape_type: bool,
    pub no_crop: bool,
}

/// Camera picture metadata linking a saved snapshot to its range and legacy VML shape.
/// Kept for file round-trips; GridCraft does not refresh the snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CameraTool {
    pub cell_range: String,
    pub spid: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Image {
    /// Assigned macro (`xdr:pic@macro` / `xdr:sp@macro`), verbatim; None or empty = none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub macro_name: Option<String>,
    /// Imported `a14:cameraTool` metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub camera: Option<CameraTool>,
    /// Imported picture locks. `None` uses the inserted-picture default aspect lock on save;
    /// `Some(PictureLocks::default())` explicitly leaves every lock off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locks: Option<PictureLocks>,
    /// Hidden drawing objects stay in the workbook but are not displayed or printed.
    #[serde(default)]
    pub hidden: bool,
    /// "Print object" turned off (`xdr:clientData fPrintsWithSheet="0"`): the object still shows
    /// on screen but is left out of print, print preview and PDF export.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_print: bool,
    #[serde(default)]
    pub hyperlink: Option<DrawingHyperlink>,
    /// Imported drawing object name (`xdr:cNvPr name`).
    #[serde(default)]
    pub name: Option<String>,
    pub id: u32,
    pub anchor: Anchor,
    /// Encoded bytes (PNG/JPEG), base64 in JSON. Shared, so a copy of the sheet (an undo step)
    /// doesn't copy the picture.
    #[serde(with = "crate::b64::shared")]
    pub data: std::sync::Arc<Vec<u8>>,
    pub mime: String,
    pub alt: String,
    /// The external target of a linked picture (`a:blip r:link`, ECMA-376 Part 1 20.1.8.13), a
    /// URL or file path, verbatim. `data` is empty for a picture that is only linked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// Extensions of the picture's `a:blip` GridCraft does not model (artistic effects and
    /// background removal with their HD Photo layer, the local-dpi flag), written back on save.
    /// A picture inserted in GridCraft has none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blip_ext: Vec<KeptExtension>,
    /// Picture Border (`xdr:spPr/a:ln` with a solid fill, ECMA-376 Part 1 §20.1.2.2.24). `None`
    /// is no border.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border: Option<PictureBorder>,
    /// What is cut off each side of the picture (left, top, right, bottom), as fractions of its
    /// width and height: DrawingML's `a:srcRect` (ECMA-376 Part 1 §20.1.8.55). Zero: the whole
    /// picture shows in the frame. A negative side is an outset: empty space inside the frame
    /// past that edge of the picture.
    #[serde(default, skip_serializing_if = "is_uncropped")]
    pub crop: [f32; 4],
}

fn is_uncropped(c: &[f32; 4]) -> bool {
    c.iter().all(|v| *v == 0.0)
}

/// A picture's border: a solid line around the picture's rectangle.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PictureBorder {
    /// The resolved line colour.
    pub color: Color,
    /// The colour as the file wrote it, when that is more than a plain RGB (a theme colour, colour
    /// transforms); written back while `color` is unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<KeptDmlColor>,
    /// Line width in EMU (`a:ln w`, 0..=20116800); `None` is the default 9525 EMU (0.75 pt).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width_emu: Option<i32>,
    /// Preset dash (`a:prstDash`), kept for the round trip; `None` is solid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dash: Option<LineDash>,
}

impl PictureBorder {
    /// ST_LineWidth's default when `w` is absent (0.75 pt).
    pub const DEFAULT_WIDTH_EMU: i32 = 9525;

    /// The stroke width in points.
    pub fn width_pt(&self) -> f32 {
        self.width_emu.unwrap_or(Self::DEFAULT_WIDTH_EMU) as f32 / 12_700.0
    }
}

impl Image {
    /// Whether "Lock aspect ratio" is on (`noChangeAspect`). `None` is the inserted-picture
    /// default, which saves `noChangeAspect="1"`.
    pub fn aspect_locked(&self) -> bool {
        self.locks.as_ref().is_none_or(|locks| locks.no_change_aspect)
    }

    /// Whether any side of the picture is cropped (or outset).
    pub fn is_cropped(&self) -> bool {
        !is_uncropped(&self.crop)
    }

    /// The crop kept sane: finite, each side at most 0.99 (an outset at most 10 times the
    /// picture), and at least 1 % of the picture's span left between opposite sides.
    fn crop_sides(&self) -> [f32; 4] {
        let c = self.crop.map(|v| if v.is_finite() { v.clamp(-10.0, 0.99) } else { 0.0 });
        let (l, t) = (c[0], c[1]);
        [l, t, c[2].min(0.99 - l), c[3].min(0.99 - t)]
    }

    /// The span of the picture (width, height fractions, outsets included) the frame shows:
    /// 1 for an uncropped picture, 0.5 when half of it is cut away.
    pub fn crop_span(&self) -> [f32; 2] {
        let c = self.crop_sides();
        [(1.0 - c[0] - c[2]).max(0.01), (1.0 - c[1] - c[3]).max(0.01)]
    }

    /// The part of the picture that shows, as texture coordinates (left, top) and (right, bottom)
    /// within 0..1. An outset side shows the picture up to that edge.
    pub fn visible_uv(&self) -> ([f32; 2], [f32; 2]) {
        let (uv, _) = self.crop_placement();
        ([uv[0], uv[1]], [uv[2], uv[3]])
    }

    /// Where the picture goes in its frame: `(uv, dst)`. `uv` is the part of the picture drawn
    /// (texture coordinates left, top, right, bottom in 0..1); `dst` is where in the frame it goes
    /// (fractions of the frame's width and height). The kept part of the picture is stretched over
    /// the frame, so `dst` is the whole frame unless a side is an outset, which leaves that side of
    /// the frame empty.
    pub fn crop_placement(&self) -> ([f32; 4], [f32; 4]) {
        let c = self.crop_sides();
        let [sx, sy] = self.crop_span();
        let (u0, u1) = (c[0].max(0.0), (1.0 - c[2]).min(1.0));
        let (v0, v1) = (c[1].max(0.0), (1.0 - c[3]).min(1.0));
        let dst = [(u0 - c[0]) / sx, (v0 - c[1]) / sy, (u1 - c[0]) / sx, (v1 - c[1]) / sy];
        ([u0, v0, u1, v1], dst.map(|v| v.clamp(0.0, 1.0)))
    }

    /// Where the whole picture goes for it to show cropped in `frame` (x, y, width, height): its
    /// kept part stretched over the frame (drawn clipped to the frame). The frame itself when the
    /// picture is not cropped.
    pub fn whole_picture_rect(&self, (x, y, w, h): (f32, f32, f32, f32)) -> (f32, f32, f32, f32) {
        if !self.is_cropped() {
            return (x, y, w, h);
        }
        let (uv, dst) = self.crop_placement();
        let (sw, sh) = ((uv[2] - uv[0]).max(0.01), (uv[3] - uv[1]).max(0.01));
        // The picture's part `uv` lands on the frame's part `dst`.
        let (fw, fh) = ((dst[2] - dst[0]) * w / sw, (dst[3] - dst[1]) * h / sh);
        (x + dst[0] * w - uv[0] * fw, y + dst[1] * h - uv[1] * fh, fw, fh)
    }
}

/// One file-format extension element GridCraft does not model (an `a:ext`), kept verbatim with
/// the namespace declarations it needs and the package parts its relationship ids name.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KeptExtension {
    pub xml: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<KeptExtensionPart>,
}

/// A package part a [`KeptExtension`] refers to by relationship id.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KeptExtensionPart {
    /// The relationship id the extension XML uses for it (rewritten on save).
    pub id: String,
    /// The full relationship type URI.
    pub rel_type: String,
    pub content_type: String,
    /// The part's file extension (`wdp`), without the dot.
    pub ext: String,
    /// The part's bytes, base64 in JSON, shared like [`Image::data`].
    #[serde(with = "crate::b64::shared")]
    pub data: std::sync::Arc<Vec<u8>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShapeKind {
    #[default]
    Rectangle,
    RoundedRectangle,
    Ellipse,
    Triangle,
    Line,
    Arrow,
    TextBox,
    /// An icon from GridCraft's own icon set; `Shape::text` holds the icon name.
    Icon,
    /// A freehand ink stroke; `Shape::text` holds the points as `x,y;x,y;…` relative to the
    /// anchor (sheet points), `Shape::line` the ink colour and `fill` unused.
    Ink,
    /// Decorative text (`insert.wordArt`): a transparent shape whose `Shape::text` is drawn with
    /// the large, filled/outlined/shadowed text properties of `Shape::format`.
    WordArt,
    /// An equation: `Shape::text` holds its LaTeX source, `Shape::line` its ink colour
    /// (`Color::Auto` for the sheet's text colour) and `Shape::math` its cached layout.
    Equation,
    /// A freeform: DrawingML custom geometry (`a:custGeom`, ECMA-376 Part 1 §20.1.9.8) whose
    /// outline is `Shape::geometry`'s `paths`, or an Excel 5.0/95 polygon read as one.
    Freeform,
}

/// A DrawingML preset geometry (`a:prstGeom`, ECMA-376 Part 1 §20.1.9.18).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShapeGeometry {
    /// The preset's name (`prst`, an ST_ShapeType value such as `star5` or `wedgeRectCallout`).
    pub preset: String,
    /// The adjust-value guides (`a:avLst/a:gd`): each `name` and `fmla`, in document order.
    #[serde(default)]
    pub adjust: Vec<(String, String)>,
    /// A freeform's custom geometry paths (`a:custGeom/a:pathLst`), in document order; empty for a
    /// preset, whose `preset` is then the geometry.
    #[serde(default)]
    pub paths: Vec<GeometryPath>,
}

/// One path of a custom geometry (`a:path`, ECMA-376 Part 1 §20.1.9.15): its own coordinate
/// space `w` × `h` (stretched to the shape's box) and its commands, coordinates as written.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeometryPath {
    pub w: i64,
    pub h: i64,
    /// `fill` is not `none`.
    pub fill: bool,
    /// `stroke` is not false.
    pub stroke: bool,
    /// How the fill is shaded (`fill` = `lighten`, `darken`, ...); `Norm` for a plain fill.
    #[serde(default)]
    pub shade: PathShade,
    pub commands: Vec<PathCommand>,
}

/// The shading of a path's fill (ST_PathFillMode, ECMA-376 Part 1 §20.1.10.37), apart from `none`,
/// which is [`GeometryPath::fill`] false.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PathShade {
    #[default]
    Norm,
    Lighten,
    LightenLess,
    Darken,
    DarkenLess,
}

impl PathShade {
    /// `rgb` shaded for this mode. ECMA-376 gives no factors; these are an approximation, not
    /// measured from Excel: darken ×0.60, darkenLess ×0.80, lighten 40% and lightenLess 20% of the
    /// way to white, per channel, rounded.
    pub fn apply(self, rgb: [u8; 3]) -> [u8; 3] {
        let f = |c: u8| -> u8 {
            let c = f64::from(c);
            let v = match self {
                PathShade::Norm => c,
                PathShade::Darken => c * 0.60,
                PathShade::DarkenLess => c * 0.80,
                PathShade::Lighten => c + (255.0 - c) * 0.40,
                PathShade::LightenLess => c + (255.0 - c) * 0.20,
            };
            v.round().clamp(0.0, 255.0) as u8
        };
        [f(rgb[0]), f(rgb[1]), f(rgb[2])]
    }
}

/// A custom geometry path command (`a:moveTo`, `a:lnTo`, `a:cubicBezTo`, `a:quadBezTo`, `a:arcTo`,
/// `a:close`). Angles are in 60000ths of a degree.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PathCommand {
    MoveTo(i64, i64),
    LineTo(i64, i64),
    CubicBezTo([(i64, i64); 3]),
    QuadBezTo([(i64, i64); 2]),
    ArcTo { w_r: i64, h_r: i64, st_ang: i64, sw_ang: i64 },
    Close,
}

/// An `a:arcTo`'s start and sweep as ellipse parameters, in radians, for flattening it as
/// `(cx + w_r cos t, cy + h_r sin t)`. DrawingML angles are the visual angle of the point from the
/// ellipse's centre (the presets compute them with `at2`), not the parameter; the two differ when
/// `w_r` ≠ `h_r`. The sweep keeps its direction and is at most one turn.
pub fn arc_parameters(w_r: i64, h_r: i64, st_ang: i64, sw_ang: i64) -> (f64, f64) {
    let (wr, hr) = (w_r as f64, h_r as f64);
    let st = (st_ang as f64 / 60_000.0).to_radians();
    let sw_deg = (sw_ang as f64 / 60_000.0).clamp(-360.0, 360.0);
    let param = |a: f64| (wr * a.sin()).atan2(hr * a.cos());
    let t0 = param(st);
    if sw_deg.abs() >= 360.0 || wr <= 0.0 || hr <= 0.0 {
        return (if wr > 0.0 && hr > 0.0 { t0 } else { st }, sw_deg.to_radians());
    }
    let tau = std::f64::consts::TAU;
    let mut dt = (param(st + sw_deg.to_radians()) - t0).rem_euclid(tau);
    if sw_deg < 0.0 && dt > 0.0 {
        dt -= tau;
    }
    (t0, dt)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shape {
    /// Assigned macro (`xdr:pic@macro` / `xdr:sp@macro`), verbatim; None or empty = none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub macro_name: Option<String>,
    /// Hidden drawing objects stay in the workbook but are not displayed or printed.
    #[serde(default)]
    pub hidden: bool,
    /// "Print object" turned off (`xdr:clientData fPrintsWithSheet="0"`): the object still shows
    /// on screen but is left out of print, print preview and PDF export.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_print: bool,
    /// "Locked" turned off (`xdr:clientData fLocksWithSheet="0"`, Format Shape > Properties): the
    /// object can still be selected and changed on a protected sheet.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unlocked: bool,
    /// The title of the object's alternative text (`xdr:cNvPr title`); empty when it has none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub alt_title: String,
    #[serde(default)]
    pub hyperlink: Option<DrawingHyperlink>,
    /// Imported drawing object name (`xdr:cNvPr name`).
    #[serde(default)]
    pub name: Option<String>,
    /// Alternative text (`xdr:cNvPr descr`); empty when the shape has none.
    #[serde(default)]
    pub alt: String,
    pub id: u32,
    pub kind: ShapeKind,
    /// The DrawingML preset geometry the shape was read with, when `kind` alone doesn't say it (a
    /// star, a callout, a flowchart box) or the preset carries adjust values. `kind` stays the
    /// closest kind GridCraft draws, so a shape whose preset isn't drawn yet draws as `kind`.
    #[serde(default)]
    pub geometry: Option<ShapeGeometry>,
    pub anchor: Anchor,
    pub fill: Color,
    pub line: Color,
    pub text: String,
    /// Outline visibility and text formatting (DrawingML `a:ln`, `a:bodyPr`, `a:pPr`, `a:rPr`).
    #[serde(default)]
    pub format: ShapeFormat,
    /// Mirrored left to right (DrawingML `a:xfrm flipH`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub flip_h: bool,
    /// Mirrored top to bottom (DrawingML `a:xfrm flipV`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub flip_v: bool,
    /// Degrees clockwise about the anchor rect's centre, in `[0, 360)`.
    #[serde(default)]
    pub rotation: f32,
    /// The cell the shape shows (`xdr:sp textlink`, typed as `=$A$1` in the formula bar): a cell
    /// or range reference as the file wrote it, without a leading `=`; only the first cell counts.
    /// `text` then holds that cell's displayed text, refreshed when the cell changes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_link: Option<String>,
    /// An equation's layout, rebuilt from `text` and never saved.
    #[serde(skip)]
    pub math: EquationCache,
}

/// The laid-out form of an equation's LaTeX source. It is derived data: rebuilt by
/// [`EquationCache::refresh`] whenever the source changes, never saved, and ignored when shapes
/// are compared. Painters read it and never lay equations out themselves, so nothing in a paint
/// path can reach the layout engine.
///
/// An entry answers only for the source it was built from, compared in full: a hash match alone
/// is not enough, so two sources whose hashes collide never share a layout. A source over
/// [`gridcraft_math::MAX_SOURCE_BYTES`] never lays out, so [`EquationCache::get`] answers for it
/// by its length alone, with [`gridcraft_math::SOURCE_TOO_LONG`], and an entry built from one holds
/// neither the source nor its hash: a painter asking every frame about a source of megabytes read
/// from a file does no work on it.
#[derive(Clone, Debug, Default)]
pub struct EquationCache {
    /// A hash of the source the entry was built from (a quick first check).
    key: u64,
    /// The source's length in bytes.
    len: usize,
    /// The source itself, when it is within the length cap.
    source: Option<std::sync::Arc<str>>,
    layout: Option<Result<std::sync::Arc<gridcraft_math::MathList>, gridcraft_math::MathError>>,
}

impl PartialEq for EquationCache {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

fn source_key(src: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    #[cfg(test)]
    equation_cache_tests::HASHES.with(|h| h.set(h.get() + 1));
    let mut h = std::collections::hash_map::DefaultHasher::new();
    src.hash(&mut h);
    h.finish()
}

impl EquationCache {
    /// Whether this entry was built from `src`. Over the cap the length is the match (an entry for
    /// such a source is always the same error); within it, the hash and then the source itself.
    fn holds(&self, src: &str) -> bool {
        if self.layout.is_none() || self.len != src.len() {
            return false;
        }
        if src.len() > gridcraft_math::MAX_SOURCE_BYTES {
            return self.source.is_none();
        }
        self.key == source_key(src) && self.source.as_deref() == Some(src)
    }

    /// Makes this the entry for `src`, with `layout`. A source over the cap is neither copied nor
    /// hashed.
    fn store(&mut self, src: &str, layout: Result<std::sync::Arc<gridcraft_math::MathList>, gridcraft_math::MathError>) {
        let within = src.len() <= gridcraft_math::MAX_SOURCE_BYTES;
        self.key = if within { source_key(src) } else { 0 };
        self.len = src.len();
        self.source = within.then(|| std::sync::Arc::from(src));
        self.layout = Some(layout);
    }

    /// The layout of `src`, or why it has none; `None` until [`EquationCache::refresh`] has run
    /// for this source. A source over [`gridcraft_math::MAX_SOURCE_BYTES`] is answered at once,
    /// whatever the entry holds, by its length alone.
    pub fn get(&self, src: &str) -> Option<Result<&gridcraft_math::MathList, &gridcraft_math::MathError>> {
        if src.len() > gridcraft_math::MAX_SOURCE_BYTES {
            return Some(Err(&*gridcraft_math::SOURCE_TOO_LONG));
        }
        if !self.holds(src) {
            return None;
        }
        self.layout.as_ref().map(|r| r.as_ref().map(|l| l.as_ref()))
    }

    /// Lays `src` out again unless the cache already holds its layout. True when it did.
    pub fn refresh(&mut self, src: &str) -> bool {
        if self.holds(src) {
            return false;
        }
        self.store(src, gridcraft_math::layout(src).map(std::sync::Arc::new));
        true
    }

    /// Records that `src` was not laid out, and why, without running the layout engine.
    pub fn refuse(&mut self, src: &str, message: &str) {
        self.store(src, Err(gridcraft_math::MathError { span: None, message: message.to_string() }));
    }
}

/// What a form control on the sheet is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ControlKind {
    #[default]
    Button,
    Slider,
    Spin,
    CheckBox,
    OptionButton,
    ListBox,
    DropDown,
    GroupBox,
    Label,
}

impl ControlKind {
    /// The kind's name in the window: Button, Slider, Spin Button, Check Box, Option Button, List
    /// Box, Drop-down, Group Box, Label.
    pub fn label(self) -> &'static str {
        match self {
            ControlKind::Button => "Button",
            ControlKind::Slider => "Slider",
            ControlKind::Spin => "Spin Button",
            ControlKind::CheckBox => "Check Box",
            ControlKind::OptionButton => "Option Button",
            ControlKind::ListBox => "List Box",
            ControlKind::DropDown => "Drop-down",
            ControlKind::GroupBox => "Group Box",
            ControlKind::Label => "Label",
        }
    }

    /// Whether the kind picks one item of its input range (a list box or drop-down); its value is
    /// the 1-based item (0 = none).
    pub fn is_list(self) -> bool {
        matches!(self, ControlKind::ListBox | ControlKind::DropDown)
    }

    /// Whether the kind holds a number in a range (a slider or spin button), with min, max, step
    /// and page.
    pub fn is_number(self) -> bool {
        matches!(self, ControlKind::Slider | ControlKind::Spin)
    }

    /// The largest state of a check box (2 = mixed) or option button (1 = selected); `None` for
    /// the other kinds.
    pub fn max_state(self) -> Option<u32> {
        match self {
            ControlKind::CheckBox => Some(2),
            ControlKind::OptionButton => Some(1),
            _ => None,
        }
    }
}

/// The largest value a slider or spin button takes (Excel's scroll bar limit). Values are whole
/// numbers from 0 to this.
pub const CONTROL_MAX: u32 = 30_000;

/// What a button runs when it is pressed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ControlAction {
    /// Runs a macro of the workbook on `input`, optionally sending its output to `output`.
    Macro {
        name: String,
        #[serde(default)]
        input: MacroInput,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        output: Option<String>,
    },
    /// Runs one GridCraft command with fixed parameters.
    Command {
        id: String,
        #[serde(default)]
        params: serde_json::Value,
    },
}

/// The range a button's macro runs on.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MacroInput {
    /// The selection when the button is pressed.
    #[default]
    Selection,
    /// Always this range (`B2:D9` or `Data!B2:D9`).
    Fixed(String),
}

/// How many items of a list box can be selected at once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ListSelection {
    /// One item; the linked cell holds its 1-based position.
    #[default]
    Single,
    /// Each click adds or removes an item.
    Multi,
    /// Shift extends the selection over a block of items.
    Extend,
}

/// The rows a new drop-down shows when it is open.
pub const DEFAULT_DROP_LINES: u32 = 8;

/// A form control (button, slider, spin button, check box, option button, list box, drop-down,
/// group box, label) floating over the sheet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FormControl {
    pub id: u32,
    pub kind: ControlKind,
    pub anchor: Anchor,
    /// The name shown in the Selection Pane (`Button 3`); empty means the kind and id.
    pub name: String,
    /// The caption of a button, check box, option button, group box or label.
    pub text: String,
    /// The linked cell as reference text: `$B$2` on the control's own sheet, or `Sheet2!$B$2`.
    /// Structural edits rewrite it like a formula reference.
    pub link: Option<String>,
    /// The current value of a slider or spin button (the linked cell holds it too); the state of
    /// a check box (0 unchecked, 1 checked, 2 mixed) or option button (1 selected); the 1-based
    /// selected item of a list box or drop-down (0 = none).
    pub value: u32,
    pub min: u32,
    pub max: u32,
    /// Incremental change: one arrow click or arrow key.
    pub step: u32,
    /// Page change (sliders): a click on the track, or Page Up / Page Down.
    pub page: u32,
    /// A slider lies horizontally (false: vertically).
    pub horizontal: bool,
    /// What a button runs.
    pub action: Option<ControlAction>,
    /// Printed with the sheet.
    pub print: bool,
    /// Locked when the sheet is protected.
    pub locked: bool,
    /// Drawn with 3-D shading (check boxes and option buttons).
    pub three_d: bool,
    /// The items of a list box or drop-down as reference text (`$E$1:$E$4`, `Lists!$A$1:$A$3`).
    /// Structural edits rewrite it like `link`.
    pub input_range: Option<String>,
    /// The rows a drop-down shows when it is open.
    pub drop_lines: u32,
    /// How many items of a list box can be selected.
    pub selection: ListSelection,
    /// The fill is automatic (Format Control > Colors and Lines). Files from Excel turn it off
    /// for check boxes, option buttons, buttons, labels and group boxes.
    pub auto_fill: bool,
    /// The line is automatic (Format Control > Colors and Lines).
    pub auto_line: bool,
    /// The alternative text (Format Control > Alt Text).
    pub alt_text: Option<String>,
}

impl Default for FormControl {
    fn default() -> Self {
        FormControl {
            id: 0,
            kind: ControlKind::default(),
            anchor: Anchor::default(),
            name: String::new(),
            text: String::new(),
            link: None,
            value: 0,
            min: 0,
            max: 100,
            step: 1,
            page: 10,
            horizontal: true,
            action: None,
            print: true,
            locked: true,
            three_d: true,
            input_range: None,
            drop_lines: DEFAULT_DROP_LINES,
            selection: ListSelection::Single,
            auto_fill: true,
            auto_line: true,
            alt_text: None,
        }
    }
}

impl FormControl {
    /// The name shown for the control: its own, else `Button 3`, `Slider 4`, `Spin Button 5`.
    pub fn display_name(&self) -> String {
        if self.name.trim().is_empty() { format!("{} {}", self.kind.label(), self.id) } else { self.name.clone() }
    }

    /// Checks the numbers of a slider or spin button: 0 ≤ min < max ≤ 30000, 1 ≤ step ≤ max − min,
    /// and (sliders) page ≥ step. Each rule has its own message. A check box's state is 0..=2 and
    /// an option button's 0..=1; their other numbers, and those of the other kinds, are ignored.
    pub fn check_numbers(&self) -> Result<(), String> {
        if let Some(top) = self.kind.max_state() {
            if self.value > top {
                return Err(format!("{} state must be from 0 to {top}.", self.kind.label()));
            }
            return Ok(());
        }
        if !self.kind.is_number() {
            return Ok(());
        }
        if self.max > CONTROL_MAX {
            return Err(format!("Maximum value can be at most {CONTROL_MAX}."));
        }
        if self.min > CONTROL_MAX {
            return Err(format!("Minimum value must be a whole number from 0 to {CONTROL_MAX}."));
        }
        if self.min >= self.max {
            return Err(format!("Maximum value ({}) must be greater than Minimum value ({}).", self.max, self.min));
        }
        if self.step < 1 {
            return Err("Incremental change must be at least 1.".into());
        }
        let span = self.max - self.min;
        if self.step > span {
            return Err(format!("Incremental change ({}) can be at most Maximum minus Minimum ({span}).", self.step));
        }
        if self.kind == ControlKind::Slider {
            if self.page < self.step {
                return Err(format!("Page change ({}) must be at least the incremental change ({}).", self.page, self.step));
            }
            if self.page > CONTROL_MAX {
                return Err(format!("Page change can be at most {CONTROL_MAX}."));
            }
        }
        Ok(())
    }

    /// `v` clamped to min..max and snapped to the nearest step from min (max stays reachable).
    pub fn snap(&self, v: f64) -> u32 {
        let (min, max) = (self.min.min(CONTROL_MAX), self.max.min(CONTROL_MAX).max(self.min.min(CONTROL_MAX)));
        if !v.is_finite() || v <= min as f64 {
            return min;
        }
        if v >= max as f64 {
            return max;
        }
        let step = self.step.max(1) as f64;
        let snapped = (min as f64 + ((v - min as f64) / step).round() * step).clamp(min as f64, max as f64);
        // When the step doesn't divide the range, the maximum is a stop of its own.
        if (max as f64 - v).abs() < (snapped - v).abs() { max } else { snapped as u32 }
    }
}

/// The kinds of floating object a sheet holds. Commands name an object by kind and
/// workbook-unique id (`{kind: "chart", id}`); [`ObjKind::name`] is that parameter's spelling.
/// Equations are stored as shapes ([`ShapeKind::Equation`]) but select, open and delete as their
/// own kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ObjKind {
    Chart,
    Image,
    Shape,
    Slicer,
    Equation,
    Control,
}

impl ObjKind {
    pub const ALL: [ObjKind; 6] = [ObjKind::Chart, ObjKind::Image, ObjKind::Shape, ObjKind::Slicer, ObjKind::Equation, ObjKind::Control];

    /// The name used in command parameters.
    pub fn name(self) -> &'static str {
        match self {
            ObjKind::Chart => "chart",
            ObjKind::Image => "image",
            ObjKind::Shape => "shape",
            ObjKind::Slicer => "slicer",
            ObjKind::Equation => "equation",
            ObjKind::Control => "control",
        }
    }

    /// The kind named `s` (any letter case).
    pub fn parse(s: &str) -> Option<ObjKind> {
        ObjKind::ALL.into_iter().find(|k| k.name().eq_ignore_ascii_case(s))
    }
}

/// One floating object on a sheet: its kind and its workbook-unique id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ObjRef {
    pub kind: ObjKind,
    pub id: u32,
}

impl ObjRef {
    pub fn new(kind: ObjKind, id: u32) -> ObjRef {
        ObjRef { kind, id }
    }
}

/// How a picture, chart or shape sat in the drawing part it was read from: its `xdr:cNvPr id`
/// (ECMA-376 Part 1 §20.5.2.8), its place in the part's document order (§20.5.2: later anchors
/// draw on top) and, for a chart frame, its `cNvPr name`. Saving writes the objects back in that
/// order with those ids; an object without an entry (inserted here) goes on top with a fresh id.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrawingIdentity {
    /// The object this entry describes (a chart, a picture or a shape, equations included).
    pub obj: ObjRef,
    /// The `xdr:cNvPr id` as read; 0 when the file gave none (a fresh one is written).
    #[serde(default)]
    pub cnvpr_id: u32,
    /// The stacking position: objects are written lowest first.
    #[serde(default)]
    pub z: u32,
    /// A chart frame's `cNvPr name` as read (pictures and shapes keep theirs on the object).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Horizontal alignment of a shape's text (`a:pPr algn`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShapeTextAlign {
    #[default]
    Left,
    Center,
    Right,
}

/// Vertical anchor of a shape's text in its box (`a:bodyPr anchor`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShapeTextAnchor {
    #[default]
    Top,
    Middle,
    Bottom,
}

/// How a shape's outline and text look. The text properties apply to the whole text (the first
/// paragraph's and first run's properties when a file has several).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShapeFormat {
    /// No outline (`a:ln/a:noFill`), whatever `Shape::line` says.
    pub no_line: bool,
    /// No fill (`a:noFill` in `xdr:spPr`), whatever `Shape::fill` says.
    pub no_fill: bool,
    /// Text size in points (`a:rPr sz` / 100); `None` is the default size.
    pub font_size: Option<f32>,
    pub bold: bool,
    pub italic: bool,
    /// Typeface (`a:latin typeface`); `None` is the default font.
    pub font: Option<String>,
    /// Text fill colour; `None` is the default (black in text boxes).
    pub text_color: Option<Color>,
    /// Text outline (`a:rPr/a:ln`): colour and width in points.
    pub text_outline: Option<(Color, f32)>,
    /// Text drop shadow colour (`a:rPr/a:effectLst/a:outerShdw`); `None` is no shadow.
    pub text_shadow: Option<Color>,
    /// `None`: the shape's default (left for text boxes, centred for other shapes).
    pub align: Option<ShapeTextAlign>,
    /// `None`: the shape's default (top for text boxes, middle for other shapes).
    pub anchor: Option<ShapeTextAnchor>,
    /// Paragraphs run right to left (`a:pPr rtl`).
    pub rtl: bool,
    /// Text insets in EMU (`a:bodyPr lIns`, `tIns`, `rIns`, `bIns`), each `None` when the file
    /// leaves it to the default.
    pub inset_left: Option<i32>,
    pub inset_top: Option<i32>,
    pub inset_right: Option<i32>,
    pub inset_bottom: Option<i32>,
    /// Text wrapping (`a:bodyPr wrap`); `None` writes the usual square wrapping.
    pub wrap: Option<ShapeTextWrap>,
    /// Text direction (`a:bodyPr vert`); `None` is the default (horizontal).
    pub vert: Option<ShapeTextVert>,
    /// Rotation of the text in its box (`a:bodyPr rot`), in 60000ths of a degree.
    pub text_rotation: Option<i32>,
    /// Vertical text overflow (`a:bodyPr vertOverflow`); `None` when the file leaves it out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vert_overflow: Option<ShapeTextVertOverflow>,
    /// Horizontal text overflow (`a:bodyPr horzOverflow`); `None` when the file leaves it out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub horz_overflow: Option<ShapeTextHorzOverflow>,
    /// Text stays upright when the shape is rotated (`a:bodyPr upright`).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub upright: bool,
    /// The autofit child of `a:bodyPr`; `None` when the file has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub autofit: Option<ShapeTextAutofit>,
    /// Outline width in EMU (`a:ln w`, 12700 per point); `None` is the default 0.75 pt.
    pub line_width_emu: Option<i32>,
    /// The fill's DrawingML colour as the file gave it (a theme colour, or a colour with
    /// transforms), written back while `Shape::fill` is still the colour read with it.
    pub fill_source: Option<KeptDmlColor>,
    /// The outline's DrawingML colour as the file gave it, like [`ShapeFormat::fill_source`]
    /// for `Shape::line`.
    pub line_source: Option<KeptDmlColor>,
    /// The outline's preset dash (`a:ln/a:prstDash`); `None` when the file stated none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_dash: Option<LineDash>,
    /// The outline's end cap (`a:ln cap`) as the file stated it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_cap: Option<LineCap>,
    /// The outline's join (`a:round`, `a:bevel`, `a:miter`) as the file stated it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_join: Option<LineJoin>,
    /// The shape's effect list (`xdr:spPr/a:effectLst`); `None` when the file stated none (or
    /// one this model doesn't keep).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effects: Option<ShapeEffects>,
    /// The shape's style (`xdr:style`): references into the theme's format scheme that give the
    /// fill, outline, effects and text colour the shape's own properties leave unset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<ShapeStyle>,
    /// The text body as the file gave it (several runs, paragraph properties, list styles),
    /// written back while `Shape::text` and the text format are still the ones read with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kept_text: Option<KeptShapeText>,
}

impl ShapeFormat {
    /// The kept text body's XML to write for `text`, while `text` and this format's run-level
    /// properties are still the ones read with it; `None` once either was edited.
    pub fn kept_text_xml(&self, text: &str) -> Option<&str> {
        let k = self.kept_text.as_ref()?;
        let same = k.text == text
            && k.font_size == self.font_size
            && k.bold == self.bold
            && k.italic == self.italic
            && k.font == self.font
            && k.text_color == self.text_color
            && k.text_outline == self.text_outline
            && k.align == self.align
            && k.rtl == self.rtl;
        same.then_some(k.xml.as_str())
    }
}

/// A shape's text body kept from a file (`xdr:txBody`, ECMA-376 Part 1 §20.1.2.2.40): `xml` is
/// everything after `a:bodyPr` (the `a:lstStyle` and every `a:p`), rebuilt from parsed values;
/// `text` and the run-level fields are what was read with it into `Shape::text` and
/// [`ShapeFormat`].
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeptShapeText {
    pub xml: String,
    pub text: String,
    pub font_size: Option<f32>,
    pub bold: bool,
    pub italic: bool,
    pub font: Option<String>,
    pub text_color: Option<Color>,
    pub text_outline: Option<(Color, f32)>,
    pub align: Option<ShapeTextAlign>,
    pub rtl: bool,
}

impl KeptShapeText {
    /// A kept body `xml` for `text` read with the run-level properties of `f`.
    pub fn new(xml: String, text: String, f: &ShapeFormat) -> Self {
        Self {
            xml,
            text,
            font_size: f.font_size,
            bold: f.bold,
            italic: f.italic,
            font: f.font.clone(),
            text_color: f.text_color,
            text_outline: f.text_outline,
            align: f.align,
            rtl: f.rtl,
        }
    }
}

/// A shape's style element (`xdr:style`, CT_ShapeStyle, ECMA-376 Part 1 §20.5.2.30): each
/// reference picks an entry of the theme's format scheme (§20.1.4.1.14) and the colour that
/// stands in for its placeholder colour. A reference missing from the file is `None`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShapeStyle {
    /// `a:lnRef` (§20.1.4.2.19): an entry of `lnStyleLst`, 1-based; 0 is no outline.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<ShapeStyleRef>,
    /// `a:fillRef` (§20.1.4.2.10): an entry of `fillStyleLst` (1..), or of `bgFillStyleLst`
    /// (1001..); 0 is no fill.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill: Option<ShapeStyleRef>,
    /// `a:effectRef` (§20.1.4.2.8): an entry of `effectStyleLst`; 0 is no effect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect: Option<ShapeStyleRef>,
    /// `a:fontRef` (§20.1.4.1.17): the theme font and the text colour.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font: Option<ShapeFontRef>,
    /// Whether the shape's own properties (`xdr:spPr`) state a fill (any kind, `a:noFill`
    /// included): the style's fill then doesn't show.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub own_fill: bool,
    /// Whether the shape's own outline (`a:ln`) states a fill: the style's outline colour then
    /// doesn't show.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub own_line: bool,
}

/// One style matrix reference (CT_StyleMatrixReference): the entry index and its colour.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShapeStyleRef {
    pub idx: u32,
    /// The colour child as the file gave it (`xml` empty when the reference has none), and the
    /// colour it resolves to (`Color::Auto` when it can't be drawn).
    pub color: KeptDmlColor,
    /// Whether the theme entry it picks draws anything (false for index 0, an entry the theme
    /// doesn't have, or an `a:noFill` entry).
    pub draws: bool,
    /// The entry's own colour, when it doesn't use the placeholder colour.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme_color: Option<Color>,
    /// The entry's outline width in EMU (`lnStyleLst`), when it states one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width_emu: Option<i32>,
}

impl ShapeStyleRef {
    /// The colour this reference draws, `None` when it draws nothing.
    pub fn drawn(&self) -> Option<Color> {
        if !self.draws || self.idx == 0 {
            return None;
        }
        let c = self.theme_color.unwrap_or(self.color.color);
        (c != Color::Auto).then_some(c)
    }
}

/// The theme font a style picks (ST_FontCollectionIndex).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShapeFontIdx {
    Major,
    #[default]
    Minor,
    None,
}

impl ShapeFontIdx {
    /// The `idx` attribute value.
    pub fn xml(self) -> &'static str {
        match self {
            Self::Major => "major",
            Self::Minor => "minor",
            Self::None => "none",
        }
    }

    /// The value of an `idx` attribute; `None` for anything outside the schema's list.
    pub fn from_xml(s: &str) -> Option<Self> {
        Some(match s {
            "major" => Self::Major,
            "minor" => Self::Minor,
            "none" => Self::None,
            _ => return None,
        })
    }
}

/// `a:fontRef`: the theme font and the text colour (`color` absent when the file gives none).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShapeFontRef {
    pub idx: ShapeFontIdx,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<KeptDmlColor>,
}

impl Shape {
    /// A line's start and end in a `w` x `h` box (relative to its top-left corner), after the
    /// flips: none runs top-left to bottom-right, `flip_v` bottom-left to top-right, `flip_h`
    /// top-right to bottom-left and both bottom-right to top-left. The arrowhead sits at the end.
    pub fn line_endpoints(&self, w: f32, h: f32) -> ((f32, f32), (f32, f32)) {
        match (self.flip_h, self.flip_v) {
            (false, false) => ((0.0, 0.0), (w, h)),
            (false, true) => ((0.0, h), (w, 0.0)),
            (true, false) => ((w, 0.0), (0.0, h)),
            (true, true) => ((w, h), (0.0, 0.0)),
        }
    }

    /// The rotation in degrees clockwise (0 when the shape is not turned).
    pub fn rotation_degrees(&self) -> f64 {
        if self.rotation.is_finite() { f64::from(self.rotation) } else { 0.0 }
    }

    /// Maps a point of the unturned shape whose box centre is (`cx`, `cy`) to where it is drawn:
    /// mirrored about the centre by the flips, then turned clockwise about the centre by the
    /// rotation (y grows downward), the order of ECMA-376 Part 1 §20.1.7.6.
    pub fn transform_point(&self, cx: f64, cy: f64, p: (f64, f64)) -> (f64, f64) {
        let x = if self.flip_h { 2.0 * cx - p.0 } else { p.0 };
        let y = if self.flip_v { 2.0 * cy - p.1 } else { p.1 };
        self.rotate_point(cx, cy, (x, y))
    }

    /// Turns a point clockwise about (`cx`, `cy`) by the shape's rotation only (no flips).
    pub fn rotate_point(&self, cx: f64, cy: f64, p: (f64, f64)) -> (f64, f64) {
        let deg = self.rotation_degrees();
        if deg == 0.0 || !deg.is_finite() {
            return p;
        }
        let (sin, cos) = deg.to_radians().sin_cos();
        let (dx, dy) = (p.0 - cx, p.1 - cy);
        (cx + dx * cos - dy * sin, cy + dx * sin + dy * cos)
    }

    /// The fill drawn: the shape's own fill, else its style's (`Color::Auto`: no fill).
    pub fn drawn_fill(&self) -> Color {
        if self.format.no_fill {
            return Color::Auto;
        }
        if self.fill != Color::Auto {
            return self.fill;
        }
        match &self.format.style {
            Some(st) if !st.own_fill => st.fill.as_ref().and_then(ShapeStyleRef::drawn).unwrap_or(Color::Auto),
            _ => Color::Auto,
        }
    }

    /// The style's outline, when the shape's own outline leaves it to the style.
    fn style_line(&self) -> Option<&ShapeStyleRef> {
        if self.format.no_line || self.line != Color::Auto {
            return None;
        }
        self.format.style.as_ref().filter(|st| !st.own_line).and_then(|st| st.line.as_ref())
    }

    /// Whether the shape's outline comes from its style and the style draws none, so nothing is
    /// outlined (a shape without a style keeps the application's default outline).
    pub fn style_hides_line(&self) -> bool {
        if self.format.no_line || self.line != Color::Auto {
            return false;
        }
        match &self.format.style {
            Some(st) if !st.own_line => st.line.as_ref().and_then(ShapeStyleRef::drawn).is_none(),
            _ => false,
        }
    }

    /// The outline colour drawn: the shape's own, else its style's (`Color::Auto`: the
    /// application's default, or none when [`Shape::style_hides_line`]).
    pub fn drawn_line(&self) -> Color {
        self.style_line().and_then(ShapeStyleRef::drawn).unwrap_or(self.line)
    }

    /// The outline width in EMU: the shape's own, else the style's theme entry's.
    pub fn drawn_line_width_emu(&self) -> Option<i32> {
        self.format.line_width_emu.or_else(|| self.style_line().filter(|r| r.drawn().is_some()).and_then(|r| r.width_emu))
    }

    /// The text colour drawn: the text's own, else the style's font colour.
    pub fn drawn_text_color(&self) -> Option<Color> {
        self.format.text_color.or_else(|| {
            let c = self.format.style.as_ref()?.font.as_ref()?.color.as_ref()?.color;
            (c != Color::Auto).then_some(c)
        })
    }
}

/// A DrawingML colour choice kept from a file (ECMA-376 Part 1 §20.1.2.3): `color` is the
/// resolved colour read with it, `xml` the `a:schemeClr` / `a:srgbClr` element (with its colour
/// transforms) to write back, rebuilt from parsed values.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeptDmlColor {
    pub color: Color,
    pub xml: String,
}

/// How a shape's text wraps (`a:bodyPr wrap`, ST_TextWrappingType).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShapeTextWrap {
    None,
    Square,
}

/// A shape's text direction (`a:bodyPr vert`, ST_TextVerticalType).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShapeTextVert {
    Horizontal,
    Vertical,
    Vertical270,
    WordArtVertical,
    EastAsianVertical,
    MongolianVertical,
    WordArtVerticalRtl,
}

impl ShapeTextVert {
    /// The `vert` attribute value.
    pub fn xml(self) -> &'static str {
        match self {
            Self::Horizontal => "horz",
            Self::Vertical => "vert",
            Self::Vertical270 => "vert270",
            Self::WordArtVertical => "wordArtVert",
            Self::EastAsianVertical => "eaVert",
            Self::MongolianVertical => "mongolianVert",
            Self::WordArtVerticalRtl => "wordArtVertRtl",
        }
    }

    /// The value for a `vert` attribute; `None` for anything outside the schema's list.
    pub fn from_xml(s: &str) -> Option<Self> {
        Some(match s {
            "horz" => Self::Horizontal,
            "vert" => Self::Vertical,
            "vert270" => Self::Vertical270,
            "wordArtVert" => Self::WordArtVertical,
            "eaVert" => Self::EastAsianVertical,
            "mongolianVert" => Self::MongolianVertical,
            "wordArtVertRtl" => Self::WordArtVerticalRtl,
            _ => return None,
        })
    }
}

/// How text overflows a shape's box vertically (`a:bodyPr vertOverflow`,
/// ST_TextVertOverflowType).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShapeTextVertOverflow {
    Overflow,
    Ellipsis,
    Clip,
}

impl ShapeTextVertOverflow {
    /// The `vertOverflow` attribute value.
    pub fn xml(self) -> &'static str {
        match self {
            Self::Overflow => "overflow",
            Self::Ellipsis => "ellipsis",
            Self::Clip => "clip",
        }
    }

    /// The value for a `vertOverflow` attribute; `None` for anything outside the schema's list.
    pub fn from_xml(s: &str) -> Option<Self> {
        Some(match s {
            "overflow" => Self::Overflow,
            "ellipsis" => Self::Ellipsis,
            "clip" => Self::Clip,
            _ => return None,
        })
    }
}

/// How text overflows a shape's box horizontally (`a:bodyPr horzOverflow`,
/// ST_TextHorzOverflowType).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShapeTextHorzOverflow {
    Overflow,
    Clip,
}

impl ShapeTextHorzOverflow {
    /// The `horzOverflow` attribute value.
    pub fn xml(self) -> &'static str {
        match self {
            Self::Overflow => "overflow",
            Self::Clip => "clip",
        }
    }

    /// The value for a `horzOverflow` attribute; `None` for anything outside the schema's list.
    pub fn from_xml(s: &str) -> Option<Self> {
        Some(match s {
            "overflow" => Self::Overflow,
            "clip" => Self::Clip,
            _ => return None,
        })
    }
}

/// A shape's text autofit setting (the `a:bodyPr` child `a:noAutofit`, `a:normAutofit` or
/// `a:spAutoFit`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShapeTextAutofit {
    /// Do not autofit (`a:noAutofit`).
    None,
    /// Shrink text on overflow (`a:normAutofit`): font scale and line spacing reduction in
    /// 1000ths of a percent, each `None` when the file leaves it out.
    Normal { font_scale: Option<i32>, line_reduction: Option<i32> },
    /// Resize the shape to fit its text (`a:spAutoFit`).
    Shape,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SparklineKind {
    #[default]
    Line,
    Column,
    WinLoss,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sparkline {
    pub cell: CellRef,
    pub source: String,
    pub kind: SparklineKind,
    pub color: Color,
    pub markers: bool,
    /// The settings of the sparkline group this sparkline belongs to, kept from files.
    #[serde(default)]
    pub group: SparklineGroup,
}

/// How a sparkline shows empty cells (`displayEmptyCellsAs`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SparklineEmpty {
    /// A gap: what the app's own Insert Sparkline uses.
    #[default]
    Gap,
    /// As zero: the file format's default when the attribute is absent.
    Zero,
    /// Connect the points on either side with a line.
    Span,
}

/// How a sparkline's vertical axis minimum or maximum is chosen (`minAxisType`, `maxAxisType`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SparklineAxis {
    /// Each sparkline scales on its own.
    #[default]
    Individual,
    /// All sparklines of the group share the value.
    Group,
    /// The group's manual value (`manualMin` / `manualMax`).
    Custom,
}

/// Group settings of a sparkline ([MS-XLSX] `CT_SparklineGroup`) beyond its type, series colour
/// and markers. Sparklines with the same non-zero `id` (and equal settings) were read from one
/// group and are saved as one group; `id` 0 is a sparkline in a group of its own.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SparklineGroup {
    pub id: u32,
    pub display_empty: SparklineEmpty,
    pub high: bool,
    pub low: bool,
    pub first: bool,
    pub last: bool,
    pub negative: bool,
    pub display_x_axis: bool,
    pub display_hidden: bool,
    pub right_to_left: bool,
    pub date_axis: bool,
    /// Line weight in points.
    pub line_weight: f64,
    pub min_axis: SparklineAxis,
    pub max_axis: SparklineAxis,
    pub manual_min: Option<f64>,
    pub manual_max: Option<f64>,
    /// Point colours; `None` where the file had no colour element.
    pub color_negative: Option<Color>,
    pub color_axis: Option<Color>,
    pub color_markers: Option<Color>,
    pub color_first: Option<Color>,
    pub color_last: Option<Color>,
    pub color_high: Option<Color>,
    pub color_low: Option<Color>,
    /// The date-axis range (`xm:f` of the group), used with `date_axis`.
    pub date_range: Option<String>,
}

impl Default for SparklineGroup {
    fn default() -> Self {
        SparklineGroup {
            id: 0,
            display_empty: SparklineEmpty::default(),
            high: false,
            low: false,
            first: false,
            last: false,
            negative: false,
            display_x_axis: false,
            display_hidden: false,
            right_to_left: false,
            date_axis: false,
            line_weight: 0.75,
            min_axis: SparklineAxis::default(),
            max_axis: SparklineAxis::default(),
            manual_min: None,
            manual_max: None,
            color_negative: None,
            color_axis: None,
            color_markers: None,
            color_first: None,
            color_last: None,
            color_high: None,
            color_low: None,
            date_range: None,
        }
    }
}

// ---------------------------------------------------------------- filter & sort

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum FilterCriterion {
    /// Show rows whose display text is one of these (case-insensitive); `blanks` includes empty.
    Values {
        values: Vec<String>,
        blanks: bool,
        /// Exact checklist identities from dropdown or selected-cell UI actions so rows whose
        /// formatted display text collides (for example under Show Formulas) stay distinct.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        identities: Vec<String>,
    },
    /// Custom: one or two comparisons (`op` like `>=`, `=*abc*`), joined by and/or.
    Custom {
        a: (String, String),
        b: Option<(String, String)>,
        and: bool,
    },
    Top10 {
        bottom: bool,
        percent: bool,
        count: u32,
    },
    AboveAverage(bool),
    FillColor(Color),
    FontColor(Color),
    /// Rows whose cell shows icon `id` (0-based; `None` = no icon) of conditional-format icon set
    /// `set` (`iconFilter`). Kept from files; re-applying the filter leaves those rows as they are.
    Icon {
        set: String,
        id: Option<u32>,
    },
    /// Values plus Excel's date-group ticks (`filters` with `dateGroupItem`).
    DateGroups {
        values: Vec<String>,
        blanks: bool,
        groups: Vec<DateGroup>,
    },
    /// A dynamic date filter other than above/below average (`dynamicFilter`), kept from files.
    /// Re-applying the filter leaves those rows as they are.
    DynamicDate {
        kind: String,
        val: Option<f64>,
        max_val: Option<f64>,
        val_iso: Option<String>,
        max_val_iso: Option<String>,
    },
}

/// One date-group tick of a values filter (`dateGroupItem`): the date fields down to `grouping`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DateGroup {
    pub year: u16,
    pub month: Option<u8>,
    pub day: Option<u8>,
    pub hour: Option<u8>,
    pub minute: Option<u8>,
    pub second: Option<u8>,
    pub grouping: DateGrouping,
}

/// How deep a [`DateGroup`] matches (`ST_DateTimeGrouping`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DateGrouping {
    Year,
    Month,
    Day,
    Hour,
    Minute,
    Second,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AutoFilter {
    pub range: RangeRef,
    /// Column offset within `range` → criterion.
    pub criteria: Vec<(u32, FilterCriterion)>,
    /// Column offsets within `range` whose dropdown arrow is hidden (Excel's
    /// `VisibleDropDown:=False`), ascending and without duplicates.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hidden_buttons: Vec<u32>,
}

impl AutoFilter {
    /// Drops hidden-arrow offsets that fall outside `range` (after the range shrank).
    pub fn clamp_hidden_buttons(&mut self) {
        let width = self.range.width();
        self.hidden_buttons.retain(|&c| c < width);
    }
}

/// A slicer: an on-sheet filter widget bound to one column of a table. Clicking its value tiles
/// sets that column's `FilterCriterion::Values` in the sheet's [`AutoFilter`] and re-applies it,
/// so a slicer is just a visual front-end over the existing filter machinery.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slicer {
    pub id: u32,
    /// Name of the table this slicer filters.
    pub table: String,
    /// Header name of the filtered column within the table.
    pub column: String,
    /// Caption shown in the slicer header (defaults to the column name).
    pub caption: String,
    pub anchor: Anchor,
    /// Selected display values. `None` means every value (no filter from this slicer); an empty
    /// list means nothing is selected (all rows hidden), matching Excel's "clear all buttons".
    pub selected: Option<Vec<String>>,
    /// Number of button columns in the layout (Excel default 1).
    pub columns: u32,
}

/// Work counters for growth tests here and in other crates (`test-support`; never in a shipped
/// build): a test compares the counts at two input sizes instead of timing the work.
#[cfg(any(test, feature = "test-support"))]
pub mod work {
    thread_local! {
        /// Series a combo chart's kind lookups have visited on this thread.
        static SERIES_VISITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

    pub(crate) fn visit() {
        SERIES_VISITS.with(|n| n.set(n.get().saturating_add(1)));
    }

    /// The series visited since the last call, and starts counting again.
    pub fn take_series_visits() -> usize {
        SERIES_VISITS.with(|n| n.replace(0))
    }
}

#[cfg(test)]
mod series_kind_tests {
    use super::{Chart, ChartKind, Series};

    fn chart(kind: ChartKind, own: &[Option<ChartKind>]) -> Chart {
        Chart {
            up_down_bars: None,
            drop_lines: None,
            hi_low_lines: None,
            rounded_corners: false,
            lang: None,
            print_settings: None,
            show_hidden_data: false,
            vary_colors: None,
            of_pie: None,
            alt: String::new(),
            theme_override: None,
            hidden: false,
            no_print: false,
            unlocked: false,
            alt_title: String::new(),
            scale: Default::default(),
            view_3d: None,
            id: 1,
            kind,
            anchor: Default::default(),
            title: None,
            series: own.iter().map(|k| Series { kind: *k, ..Series::default() }).collect(),
            legend: Default::default(),
            data_labels: false,
            data_table: None,
            gridlines: true,
            style: 2,
            hole_size: 75,
            first_slice_angle: 0,
            x_title: None,
            y_title: None,
            source: None,
            by_rows: false,
            pivot: None,
        }
    }

    fn drawn(c: &Chart) -> Vec<ChartKind> {
        (0..c.series.len()).map(|i| c.series_kind(i)).collect()
    }

    #[test]
    fn combo_series_default_to_a_column_then_lines_and_bars_and_pies_stand_upright() {
        use ChartKind::*;
        let c = chart(Combo, &[None, None, Some(Combo), Some(Area), Some(BarClustered), Some(Doughnut)]);
        assert_eq!(drawn(&c), vec![ColumnClustered, Line, Line, Area, ColumnClustered, ColumnClustered]);
        for (bar, column) in [(BarStacked, ColumnStacked), (BarStacked100, ColumnStacked100)] {
            assert_eq!(drawn(&chart(Combo, &[Some(bar), Some(Line)])), vec![column, Line]);
        }
        // On a combo's category axes scatter and radar series are lines (a markers-only scatter
        // keeps its markers) and bubbles are columns.
        let c = chart(Combo, &[Some(Scatter), Some(ScatterLines), Some(Radar), Some(Bubble)]);
        assert_eq!(drawn(&c), vec![LineMarkers, Line, Line, ColumnClustered]);
        // Out of range: the default for that position, never a panic.
        assert_eq!(c.series_kind(usize::MAX), Line);
    }

    #[test]
    fn outside_a_combo_a_series_keeps_only_its_own_markers_or_lines() {
        use ChartKind::*;
        assert_eq!(drawn(&chart(Line, &[None, Some(LineMarkers), Some(Area)])), vec![Line, LineMarkers, Line]);
        assert_eq!(drawn(&chart(ScatterLines, &[Some(Scatter), Some(Line)])), vec![Scatter, ScatterLines]);
        assert_eq!(drawn(&chart(ColumnClustered, &[Some(Line)])), vec![ColumnClustered]);
        assert_eq!(
            drawn(&chart(LineStacked100Markers, &[Some(LineStacked100), None, Some(LineMarkers)])),
            vec![LineStacked100, LineStacked100Markers, LineStacked100Markers]
        );
    }

    #[test]
    fn combo_series_of_one_type_on_one_axis_share_the_first_grouping() {
        use ChartKind::*;
        let c = chart(
            Combo,
            &[Some(ColumnStacked), Some(ColumnClustered), Some(Pie), Some(LineStacked), Some(LineMarkers), Some(Area), Some(AreaStacked100)],
        );
        assert_eq!(drawn(&c), vec![ColumnStacked, ColumnStacked, ColumnStacked, LineStacked, LineStacked, Area, Area]);
        assert_eq!(c.series_kinds(), drawn(&c));
        // An unstacked line keeps its own markers; a stacked one after it is unstacked.
        let c = chart(Combo, &[Some(Line), Some(LineMarkers), Some(LineStacked)]);
        assert_eq!(drawn(&c), vec![Line, LineMarkers, Line]);
        // Lines after a 100% stacked one are stacked to 100%, each keeping its own markers; a
        // 100% stacked line after a stacked one is stacked, and after an unstacked one unstacked.
        let c = chart(Combo, &[Some(LineStacked100), Some(LineMarkers), Some(LineStacked), Some(LineStacked100Markers)]);
        assert_eq!(drawn(&c), vec![LineStacked100, LineStacked100Markers, LineStacked100, LineStacked100Markers]);
        assert_eq!(c.series_kinds(), drawn(&c));
        let c = chart(Combo, &[Some(LineStacked), Some(LineStacked100Markers)]);
        assert_eq!(drawn(&c), vec![LineStacked, LineStacked]);
        let c = chart(Combo, &[Some(LineMarkers), Some(LineStacked100), Some(LineStacked100Markers)]);
        assert_eq!(drawn(&c), vec![LineMarkers, Line, LineMarkers]);
        // Each pair of axes has its own first.
        let mut c = chart(Combo, &[Some(ColumnClustered), Some(ColumnStacked)]);
        c.series[1].secondary = true;
        assert_eq!(drawn(&c), vec![ColumnClustered, ColumnStacked]);
        assert_eq!(c.series_kinds(), drawn(&c));
    }

    /// A series' own markers or lines outside a combo are honoured wherever they come from: an
    /// XLSX file's per-series markers, or a kind left in an older GridCraft JSON workbook by a
    /// type change made before `chart.set` cleared series kinds on a change of type (not
    /// migrated: the two can't be told apart).
    /// A file's per-series kinds make a chart of one family, or a combo, that draws them so.
    #[test]
    fn drawn_kinds_set_the_chart_and_its_series() {
        use ChartKind::*;
        let mut c = chart(ColumnClustered, &[None, None, None]);
        c.set_drawn_kinds(&[Line, LineMarkers, Line], ColumnClustered);
        assert_eq!((c.kind, c.series.iter().map(|s| s.kind).collect::<Vec<_>>()), (Line, vec![None, Some(LineMarkers), None]));
        assert_eq!(c.series_kinds(), vec![Line, LineMarkers, Line]);
        c.set_drawn_kinds(&[ColumnStacked, Line, Area], ColumnClustered);
        assert_eq!(c.kind, Combo);
        assert_eq!(c.series_kinds(), vec![ColumnStacked, Line, Area]);
        let mut empty = chart(ColumnClustered, &[]);
        empty.set_drawn_kinds(&[], Radar);
        assert_eq!(empty.kind, Radar);
    }

    /// Series of one type on one pair of axes keep the first one's grouping, so the kinds a
    /// file gives them are stored as they are drawn and saved; on the other axes they keep their
    /// own.
    #[test]
    fn drawn_kinds_of_one_type_share_a_grouping_per_pair_of_axes() {
        use ChartKind::*;
        let mut c = chart(ColumnClustered, &[None, None, None, None]);
        c.set_drawn_kinds(&[ColumnClustered, ColumnStacked, ColumnStacked, Line], ColumnClustered);
        assert_eq!(
            c.series.iter().map(|s| s.kind).collect::<Vec<_>>(),
            vec![Some(ColumnClustered); 3].into_iter().chain([Some(Line)]).collect::<Vec<_>>()
        );
        assert_eq!(c.series.iter().map(|s| s.kind).collect::<Vec<_>>(), c.series_kinds().into_iter().map(Some).collect::<Vec<_>>());
        let mut c = chart(ColumnClustered, &[None, None, None, None]);
        c.series[1].secondary = true;
        c.series[2].secondary = true;
        c.set_drawn_kinds(&[ColumnClustered, ColumnStacked, ColumnStacked, Line], ColumnClustered);
        assert_eq!(c.series_kinds(), vec![ColumnClustered, ColumnStacked, ColumnStacked, Line]);
        assert_eq!(c.series.iter().map(|s| s.kind).collect::<Vec<_>>(), c.series_kinds().into_iter().map(Some).collect::<Vec<_>>());
    }

    #[test]
    fn a_leftover_kind_in_the_same_family_is_drawn() {
        use ChartKind::*;
        let json = serde_json::to_value(chart(Line, &[None, Some(LineMarkers)])).unwrap();
        let c: Chart = serde_json::from_value(json).unwrap();
        assert_eq!(drawn(&c), vec![Line, LineMarkers]);
        assert_eq!(drawn(&chart(ScatterLines, &[Some(Scatter)])), vec![Scatter]);
    }

    #[test]
    fn a_combo_supports_a_data_table_by_its_drawn_kinds() {
        use ChartKind::*;
        assert!(chart(Combo, &[None, None]).supports_data_table());
        // Its scatter series are drawn as lines on its category axes; stock series have no table.
        assert!(chart(Combo, &[None, Some(Scatter)]).supports_data_table());
        assert!(!chart(Combo, &[None, Some(Stock)]).supports_data_table());
    }
}

#[cfg(test)]
mod trendline_forecast_tests {
    use super::Trendline;

    #[test]
    fn clamp_forecast_bounds_hostile_values() {
        assert_eq!(Trendline::clamp_forecast(2.5), 2.5);
        assert_eq!(Trendline::clamp_forecast(0.0), 0.0);
        assert_eq!(Trendline::clamp_forecast(-4.0), 0.0);
        assert_eq!(Trendline::clamp_forecast(f64::NAN), 0.0);
        assert_eq!(Trendline::clamp_forecast(f64::INFINITY), 0.0);
        assert_eq!(Trendline::clamp_forecast(f64::NEG_INFINITY), 0.0);
        assert_eq!(Trendline::clamp_forecast(1e300), Trendline::MAX_FORECAST);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_box_and_option_button_states_are_checked_and_old_json_reads_shaded() {
        let c = |kind, value| FormControl { kind, value, min: 5, max: 1, ..FormControl::default() };
        for v in 0..=2 {
            assert_eq!(c(ControlKind::CheckBox, v).check_numbers(), Ok(()), "{v}");
        }
        assert!(c(ControlKind::CheckBox, 3).check_numbers().is_err());
        assert_eq!(c(ControlKind::OptionButton, 1).check_numbers(), Ok(()));
        assert!(c(ControlKind::OptionButton, 2).check_numbers().is_err());
        let old: FormControl = serde_json::from_str(r#"{"id":1,"kind":"button"}"#).unwrap();
        assert!(old.three_d);
        let check: FormControl = serde_json::from_str(r#"{"kind":"checkBox","value":2,"three_d":false}"#).unwrap();
        assert_eq!((check.kind, check.value, check.three_d), (ControlKind::CheckBox, 2, false));
        assert_eq!((ControlKind::CheckBox.label(), ControlKind::OptionButton.label()), ("Check Box", "Option Button"));
    }

    #[test]
    fn table_json_without_metadata_still_reads() {
        let json = r#"{"id":1,"name":"T","range":{"start":{"row":0,"col":0},"end":{"row":1,"col":0}},"header_row":true,"totals_row":false,"columns":[],"style":"","banded_rows":false,"banded_cols":false,"first_col":false,"last_col":false,"filter_button":false}"#;
        let t: Table = serde_json::from_str(json).expect("old table JSON");
        assert_eq!((t.comment, t.insert_row, t.insert_row_shift, t.published), (None, None, None, None));
    }

    #[test]
    fn a_comment_saved_before_note_shapes_still_reads() {
        let json = r#"{"author":"A","text":"t","replies":[],"threaded":false,"resolved":false,"visible":false}"#;
        let c: Comment = serde_json::from_str(json).unwrap();
        assert_eq!(c.note_shape, None);
        let s: NoteShape = serde_json::from_str("{}").unwrap();
        assert!(!s.fixed_position && !s.fixed_size && s.fill_color.is_none());
        let old: NoteShape = serde_json::from_str(r#"{"move_with_cells":true,"size_with_cells":false}"#).unwrap();
        assert!(old.fixed_position && !old.fixed_size);
    }

    #[test]
    fn chart_without_hole_size_keeps_the_legacy_hole() {
        let chart = Chart {
            up_down_bars: None,
            drop_lines: None,
            hi_low_lines: None,
            rounded_corners: false,
            lang: None,
            print_settings: None,
            show_hidden_data: false,
            of_pie: None,
            alt: String::new(),
            theme_override: None,
            hidden: false,
            no_print: false,
            unlocked: false,
            alt_title: String::new(),
            id: 1,
            kind: ChartKind::Doughnut,
            anchor: Anchor::default(),
            title: None,
            series: vec![],
            legend: LegendPos::Right,
            data_labels: false,
            data_table: None,
            gridlines: false,
            style: 1,
            hole_size: 75,
            first_slice_angle: 0,
            x_title: None,
            y_title: None,
            source: None,
            by_rows: false,
            pivot: None,
            scale: Default::default(),
            view_3d: None,
            vary_colors: None,
        };
        let mut json = serde_json::to_value(&chart).expect("serialize chart");
        json.as_object_mut().expect("chart object").remove("hole_size");
        let legacy: Chart = serde_json::from_value(json).expect("deserialize legacy chart");
        assert_eq!(legacy.hole_size, 50, "documents saved before hole_size existed keep the old 50% hole");
        assert_eq!(chart.hole_size, 75, "new charts keep Excel's 75% default");
    }

    #[test]
    fn shape_text_body_properties_survive_json_and_old_json_reads() {
        let f = ShapeFormat {
            inset_left: Some(0),
            inset_bottom: Some(-45720),
            wrap: Some(ShapeTextWrap::None),
            vert: Some(ShapeTextVert::EastAsianVertical),
            text_rotation: Some(i32::MIN),
            ..ShapeFormat::default()
        };
        let json = serde_json::to_string(&f).expect("serialize format");
        assert_eq!(serde_json::from_str::<ShapeFormat>(&json).expect("deserialize format"), f);
        let old: ShapeFormat = serde_json::from_str(r#"{"bold":true,"rtl":true}"#).expect("old JSON");
        assert!(old.bold && old.rtl);
        assert_eq!((old.inset_left, old.wrap, old.vert, old.text_rotation), (None, None, None, None));
    }

    #[test]
    fn kept_shape_text_survives_json_and_is_dropped_by_edits() {
        let mut f = ShapeFormat { font_size: Some(11.0), bold: true, ..ShapeFormat::default() };
        f.kept_text = Some(KeptShapeText::new("<a:lstStyle/><a:p/>".into(), "Total".into(), &f));
        let json = serde_json::to_string(&f).expect("serialize format");
        assert_eq!(serde_json::from_str::<ShapeFormat>(&json).expect("deserialize format"), f);
        assert_eq!(f.kept_text_xml("Total"), Some("<a:lstStyle/><a:p/>"));
        assert_eq!(f.kept_text_xml("Total!"), None, "edited text");
        let mut g = f.clone();
        g.italic = true;
        assert_eq!(g.kept_text_xml("Total"), None, "edited format");
        let old: ShapeFormat = serde_json::from_str(r#"{"bold":true}"#).expect("old JSON");
        assert_eq!(old.kept_text, None);
        assert!(!serde_json::to_string(&ShapeFormat::default()).expect("serialize").contains("kept_text"));
    }

    #[test]
    fn shape_text_vert_names_round_trip_and_reject_unknown_values() {
        for v in ["horz", "vert", "vert270", "wordArtVert", "eaVert", "mongolianVert", "wordArtVertRtl"] {
            assert_eq!(ShapeTextVert::from_xml(v).map(ShapeTextVert::xml), Some(v));
        }
        assert_eq!(ShapeTextVert::from_xml("Vert"), None);
        assert_eq!(ShapeTextVert::from_xml(""), None);
    }
}

#[cfg(test)]
mod equation_cache_tests {
    use super::{EquationCache, source_key};

    thread_local! {
        /// How many sources `source_key` has hashed on this thread.
        pub(super) static HASHES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

    fn glyphs(c: &EquationCache, src: &str) -> Option<String> {
        let list = c.get(src)?.ok()?;
        Some(list.items.iter().filter_map(|i| if let gridcraft_math::Item::Glyph(g) = i { Some(g.ch) } else { None }).collect())
    }

    #[test]
    fn a_hash_collision_never_returns_another_sources_layout() {
        let (a, b) = ("x^2", "y^3");
        let mut c = EquationCache::default();
        assert!(c.refresh(a));
        assert_eq!(glyphs(&c, a).as_deref(), Some("x2"));
        // Forge a collision: the entry claims `b`'s hash; `b` has `a`'s length, so only the
        // full comparison tells them apart.
        c.key = source_key(b);
        assert!(c.get(b).is_none(), "`b` is a miss, not `a`'s layout");
        assert!(c.refresh(b), "`b` is laid out afresh");
        assert_eq!(glyphs(&c, b).as_deref(), Some("y3"));
        assert!(c.get(a).is_none(), "the entry is `b`'s now");
        // A refusal does not answer for a colliding source either.
        c.refuse(a, "not laid out");
        c.key = source_key(b);
        assert!(c.get(b).is_none());
    }

    #[test]
    fn sources_over_the_cap_are_not_copied_hashed_or_laid_out() {
        let long = "x".repeat(gridcraft_math::MAX_SOURCE_BYTES + 1);
        let mut c = EquationCache::default();
        HASHES.with(|h| h.set(0));
        assert!(matches!(c.get(&long), Some(Err(e)) if e.message.contains("4096")), "answered before any refresh");
        assert!(c.refresh(&long));
        assert!(c.source.is_none(), "an over-cap source is not kept");
        assert_eq!(c.key, 0, "nor hashed");
        assert!(matches!(c.get(&long), Some(Err(_))));
        assert!(!c.refresh(&long), "still cached");
        let other = "y".repeat(gridcraft_math::MAX_SOURCE_BYTES + 1);
        assert!(matches!(c.get(&other), Some(Err(_))), "another over-cap source gets the same answer");
        assert_eq!(HASHES.with(|h| h.get()), 0, "nothing over the cap is hashed");
        // Within the cap the lookup is unchanged: a hash, then the source compared in full.
        assert!(c.refresh("x"));
        assert!(c.get("x").is_some_and(|r| r.is_ok()));
        assert!(HASHES.with(|h| h.get()) >= 2);
    }

    #[test]
    #[allow(clippy::disallowed_methods)] // tests run only off wasm, where the clock exists
    fn a_source_of_a_megabyte_is_looked_up_without_being_read() {
        // The sheet painter asks the cache every frame and the PDF export every draw; a source
        // read from a file can be megabytes, and the lookup must not scan it each time.
        let big = "l".repeat(1 << 20);
        let mut c = EquationCache::default();
        c.refuse(&big, "budget");
        HASHES.with(|h| h.set(0));
        let start = std::time::Instant::now();
        for _ in 0..1000 {
            assert!(matches!(c.get(&big), Some(Err(_))));
        }
        let took = start.elapsed();
        assert_eq!(HASHES.with(|h| h.get()), 0, "a thousand lookups read nothing");
        assert!(took < std::time::Duration::from_millis(500), "{took:?}");
    }
}

#[cfg(test)]
mod shape_style_drawn_tests {
    use super::*;

    fn shape(style: Option<ShapeStyle>) -> Shape {
        Shape {
            macro_name: None,
            hidden: false,
            no_print: false,
            unlocked: false,
            alt_title: String::new(),
            hyperlink: None,
            name: None,
            alt: String::new(),
            id: 1,
            kind: ShapeKind::default(),
            geometry: None,
            anchor: Anchor::default(),
            fill: Color::Auto,
            line: Color::Auto,
            text: String::new(),
            format: ShapeFormat { style, ..ShapeFormat::default() },
            flip_h: false,
            flip_v: false,
            rotation: 0.0,
            math: EquationCache::default(),
            text_link: None,
        }
    }

    fn r(idx: u32, color: Color) -> Option<ShapeStyleRef> {
        Some(ShapeStyleRef { idx, color: KeptDmlColor { color, xml: String::new() }, draws: idx != 0, theme_color: None, width_emu: Some(12700) })
    }

    fn styled() -> ShapeStyle {
        ShapeStyle {
            line: r(2, Color::Rgb(0x112233)),
            fill: r(1, Color::Theme(4, 0)),
            effect: r(0, Color::Theme(4, 0)),
            font: Some(ShapeFontRef { idx: ShapeFontIdx::Minor, color: Some(KeptDmlColor { color: Color::Theme(0, 0), xml: String::new() }) }),
            own_fill: false,
            own_line: false,
        }
    }

    #[test]
    fn a_theme_styled_shape_draws_its_style() {
        let sh = shape(Some(styled()));
        assert_eq!(sh.drawn_fill(), Color::Theme(4, 0));
        assert_eq!(sh.drawn_line(), Color::Rgb(0x112233));
        assert_eq!(sh.drawn_line_width_emu(), Some(12700));
        assert_eq!(sh.drawn_text_color(), Some(Color::Theme(0, 0)));
        assert!(!sh.style_hides_line());
    }

    #[test]
    fn the_shapes_own_properties_win() {
        let mut sh = shape(Some(styled()));
        sh.fill = Color::Rgb(0xFF0000);
        sh.line = Color::Rgb(0x00FF00);
        sh.format.line_width_emu = Some(3175);
        sh.format.text_color = Some(Color::Rgb(0x0000FF));
        assert_eq!(
            (sh.drawn_fill(), sh.drawn_line(), sh.drawn_line_width_emu(), sh.drawn_text_color()),
            (Color::Rgb(0xFF0000), Color::Rgb(0x00FF00), Some(3175), Some(Color::Rgb(0x0000FF)))
        );
        sh.format.no_fill = true;
        assert_eq!(sh.drawn_fill(), Color::Auto);
        // A gradient or picture fill of its own (not modelled) hides the style's fill too.
        let mut own = shape(Some(ShapeStyle { own_fill: true, ..styled() }));
        own.fill = Color::Auto;
        assert_eq!(own.drawn_fill(), Color::Auto);
    }

    #[test]
    fn index_zero_draws_no_fill_or_outline_and_no_style_is_unchanged() {
        let sh = shape(Some(ShapeStyle { fill: r(0, Color::Theme(4, 0)), line: r(0, Color::Theme(4, 0)), ..styled() }));
        assert_eq!(sh.drawn_fill(), Color::Auto);
        assert!(sh.style_hides_line());
        assert_eq!(sh.drawn_line_width_emu(), None);
        let plain = shape(None);
        assert_eq!((plain.drawn_fill(), plain.drawn_line(), plain.drawn_text_color()), (Color::Auto, Color::Auto, None));
        assert!(!plain.style_hides_line(), "a shape without a style keeps the application's default outline");
    }
}

#[cfg(test)]
mod line_dash_tests {
    use super::*;

    #[test]
    fn every_preset_dash_has_the_standard_pattern() {
        let table: [(LineDash, &[f32]); 11] = [
            (LineDash::Solid, &[]),
            (LineDash::Dot, &[1.0, 3.0]),
            (LineDash::Dash, &[4.0, 3.0]),
            (LineDash::LgDash, &[8.0, 3.0]),
            (LineDash::DashDot, &[4.0, 3.0, 1.0, 3.0]),
            (LineDash::LgDashDot, &[8.0, 3.0, 1.0, 3.0]),
            (LineDash::LgDashDotDot, &[8.0, 3.0, 1.0, 3.0, 1.0, 3.0]),
            (LineDash::SysDash, &[3.0, 1.0]),
            (LineDash::SysDot, &[1.0, 1.0]),
            (LineDash::SysDashDot, &[3.0, 1.0, 1.0, 1.0]),
            (LineDash::SysDashDotDot, &[3.0, 1.0, 1.0, 1.0, 1.0, 1.0]),
        ];
        for (d, want) in table {
            assert_eq!(d.pattern(), want, "{d:?}");
        }
    }

    fn length(run: &[[f32; 2]]) -> f32 {
        run.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum()
    }

    /// A 1 pt `sysDash` outline of a 12 x 8 pt rectangle: 3 pt dashes with 1 pt gaps, running
    /// round the corners.
    #[test]
    fn a_sys_dash_rectangle_is_cut_into_3_pt_dashes_and_1_pt_gaps() {
        let width = 1.0;
        let pattern: Vec<f32> = LineDash::SysDash.pattern().iter().map(|v| v * width).collect();
        let rect = [[0.0, 0.0], [12.0, 0.0], [12.0, 8.0], [0.0, 8.0]];
        let runs = dash_polyline(&rect, true, &pattern);
        // A perimeter of 40 pt is 10 periods of 4 pt.
        assert_eq!(runs.len(), 10);
        for r in &runs {
            assert!((length(r) - 3.0).abs() < 1e-4, "{r:?}");
        }
        for w in runs.windows(2) {
            let (end, start) = (w[0][w[0].len() - 1], w[1][0]);
            assert!(((start[0] - end[0]).hypot(start[1] - end[1]) - 1.0).abs() < 1e-4, "{w:?}");
        }
        // The dash that crosses the top-right corner (at 13 pt along) keeps the corner.
        let corner = dash_polyline(&[[0.0, 0.0], [13.0, 0.0], [13.0, 7.0], [0.0, 7.0]], true, &pattern);
        assert_eq!(corner.len(), 10);
        assert_eq!(corner[3], vec![[12.0, 0.0], [13.0, 0.0], [13.0, 2.0]]);
    }

    #[test]
    fn a_solid_or_degenerate_pattern_is_one_run() {
        let line = [[0.0, 0.0], [10.0, 0.0]];
        assert_eq!(dash_polyline(&line, false, &[]), vec![line.to_vec()]);
        assert_eq!(dash_polyline(&line, false, &[0.0, 0.0]), vec![line.to_vec()]);
        assert!(dash_polyline(&line, false, &[f32::NAN, 1.0]).iter().all(|r| length(r) < 1e-4));
        assert!(dash_polyline(&[[0.0, 0.0]], false, &[1.0, 1.0]).is_empty());
        assert!(dash_polyline(&[[0.0, 0.0], [1.0e9, 0.0]], false, &[1.0e-3, 1.0e-3]).len() <= MAX_DASHES);
    }
}

#[cfg(test)]
mod outer_shadow_tests {
    use super::*;
    use crate::style::Theme;

    fn shadow(color: Color, xml: &str) -> OuterShadow {
        OuterShadow { dist: Some(38100), color: Some(KeptDmlColor { color, xml: xml.into() }), ..Default::default() }
    }

    #[test]
    fn preset_and_system_colours_resolve_and_alpha_is_read() {
        let theme = Theme::default();
        let white = shadow(Color::Auto, "<a:prstClr val=\"white\"><a:alpha val=\"25000\"/></a:prstClr>");
        assert_eq!(white.rgba(&theme), Some(([255, 255, 255], 0.25)));
        let other = shadow(Color::Auto, "<a:prstClr val=\"red\"/>");
        assert_eq!(other.rgba(&theme), Some(([0, 0, 0], 1.0)), "other preset names are black");
        let sys = shadow(Color::Rgb(0x112233), "<a:sysClr val=\"windowText\" lastClr=\"112233\"/>");
        assert_eq!(sys.rgba(&theme), Some(([0x11, 0x22, 0x33], 1.0)));
        let sys_bare = shadow(Color::Auto, "<a:sysClr val=\"windowText\"/>");
        assert_eq!(sys_bare.rgba(&theme), Some(([0, 0, 0], 1.0)));
    }

    #[test]
    fn hostile_distances_and_alphas_stay_bounded() {
        let mut s = shadow(Color::Rgb(0), "<a:srgbClr val=\"000000\"><a:alpha val=\"-5\"/></a:srgbClr>");
        s.dist = Some(i64::MAX);
        s.dir = Some(i32::MIN);
        let (dx, dy) = s.offset_pt().unwrap_or_default();
        assert!(dx.is_finite() && dy.is_finite());
        assert_eq!(s.rgba(&Theme::default()).map(|c| c.1), Some(0.0));
        s.dist = Some(-1);
        assert_eq!(s.offset_pt(), None);
    }
}
