//! The GridCraft document model: workbooks, sheets, a copy-on-write cell store, interned
//! styles, defined names, tables, conditional formats, validation, comments, charts and print
//! settings. Pure data; calculation lives in `gridcraft-calc`.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod b64;
/// Standard base64 encoding for binary fields stored in document formats.
pub use b64::encode as encode_base64;
pub mod cell;
mod cellmap;
pub mod features;
mod links;
pub mod macros;
pub mod paper;
pub mod password;
pub mod preserved;
pub mod python;
pub mod runs;
pub mod sheet;
pub mod store;
pub mod style;
pub mod workbook;

pub use cell::{Cell, CellPicture, Formula};
pub use features::*;
pub use macros::*;
pub use password::{OpenPassword, PasswordHash};
pub use preserved::{
    MdxMetadata, Preserved, PreservedAnchor, PreservedChart, PreservedPart, PreservedPivot, PreservedRel, PreservedSheet, PreservedVbaSignature,
    PreservedXml,
};
pub use python::{PyCode, PyOutput};
pub use runs::{MAX_RUNS_PER_CELL, MAX_RUNS_PER_WORKBOOK, Run, RunColor, RunFont, RunsError, all_covered, format_bytes, split_runs};
pub use sheet::{
    DEFAULT_COL_WIDTH, DEFAULT_DIGIT_WIDTH, DEFAULT_ROW_HEIGHT, DataTable, LineIndex, MAX_SCRIPT_RUN_FONTS, ScriptRunFont, Sheet, SheetSplit,
    SheetUid, SheetViewMode, Visibility, base_col_width, chars_to_points, digit_width, points_to_chars, widest_col_width,
};
pub use store::CellStore;
pub use style::{
    Alignment, BorderLine, BorderStyle, Borders, Color, Fill, Font, HAlign, NumFmt, PatternType, ReadingOrder, Style, StyleId, StyleTable, Theme,
    Underline, VAlign, VertAlign,
};
pub use workbook::{
    CalcMode, CalcSettings, CellStyleId, CustomTableStyle, DefinedName, DocProps, EQUATION_BUDGET_MESSAGE, ExternalBook, ExternalName, ExternalSheet,
    MAX_EQUATION_LAYOUT_BYTES, MAX_SHEET_NAME_UNITS, PhoneticProps, PhoneticRun, PhoneticString, RefHost, ScriptDefault, ShowObjects,
    TableStyleElement, TableStyles, TextDefaults, UpdateLinks, WindowRect, Workbook, WorkbookLocks, WorkbookOptions, WorkbookView, WriteReservation,
    sheet_name_from, sheet_name_prefix, sheet_name_with_suffix,
};

/// Font used for new workbooks. Only a name: renderers substitute an available open font
/// (e.g. the metric-compatible Carlito) when it isn't installed.
pub const DEFAULT_FONT: &str = "Calibri";
pub const DEFAULT_FONT_SIZE: f32 = 11.0;
