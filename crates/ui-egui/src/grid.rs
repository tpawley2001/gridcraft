//! The worksheet grid: virtualised painting of only the visible cells, frozen panes,
//! headers, selection, fill handle, column/row resizing, text overflow, borders, conditional
//! formats, tables, comments, filters, sparklines, floating charts/pictures/shapes and the
//! in-cell editor.

use std::sync::Arc;

use egui::{Align2, Color32, CursorIcon, FontId, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, pos2, vec2};
use gridcraft_engine::cf::{CfCache, CfLook};
use gridcraft_engine::core::{CellRef, MAX_COLS, MAX_ROWS, RangeRef, Value, col_to_letters};
use gridcraft_engine::model::{BorderLine, BorderStyle, Color, HAlign, LineIndex, PatternType, Sheet, Style, Underline, VAlign, Workbook};
use serde_json::json;

use crate::SheetApp;
use crate::editor::EditState;
use crate::theme::{self, Tokens};

/// A painted pane: its row span, column span and screen rectangle.
pub(crate) type PaneQuad = ((u32, u32), (u32, u32), Rect);
/// Cached Page Break Preview ranges, keyed by (doc uid, revision, sheet).
type PagesCache = ((u64, u64, usize), Vec<(RangeRef, u32)>);
/// Cached Normal-view page breaks (row and column page bands), keyed by (doc uid, revision, sheet).
type PageBreaksCache = ((u64, u64, usize), Vec<(u32, u32)>, Vec<(u32, u32)>);
/// Cached Show Details cells, keyed by (doc uid, revision, sheet, pivot).
type DetailsCache = ((u64, u64, usize, usize), Option<std::collections::HashSet<(u32, u32)>>);
/// Cached fill-menu trend entries (label, mode), keyed by (doc uid, revision, sheet, source, dragged range).
pub type FillTrendsCache = ((u64, u64, usize, RangeRef, RangeRef), Vec<(&'static str, &'static str)>);

mod active_row;
mod baseline;
pub use active_row::active_row_band;
mod cell_paint;
pub(crate) mod cell_runs;
mod cursor;
pub(crate) mod editor;
mod geo;
mod interact;
mod keyboard;
pub(crate) mod menus;
pub(crate) mod paste_options;
mod quadrant;
mod select_brake;
mod selection;
mod show;
mod stacked_text;
mod tables;

pub(crate) use cell_paint::paint_border;
#[cfg(test)]
pub(crate) use cell_paint::{GLYPH_EDGE_INSET, GlyphSlack, cell_text_y, cell_text_y_slack, rotated_text_pos, wrapped_cell_text_y};
#[cfg(test)]
use cell_paint::{center_across_end, display_text, look, numfmt_color, painted_halign};
pub use editor::validation_arrow;
#[cfg(test)]
use editor::{editor_slack, editor_width, list_picker_height};
pub use geo::Geo;
pub use interact::{follow_link, freeze_handles, point_move};
pub(crate) use keyboard::{frame_end, is_keyboard_event};
pub(crate) use quadrant::{QuadrantPaint, paint_quadrant};
pub use selection::selection_fill;
pub(crate) use selection::{SelectionPaintInput, paint_selection};
pub(crate) use show::horizontal_scrollbar;
pub use show::show;
#[cfg(test)]
use tables::filter_table_range;
pub use tables::{TableHeading, filter_button_rect, heading_table, table_headings};

pub const COL_HEADER_H: f32 = 21.0;
/// Sheet units are pixels at 96 dpi (column widths, row heights). At 100% sheet zoom one of
/// those pixels is one egui point. The monitor's own scale is `pixels_per_point`, and
/// View › Interface size is `ctx.zoom_factor`; neither is this factor.
///
/// It used to be 0.8, so a default 20 px row was drawn 16 pt tall. That was not undoing
/// another scale: font points become pixels once (`* 96/72`), print uses its own
/// `PX_TO_PT` (0.75), and Page Layout multiplies by this same factor. 0.8 therefore drew
/// 100% zoom at 80% of a 1:1 sheet, which fits more columns and makes the type too small.
pub const DISPLAY_SCALE: f32 = 1.0;

/// The zoom percentages a Ctrl+wheel notch steps between: four per doubling (about 20% apart),
/// so 25, 50, 100, 200 and 400 are on it. Excel steps 15 points a notch instead; the status bar's
/// Zoom In / Zoom Out buttons keep their 10% steps.
pub const WHEEL_ZOOM_LADDER: [u16; 22] = [10, 12, 15, 18, 21, 25, 30, 35, 42, 50, 60, 70, 85, 100, 120, 140, 170, 200, 240, 280, 340, 400];

/// Seconds without Ctrl+wheel input after which part of a notch turned so far is forgotten.
const WHEEL_ZOOM_IDLE: f64 = 0.75;

/// Ends a wheel "touch" that still carries Ctrl/Cmd when a wheel event without it comes in, so
/// the wheel scrolls again once Ctrl is released (#2213).
///
/// On Wayland winit starts a touch for a high-resolution wheel and never ends it; while in a
/// touch egui keeps every modifier it has seen, so one Ctrl+wheel turn made each later turn zoom.
/// `ctrl_wheel` remembers between frames whether the current touch has seen Ctrl/Cmd.
pub(crate) fn end_stuck_ctrl_wheel(events: &mut Vec<egui::Event>, ctrl_wheel: &mut bool) {
    let mut out = Vec::with_capacity(events.len());
    for e in events.drain(..) {
        if let egui::Event::MouseWheel { unit, source, phase, modifiers, .. } = &e {
            let ctrl = modifiers.ctrl || modifiers.command;
            match phase {
                egui::TouchPhase::Start => *ctrl_wheel = ctrl,
                egui::TouchPhase::Move if ctrl => *ctrl_wheel = true,
                egui::TouchPhase::Move if *ctrl_wheel => {
                    out.push(egui::Event::MouseWheel {
                        unit: *unit,
                        source: *source,
                        delta: egui::Vec2::ZERO,
                        phase: egui::TouchPhase::End,
                        modifiers: *modifiers,
                    });
                    *ctrl_wheel = false;
                }
                egui::TouchPhase::Move => {}
                egui::TouchPhase::End | egui::TouchPhase::Cancel => *ctrl_wheel = false,
            }
        }
        out.push(e);
    }
    *events = out;
}

/// The zoom one Ctrl+wheel notch goes to from `zoom`: the next step on [`WHEEL_ZOOM_LADDER`] in
/// that direction, skipping a step less than 5% away (121% out goes to 100%, not 120%), but never
/// 100% or the 10% / 400% limits (99% or 101% towards 100% goes to 100%).
pub fn wheel_zoom_step(zoom: u16, zoom_in: bool) -> u16 {
    let zoom = zoom.clamp(10, 400);
    let z = u32::from(zoom);
    let far = |l: u32| if zoom_in { l * 100 >= z * 105 } else { l * 105 <= z * 100 };
    let mut ahead = WHEEL_ZOOM_LADDER.iter().copied().filter(|&l| if zoom_in { l > zoom } else { l < zoom }).collect::<Vec<_>>();
    if !zoom_in {
        ahead.reverse();
    }
    let limit = ahead.last().copied().unwrap_or(zoom);
    ahead.into_iter().find(|&l| l == 100 || far(u32::from(l))).unwrap_or(limit)
}

/// One frame of the zoom gliding from `from` to `to` percent: the share `t` (0–1) of the way,
/// measured as a ratio so zooming in and out feel alike, and at least one percent, so it arrives.
pub fn zoom_glide_step(from: u16, to: u16, t: f32) -> u16 {
    let (f, g) = (f32::from(from.max(1)), f32::from(to.max(1)));
    let next = (f * (g / f).powf(t.clamp(0.0, 1.0))).round();
    let next = if next.is_finite() { next.clamp(f32::from(from.min(to)), f32::from(from.max(to))) as u16 } else { to };
    match (next == from, from.cmp(&to)) {
        (true, std::cmp::Ordering::Less) => from + 1,
        (true, std::cmp::Ordering::Greater) => from - 1,
        _ => next,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Drag {
    #[default]
    None,
    Select,
    Rows(u32),
    Cols(u32),
    /// Point mode over the row headers: the formula's reference runs from this row to the pointer.
    PointRows(u32),
    /// Point mode over the column headers: the formula's reference runs from this column to the pointer.
    PointCols(u32),
    /// Reordering one contiguous whole-column selection by its header.
    MoveCols {
        source: RangeRef,
        before: Option<u32>,
    },
    /// `to`: the previewed size once the pointer moved. Only the dragged line changes while the
    /// button is held; the release applies the size to every selected line (Excel).
    ResizeCol {
        col: u32,
        start: f32,
        orig: f32,
        to: Option<f32>,
    },
    ResizeRow {
        row: u32,
        start: f32,
        orig: f32,
        to: Option<f32>,
    },
    /// Dragging the fill handle; `menu` when the right button drags it (the fill menu opens on release).
    Fill {
        target: Option<RangeRef>,
        menu: bool,
    },
    /// Dragging a freeze handle: `cols` for the column bar, `to` the line count it would freeze.
    Freeze {
        cols: bool,
        to: Option<u32>,
    },
    /// Moving the selection by its border (cut & paste).
    Move {
        grab: CellRef,
        to: Option<CellRef>,
    },
    /// Moving a floating object, or resizing it from one of its eight handles.
    Object {
        obj: gridcraft_engine::model::ObjRef,
        start: Pos2,
        orig: (CellRef, f32, f32, f32, f32),
        handle: Option<crate::objects::Handle>,
        /// This drag has made its undo step; later frames merge into it, and never into the
        /// step of an earlier drag.
        stepped: bool,
    },
    /// A crop handle of a picture in crop mode (`picture_crop`), or the picture inside its frame.
    Crop {
        id: u32,
        handle: u8,
        start: Pos2,
        frame: crate::picture_crop::Frame,
        crop: [f32; 4],
        /// This drag has made its undo step; later frames merge into it.
        stepped: bool,
    },
    /// Turning a shape about the centre of `rect` (its screen rect as the drag began).
    Rotate {
        obj: gridcraft_engine::model::ObjRef,
        rect: Rect,
        stepped: bool,
    },
    /// Dragging a corner of the selected chart's values outline (#4389): `to` is the previewed
    /// block, which the release gives the chart.
    ChartData {
        chart: u32,
        orig: RangeRef,
        corner: crate::objects::Handle,
        to: Option<RangeRef>,
    },
}

/// The fill a left-drag of the handle just made, which the Auto Fill Options button can redo
/// another way. It only applies while nothing else changed the workbook (`revision`) and the
/// filled cells are still selected.
#[derive(Clone, Debug, PartialEq)]
pub struct FillTag {
    pub src: RangeRef,
    pub target: RangeRef,
    pub uid: u64,
    pub sheet: usize,
    pub revision: u64,
    pub undo_len: usize,
}

/// Trace Precedents, Trace Dependents and Trace Error arrows: they stay on the cells they were
/// traced from while the selection moves. They go away when anything but a zoom changes the
/// workbook (`revision`): Excel removes them on edits to the traced formula and on inserted,
/// deleted or moved cells, this also on a new value in a precedent.
pub struct Trace {
    pub uid: u64,
    pub revision: u64,
    pub arrows: Vec<TraceArrow>,
}

/// One trace arrow, from a cell or range (boxed) to a cell, each on its sheet. An arrow is drawn
/// on a sheet that holds both its ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TraceArrow {
    pub from: (usize, RangeRef),
    pub to: (usize, RangeRef),
    pub kind: TraceKind,
    /// 1 for the arrows touching the traced cell, 2 for the next level a repeated trace adds, …
    pub level: u32,
}

/// What drew a trace arrow: Remove Precedent / Dependent Arrows take away only their own kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraceKind {
    Precedent,
    Dependent,
    /// A link between two cells showing the error Trace Error follows, drawn in the error colour.
    Error,
}

impl TraceKind {
    fn name(self) -> &'static str {
        match self {
            TraceKind::Precedent => "precedent",
            TraceKind::Dependent => "dependent",
            TraceKind::Error => "error",
        }
    }
}

impl Trace {
    /// The arrows of a trace of the active cell, from the command's result: `{"sheet", "range"}`
    /// precedents (Trace Precedents), `{"sheet", "cell"}` dependents (Trace Dependents), or
    /// `{"arrows": [{"from", "to", "kind"}]}` (Trace Error). Ends on a sheet the workbook no
    /// longer has are left out.
    pub fn new(app: &SheetApp, result: serde_json::Value) -> Option<Trace> {
        let d = app.session.active()?;
        let arrows = Trace::arrows_of(app, d.selection.active, &result, 1);
        Some(Trace { uid: d.uid, revision: d.revision, arrows })
    }

    /// The arrows of a trace of `cell` on the active sheet (see [`Trace::new`]), at `level`.
    /// Trace Error's arrows that aren't error links are precedent arrows.
    fn arrows_of(app: &SheetApp, cell: CellRef, result: &serde_json::Value, level: u32) -> Vec<TraceArrow> {
        let Some(d) = app.session.active() else { return Vec::new() };
        let traced = (d.wb.active_sheet(), RangeRef::new(cell, cell));
        let end = |v: &serde_json::Value| {
            let sheet = match v["sheet"].as_str() {
                Some(name) => d.wb.sheet_index(name)?,
                None => traced.0,
            };
            Some((sheet, RangeRef::parse(v["range"].as_str().or(v["cell"].as_str())?)?))
        };
        match result.get("arrows").and_then(|a| a.as_array()) {
            Some(list) => list
                .iter()
                .filter_map(|a| {
                    let kind = if a["kind"] == "error" { TraceKind::Error } else { TraceKind::Precedent };
                    Some(TraceArrow { from: end(&a["from"])?, to: end(&a["to"])?, kind, level })
                })
                .collect(),
            None => result
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|it| {
                    let (from, to, kind) =
                        if it.get("range").is_some() { (end(it)?, traced, TraceKind::Precedent) } else { (traced, end(it)?, TraceKind::Dependent) };
                    Some(TraceArrow { from, to, kind, level })
                })
                .collect(),
        }
    }

    /// Whether this trace belongs to the active document as it is now (the arrows are drawn).
    fn is_current(&self, app: &SheetApp) -> bool {
        app.session.active().is_some_and(|d| d.uid == self.uid && d.revision == self.revision)
    }

    /// Adds `arrows`, leaving out those already shown (the same ends and kind).
    fn add(&mut self, arrows: Vec<TraceArrow>) {
        for a in arrows {
            match self.arrows.iter_mut().find(|b| b.from == a.from && b.to == a.to && b.kind == a.kind) {
                Some(b) => b.level = b.level.min(a.level),
                None => self.arrows.push(a),
            }
        }
    }

    /// The active document's uid and revision, to hand [`Trace::keep_through_zoom`] after a zoom.
    pub fn key(app: &SheetApp) -> Option<(u64, u64)> {
        app.session.active().map(|d| (d.uid, d.revision))
    }

    /// Zooming changes the workbook (its revision) but moves no cell: arrows that were shown
    /// before a zoom stay after it, as in Excel (#3097). `before` is [`Trace::key`] from then.
    pub fn keep_through_zoom(app: &mut SheetApp, before: Option<(u64, u64)>) {
        let now = Trace::key(app);
        if let Some(t) = app.grid.trace.as_mut()
            && before == Some((t.uid, t.revision))
            && let Some((uid, revision)) = now
            && uid == t.uid
        {
            t.revision = revision;
        }
    }
}

/// The entries of an open list-validation dropdown, read within the list search budget
/// ([`gridcraft_engine::cmd::data::LIST_SOURCE_BUDGET`]).
pub struct ListPickerItems {
    /// The workbook version they were read from: any edit makes a new one.
    pub(crate) wb: std::sync::Arc<Workbook>,
    pub(crate) sheet: usize,
    pub(crate) cell: CellRef,
    pub source: gridcraft_engine::cmd::data::ListSource,
}

#[derive(Default)]
pub struct GridState {
    /// The active sheet's line positions and outlines, kept with a weak reference to the sheet
    /// they were built from: while it still upgrades to the very sheet shown, the sheet hasn't
    /// changed (every change goes through `Arc::make_mut`, which moves or copies a sheet that
    /// has a weak reference to it), so they still hold.
    pub(crate) lines: Option<(std::sync::Weak<Sheet>, geo::SheetLines)>,
    /// The conditional formatting statistics (minimum, maximum, percentiles, duplicates) of the
    /// active sheet's rules, kept the same way: they are read from that sheet's cells alone.
    pub(crate) cf: Option<(std::sync::Weak<Sheet>, CfCache)>,
    pub drag: Drag,
    /// The pacing of a cell-selection drag that auto-scrolls past the data (cleared on release).
    pub(crate) select_brake: Option<select_brake::SelectBrake>,
    /// The modifier keys held during the last frame's object drag (Shift, Ctrl/Cmd, Alt).
    pub drag_mods: crate::objects::DragMods,
    /// A header-boundary resize drag: the workbook as it was when the drag began. The drag's own
    /// undo entries are the ones from the first entry that snapshots it; earlier edits with the
    /// same label are not the drag's to merge or cancel.
    pub resize_base: Option<Arc<Workbook>>,
    /// The redo stack when that drag began; Esc puts it back (the preview commands clear it).
    pub resize_redo: Vec<gridcraft_engine::HistoryEntry>,
    pub ensure_visible: bool,
    /// With `ensure_visible`: scroll to the moving end of the selection instead of the active cell
    /// (Shift/Ctrl+Shift+arrows keep the active cell on the anchor while the far corner moves).
    pub reveal_moving_end: bool,
    /// With `ensure_visible`: the cell an arrow or paging key moved from (the moving end when
    /// extending), set only by those keys. A move from the scrolled rows or columns into the
    /// frozen ones scrolls them back to their top or left.
    pub reveal_from: Option<CellRef>,
    pub last_title: Option<String>,
    pub drag_select: bool,
    pub rect: Option<Rect>,
    pub cells_rect: Option<Rect>,
    /// Column and row of the clicked header cell, and where to open the menu.
    pub filter_menu: Option<(u32, u32, Pos2)>,
    /// Pending popup edits travel with this window and are dropped when its menu or window closes.
    pub filter_checks: Option<Vec<gridcraft_engine::cmd::data::FilterChoice>>,
    pub filter_search: String,
    pub filter_buttons: Vec<egui::Id>,
    pub context_menu: Option<Pos2>,
    /// The frame a right-click opened `context_menu` in: that click's own press doesn't close it.
    pub context_menu_frame: u64,
    /// After a right-drag of the fill handle: the source, the dragged range and where to open the menu.
    pub fill_menu: Option<(RangeRef, RangeRef, Pos2)>,
    /// The trends the fill menu lists, cached per (doc uid, revision, sheet, source, dragged range):
    /// finding them reads every source cell.
    pub fill_menu_trends: Option<FillTrendsCache>,
    /// After a left-drag of the fill handle: the Auto Fill Options button beside the filled cells.
    pub fill_tag: Option<FillTag>,
    /// Copied cells just pasted through the shared UI paste entry point.
    pub paste_tag: Option<paste_options::PasteTag>,
    /// The right-clicked chart, picture, shape or slicer: where to open its menu, its kind and id.
    pub object_menu: Option<(Pos2, &'static str, u32)>,
    pub marching_phase: f32,
    /// The selection outline on its way to a new selection.
    pub glide: crate::selection_glide::SelectionGlide,
    pub last_click: Option<(CellRef, f64)>,
    /// The cell a primary press selected when the button went down; its release still follows a
    /// link, toggles a checkbox or counts toward a double-click.
    pub press_cell: Option<CellRef>,
    /// The Ctrl/Cmd press on `press_cell` took cells out of the selection: moving the pointer
    /// afterwards does not turn it into a selection drag.
    pub press_deselected: bool,
    pub hover_cell: Option<CellRef>,
    pub last_autosave: f64,
    pub last_border: String,
    pub last_fill: String,
    pub last_font_color: String,
    pub trace: Option<Trace>,
    pub renaming_tab: Option<usize>,
    pub rename_text: String,
    pub list_picker: Option<CellRef>,
    /// The open dropdown's entries, read once for the workbook, sheet and cell they came from, so
    /// an open list doesn't read its source again every frame.
    pub list_picker_items: Option<ListPickerItems>,
    /// Open task pane: comments, watch, selection, formatChart.
    pub pane: Option<String>,
    /// Ink stroke being drawn (sheet points).
    pub ink: Vec<[f32; 2]>,
    /// Page ranges for Page Break Preview, cached per (doc uid, revision, sheet).
    pub pages: Option<PagesCache>,
    /// The PivotTable Fields pane's `pivot.fields` answer, cached per (doc uid, revision, pivot):
    /// it scans the whole source list, far too slow to repeat every frame (#2113).
    pub pivot_fields: Option<((u64, u64, String), serde_json::Value)>,
    /// The cells of a PivotTable report where the cell menu offers Show Details, relative to the
    /// report's top-left and cached per (doc uid, revision, sheet, pivot): finding them computes
    /// the whole report. `None` when the report can't be computed or is out of date: every cell
    /// of it offers Show Details, and running it says why.
    pub show_details_cells: Option<DetailsCache>,
    pub header_menu: Option<(Pos2, bool)>,
    /// Quick Analysis button and popup (Ctrl+Q).
    pub quick_analysis: crate::quick_analysis::State,
    /// Page Layout view pagination, cached per (doc uid, revision, sheet, rows, columns).
    pub paper: Option<crate::paper_view::PaperCache>,
    /// Normal view's page breaks: row and column page bands, cached per (doc uid, revision, sheet).
    pub page_breaks: Option<PageBreaksCache>,
    /// Header or footer being edited in place (Page Layout view).
    pub hf_edit: Option<crate::paper_view::HfEdit>,
    /// A page margin being dragged on a ruler (Page Layout view); committed on release.
    pub ruler_drag: Option<crate::paper_view::RulerDrag>,
    /// File > Print: Show Margins is on. Lasts for the session; not saved in the file.
    pub print_show_margins: bool,
    /// File > Print: the margin guide being dragged on the preview and its value (inches).
    pub print_margin_drag: Option<(crate::paper_view::Edge, f32)>,
    /// Insert › Header & Footer: start editing the first page's header once Page Layout view is up.
    pub hf_start: bool,
    /// The grid geometry of the last frame (hit-testing for agents and tests).
    pub geo: Option<Geo>,
    /// A form control being worked with the pointer.
    pub control: Option<crate::form_controls::Gesture>,
    /// The form control that takes the arrow keys (the one last worked).
    pub focused_control: Option<u32>,
    /// The drop-down whose list is open.
    pub drop_open: Option<u32>,
    /// Insert › Controls: the kind a click or drag on the grid places, and where the drag began
    /// (logical position).
    pub placing: Option<gridcraft_engine::model::ControlKind>,
    pub place_start: Option<Pos2>,
    /// The horizontal scrollbar's track in the sheet tab bar (hit-testing for tests).
    pub hscroll: Option<Rect>,
    /// The handle between the sheet tabs and the horizontal scrollbar (hit-testing for tests).
    pub tab_split: Option<Rect>,
    /// The share of the tab bar each workbook's tabs (and New sheet) take after the handle was
    /// dragged, by document uid. A workbook without one gives its tabs up to 60%.
    pub tab_shares: std::collections::HashMap<u64, f32>,
    /// Ctrl+wheel zoom in progress (see [`WheelZoom`]).
    pub wheel_zoom: Option<WheelZoom>,
    /// A one-finger touch drag in progress: it pans the sheet instead of selecting.
    pub touch_pan: bool,
    /// F8 Extend Selection or Shift+F8 Add or Remove Selection mode (see [`SelectionMode`]).
    pub selection_mode: SelectionMode,
    /// End mode (End pressed): the next arrow / Shift+arrow / Home jumps like its Ctrl form, once.
    pub end_mode: bool,
    /// Add mode: the last area is the cell an arrow key moved to, not yet extended, so the next
    /// arrow moves it again instead of keeping it.
    pub add_pending: Option<RangeRef>,
    /// Add mode header drag: the areas kept from before the drag, which the dragged range joins.
    pub header_drag_base: Vec<String>,
    /// What the macro step editor shows on the grid (Check, debugging).
    pub macro_overlay: Option<crate::macro_editor::MacroOverlay>,
}

/// Excel's keyboard selection modes, shown in the status bar. In Extend mode (F8) arrow keys and
/// clicks extend from the anchor as if Shift were held. In Add mode (Shift+F8) arrow keys move the
/// active cell without dropping the selected areas, Shift+arrows grow a new area from there, and a
/// click adds an area (or removes one already selected) as Ctrl+click does. Esc, the same key
/// again, or editing a cell turns the mode off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectionMode {
    #[default]
    Off,
    Extend,
    Add,
}

impl SelectionMode {
    /// The id the `ui.selectionMode` command takes and returns.
    pub fn id(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Extend => "extend",
            Self::Add => "add",
        }
    }

    pub fn parse(id: &str) -> Option<Self> {
        match id.trim().to_ascii_lowercase().as_str() {
            "off" | "none" => Some(Self::Off),
            "extend" => Some(Self::Extend),
            "add" => Some(Self::Add),
            _ => None,
        }
    }

    /// The status bar text (an i18n catalog key), when the mode shows one.
    pub fn status_text(self) -> Option<&'static str> {
        match self {
            Self::Off => None,
            Self::Extend => Some("Extend Selection"),
            Self::Add => Some("Add or Remove Selection"),
        }
    }
}

impl GridState {
    /// Turns `mode` on, or off when it is already on (F8 / Shift+F8); the other mode ends.
    pub fn toggle_selection_mode(&mut self, mode: SelectionMode) {
        self.set_selection_mode(if self.selection_mode == mode { SelectionMode::Off } else { mode });
    }

    pub fn set_selection_mode(&mut self, mode: SelectionMode) {
        self.selection_mode = mode;
        self.add_pending = None;
    }
}

/// Ctrl+wheel zoom for one (doc uid, sheet). egui eases a notch in over several frames and
/// fine-grained wheels send parts of one, so the turning is counted in notches, and each whole
/// notch steps [`WHEEL_ZOOM_LADDER`]. With animations on the zoom then glides to that step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WheelZoom {
    pub place: (u64, usize),
    /// Turned so far towards the next step, in notches (+ in, − out).
    pub notches: f32,
    /// When `notches` last changed.
    pub time: f64,
    /// The step the zoom is gliding to, and the percentage set last on the way.
    pub glide: Option<(u16, u16)>,
}

impl WheelZoom {
    /// The state for `place` showing `zoom` percent: fresh for another document or sheet, and
    /// without its glide if the zoom was changed some other way since the glide set it.
    fn at(app: &SheetApp, place: (u64, usize), zoom: u16, now: f64) -> WheelZoom {
        let mut w = app.grid.wheel_zoom.filter(|w| w.place == place).unwrap_or(WheelZoom { place, notches: 0.0, time: now, glide: None });
        if w.glide.is_some_and(|(_, shown)| shown != zoom) {
            w.glide = None;
        }
        w
    }
}

/// Row and column heading labels grow with the zoom as the cells do, as in Excel (at 400% the
/// labels are four times their 100% size), and never get smaller than a readable 8.5 points.
pub(crate) fn heading_font_size(zoom: f32) -> f32 {
    (11.5 * (zoom / DISPLAY_SCALE)).max(8.5)
}

#[cfg(test)]
mod tests;

impl SheetApp {
    /// Formulas › Trace Precedents on the active cell; again on a traced cell, the next level.
    pub fn trace_precedents(&mut self) {
        self.trace_level(TraceKind::Precedent);
    }

    /// Formulas › Trace Dependents on the active cell; again on a traced cell, the next level.
    pub fn trace_dependents(&mut self) {
        self.trace_level(TraceKind::Dependent);
    }

    /// Error Checking › Trace Error on the active cell: its arrows join the ones shown. A cell
    /// without an error, or one its error starts in without references, has none.
    pub fn trace_error(&mut self) {
        let _ = self.try_trace_error();
    }

    /// [`Self::trace_error`], with the command's error for callers that show it.
    pub(crate) fn try_trace_error(&mut self) -> Result<(), String> {
        let Some(active) = self.session.active().map(|d| d.selection.active) else { return Ok(()) };
        let r = self.run("formulas.traceError", json!({}))?;
        let arrows = Trace::arrows_of(self, active, &r, 1);
        self.add_trace_arrows(arrows);
        Ok(())
    }

    /// Formulas › Remove Arrows: every tracer arrow.
    pub fn remove_arrows(&mut self) {
        self.grid.trace = None;
    }

    /// Remove Arrows › Remove Precedent Arrows: the deepest level of precedent arrows.
    pub fn remove_precedent_arrows(&mut self) {
        self.remove_trace_level(TraceKind::Precedent);
    }

    /// Remove Arrows › Remove Dependent Arrows: the deepest level of dependent arrows.
    pub fn remove_dependent_arrows(&mut self) {
        self.remove_trace_level(TraceKind::Dependent);
    }

    /// The tracer arrows on the active sheet as `"{from}->{to} {kind} {level}"`, sorted.
    pub fn trace_arrows(&self) -> Vec<String> {
        let (Some(t), Some(d)) = (&self.grid.trace, self.session.active()) else { return Vec::new() };
        if !t.is_current(self) {
            return Vec::new();
        }
        let si = d.wb.active_sheet();
        let mut v: Vec<String> = t
            .arrows
            .iter()
            .filter(|a| a.from.0 == si && a.to.0 == si)
            .map(|a| format!("{}->{} {} {}", a.from.1.a1(), a.to.1.a1(), a.kind.name(), a.level))
            .collect();
        v.sort();
        v
    }

    /// Adds `arrows` to the trace shown, or starts one (a stale trace's arrows go first).
    fn add_trace_arrows(&mut self, arrows: Vec<TraceArrow>) {
        if arrows.is_empty() {
            return;
        }
        if !self.grid.trace.as_ref().is_some_and(|t| t.is_current(self)) {
            let Some(d) = self.session.active() else { return };
            self.grid.trace = Some(Trace { uid: d.uid, revision: d.revision, arrows: Vec::new() });
        }
        if let Some(t) = self.grid.trace.as_mut() {
            t.add(arrows);
        }
    }

    /// Trace Precedents (`kind` Precedent) or Trace Dependents (Dependent) of the active cell: the
    /// first level, or when arrows of that kind already lead into (out of) it, the level after
    /// the deepest one in that chain. A boxed range is not traced further.
    fn trace_level(&mut self, kind: TraceKind) {
        let Some(d) = self.session.active() else { return };
        let (sheet, active) = (d.wb.active_sheet(), d.selection.active);
        let command = if kind == TraceKind::Precedent { "formulas.tracePrecedents" } else { "formulas.traceDependents" };
        let shown: Vec<TraceArrow> = match &self.grid.trace {
            Some(t) if t.is_current(self) => t.arrows.iter().filter(|a| a.kind == kind).copied().collect(),
            _ => Vec::new(),
        };
        // The traced end of an arrow (`to` for precedents) and the end the next level starts at.
        let ends = |a: &TraceArrow| if kind == TraceKind::Precedent { (a.to, a.from) } else { (a.from, a.to) };
        let cell = |(si, r): (usize, RangeRef)| (si == sheet && r.is_single()).then_some(r.start);
        // Walk the chain from the active cell outwards a level at a time, each cell once: the
        // deepest level and the cells its arrows start the next one at.
        let mut seen = std::collections::HashSet::from([active]);
        let mut frontier = seen.clone();
        let (mut depth, mut deepest) = (0u32, Vec::new());
        while !frontier.is_empty() {
            let next: Vec<Option<CellRef>> =
                shown.iter().filter(|a| cell(ends(a).0).is_some_and(|c| frontier.contains(&c))).map(|a| cell(ends(a).1)).collect();
            if next.is_empty() {
                break;
            }
            depth = depth.saturating_add(1);
            deepest = next.into_iter().flatten().collect();
            frontier = deepest.iter().copied().filter(|c| seen.insert(*c)).collect();
        }
        let mut found = Vec::new();
        if depth == 0 {
            if let Ok(r) = self.run(command, json!({"cell": active.a1()})) {
                found = Trace::arrows_of(self, active, &r, 1);
            }
        } else {
            deepest.sort();
            deepest.dedup();
            for c in deepest {
                // A cell already traced has its arrows shown.
                if shown.iter().any(|a| cell(ends(a).0) == Some(c)) {
                    continue;
                }
                if let Ok(r) = self.run(command, json!({"cell": c.a1()})) {
                    found.extend(Trace::arrows_of(self, c, &r, depth.saturating_add(1)));
                }
            }
        }
        self.add_trace_arrows(found);
    }

    /// Removes the arrows of `kind` at the deepest level shown.
    fn remove_trace_level(&mut self, kind: TraceKind) {
        let current = self.grid.trace.as_ref().is_some_and(|t| t.is_current(self));
        if let Some(t) = self.grid.trace.as_mut().filter(|_| current)
            && let Some(top) = t.arrows.iter().filter(|a| a.kind == kind).map(|a| a.level).max()
        {
            t.arrows.retain(|a| a.kind != kind || a.level != top);
        }
        if !current || self.grid.trace.as_ref().is_some_and(|t| t.arrows.is_empty()) {
            self.grid.trace = None;
        }
    }
}
