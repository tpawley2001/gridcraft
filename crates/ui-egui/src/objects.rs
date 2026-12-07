//! Selecting, resizing, deleting and opening floating objects (charts, pictures, shapes,
//! equations and slicers). Painting and hit-testing live in `chartview`.

use egui::{CursorIcon, Pos2, Rect, Vec2};
use gridcraft_engine::core::{MAX_COLS, MAX_ROWS};
use gridcraft_engine::model::{ObjKind, ObjRef, ShapeKind, Sheet};
use serde_json::json;

use crate::SheetApp;

/// One of the eight resize handles on a selected object's frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    TopLeft,
    Top,
    TopRight,
    Left,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

impl Handle {
    pub const ALL: [Handle; 8] =
        [Handle::TopLeft, Handle::Top, Handle::TopRight, Handle::Left, Handle::Right, Handle::BottomLeft, Handle::Bottom, Handle::BottomRight];

    /// Which edges the handle moves: -1 the left or top edge, 1 the right or bottom edge, 0 neither.
    pub fn sides(self) -> (i8, i8) {
        match self {
            Handle::TopLeft => (-1, -1),
            Handle::Top => (0, -1),
            Handle::TopRight => (1, -1),
            Handle::Left => (-1, 0),
            Handle::Right => (1, 0),
            Handle::BottomLeft => (-1, 1),
            Handle::Bottom => (0, 1),
            Handle::BottomRight => (1, 1),
        }
    }

    /// Where the handle sits on `r`.
    pub fn pos(self, r: Rect) -> Pos2 {
        let (sx, sy) = self.sides();
        let x = match sx {
            -1 => r.left(),
            1 => r.right(),
            _ => r.center().x,
        };
        let y = match sy {
            -1 => r.top(),
            1 => r.bottom(),
            _ => r.center().y,
        };
        Pos2::new(x, y)
    }

    /// The pointer shape over the handle (on a right-to-left sheet the diagonals swap, as the
    /// frame is mirrored on screen).
    pub fn cursor(self, rtl: bool) -> CursorIcon {
        match self {
            Handle::TopLeft | Handle::BottomRight if !rtl => CursorIcon::ResizeNwSe,
            Handle::TopRight | Handle::BottomLeft if rtl => CursorIcon::ResizeNwSe,
            Handle::TopLeft | Handle::BottomRight | Handle::TopRight | Handle::BottomLeft => CursorIcon::ResizeNeSw,
            Handle::Left | Handle::Right => CursorIcon::ResizeHorizontal,
            Handle::Top | Handle::Bottom => CursorIcon::ResizeVertical,
        }
    }
}

/// The handle of `r` under `p`: the nearest one within reach. Corners reach further than edge
/// midpoints, and the reach shrinks on small objects so that their middle still moves them.
pub fn handle_at(r: Rect, p: Pos2) -> Option<Handle> {
    let small = r.width().min(r.height());
    Handle::ALL
        .into_iter()
        .map(|h| {
            let (sx, sy) = h.sides();
            let reach = if sx != 0 && sy != 0 { 10.0f32 } else { 7.0 }.min((small / 3.0).max(4.0));
            (h, (h.pos(r) - p).length(), reach)
        })
        .filter(|(_, d, reach)| d <= reach)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(h, ..)| h)
}

/// The smallest size (points) a resize leaves: lines and arrows may lie flat, every other object
/// keeps some body.
pub fn min_size(sh: &Sheet, o: ObjRef) -> Vec2 {
    let flat = o.kind == ObjKind::Shape && sh.shapes.iter().any(|s| s.id == o.id && matches!(s.kind, ShapeKind::Line | ShapeKind::Arrow));
    if flat { Vec2::new(1.0, 0.0) } else { Vec2::new(8.0, 8.0) }
}

/// The sheet-point rectangle `[x0, y0, x1, y1]` after dragging `handle` by `d` points. Only the
/// grabbed edges move; they never cross the opposite edge (each keeps `min` from it) or leave
/// the sheet's top-left corner.
pub fn resized(orig: [f32; 4], handle: Handle, d: Vec2, min: Vec2) -> [f32; 4] {
    let [mut x0, mut y0, mut x1, mut y1] = orig;
    let (sx, sy) = handle.sides();
    match sx {
        -1 => x0 = (x0 + d.x).min(x1 - min.x).max(0.0),
        1 => x1 = (x1 + d.x).max(x0 + min.x),
        _ => {}
    }
    match sy {
        -1 => y0 = (y0 + d.y).min(y1 - min.y).max(0.0),
        1 => y1 = (y1 + d.y).max(y0 + min.y),
        _ => {}
    }
    [x0, y0, x1, y1]
}

/// Modifier keys held while dragging an object: Shift keeps the proportions (corner handles),
/// Ctrl keeps the centre, Alt lines the moved edges up with cell gridlines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DragMods {
    pub keep_ratio: bool,
    pub from_center: bool,
    pub snap_to_cells: bool,
}

/// `resized` with the drag's modifier keys applied: Shift keeps the proportions on a corner
/// handle, Ctrl moves the opposite edge the other way so the centre stays put.
pub fn resized_with(orig: [f32; 4], handle: Handle, d: Vec2, min: Vec2, mods: DragMods) -> [f32; 4] {
    if !mods.from_center && !mods.keep_ratio {
        return resized(orig, handle, d, min);
    }
    let [x0, y0, x1, y1] = orig;
    let (w, h) = ((x1 - x0).max(0.0), (y1 - y0).max(0.0));
    let (sx, sy) = handle.sides();
    let corner = sx != 0 && sy != 0;
    // The unconstrained size the grabbed edges ask for. From the centre the opposite edge moves
    // the other way by the same amount, so the size changes by twice the pointer travel.
    let mult = if mods.from_center { 2.0 } else { 1.0 };
    let mut nw = if sx == 0 { w } else { (w + f32::from(sx) * d.x * mult).max(0.0) };
    let mut nh = if sy == 0 { h } else { (h + f32::from(sy) * d.y * mult).max(0.0) };
    if mods.keep_ratio && corner {
        let mut s = 0.0f32;
        if w > 0.0 {
            s = s.max(nw / w);
        }
        if h > 0.0 {
            s = s.max(nh / h);
        }
        if w > 0.0 {
            s = s.max(min.x / w);
        }
        if h > 0.0 {
            s = s.max(min.y / h);
        }
        (nw, nh) = (w * s, h * s);
    }
    if mods.from_center {
        // The centre stays; the size keeps `min` and the top-left stays on the sheet.
        let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        let half_w = (nw / 2.0).max(min.x / 2.0).min(cx.max(0.0));
        let half_h = (nh / 2.0).max(min.y / 2.0).min(cy.max(0.0));
        return [cx - half_w, cy - half_h, cx + half_w, cy + half_h];
    }
    // Anchored at the edge opposite the handle; an edge the handle does not move stays put.
    let (mut nx0, mut nx1) = (x0, x1);
    if sx < 0 {
        nx0 = (x1 - nw).min(x1 - min.x).max(0.0);
    } else if sx > 0 {
        nx1 = (x0 + nw).max(x0 + min.x);
    }
    let (mut ny0, mut ny1) = (y0, y1);
    if sy < 0 {
        ny0 = (y1 - nh).min(y1 - min.y).max(0.0);
    } else if sy > 0 {
        ny1 = (y0 + nh).max(y0 + min.y);
    }
    [nx0, ny0, nx1, ny1]
}

/// The nearest gridline to `v` among the lines `line(i)` for `i` in `0..=count`, ties going to
/// the lower line. `index_at` gives the line containing `v`.
fn nearest_line(v: f32, count: u32, line: impl Fn(u32) -> f64, index_at: impl Fn(f32) -> u32) -> f32 {
    let at = |i: u32| line(i) as f32;
    let i = index_at(v).min(count);
    let (lo, hi) = (i, i.saturating_add(1).min(count));
    let (a, b) = (at(lo), at(hi));
    if (v - a).abs() <= (b - v).abs() { a } else { b }
}

/// Snaps a moved (`handle` = None) or resized rectangle to the nearest cell gridlines. A move
/// keeps its size; a resize snaps only the edges the handle moves, and keeps an edge unsnapped
/// when snapping it would leave less than a point of size.
pub fn snap_to_cells(sh: &Sheet, r: [f32; 4], handle: Option<Handle>) -> [f32; 4] {
    let (cols, rows) = (MAX_COLS - 1, MAX_ROWS - 1);
    let x = |v: f32| nearest_line(v, cols, |c| sh.col_left(c), |v| sh.col_at(f64::from(v)));
    let y = |v: f32| nearest_line(v, rows, |row| sh.row_top(row), |v| sh.row_at(f64::from(v)));
    let [x0, y0, x1, y1] = r;
    let Some(handle) = handle else {
        let (nx0, ny0) = (x(x0), y(y0));
        return [nx0, ny0, nx0 + (x1 - x0), ny0 + (y1 - y0)];
    };
    let (sx, sy) = handle.sides();
    let mut out = r;
    if sx < 0 {
        let v = x(x0);
        if x1 - v >= 1.0 {
            out[0] = v;
        }
    } else if sx > 0 {
        let v = x(x1);
        if v - x0 >= 1.0 {
            out[2] = v;
        }
    }
    if sy < 0 {
        let v = y(y0);
        if y1 - v >= 1.0 {
            out[1] = v;
        }
    } else if sy > 0 {
        let v = y(y1);
        if v - y0 >= 1.0 {
            out[3] = v;
        }
    }
    out
}

/// What double-clicking an object opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenAction {
    /// Edit a text box's text in place (`text_box.rs`).
    EditText(u32),
    /// The Format Chart pane.
    FormatChart(u32),
    /// A form control's editor: a button's text, else Format Control.
    EditControl(u32),
    /// The equation editor.
    EditEquation(u32),
    /// Nothing beyond selecting it.
    Select,
}

pub fn open_action(sh: &Sheet, o: ObjRef) -> OpenAction {
    match o.kind {
        ObjKind::Chart => OpenAction::FormatChart(o.id),
        ObjKind::Equation => OpenAction::EditEquation(o.id),
        ObjKind::Shape if sh.shapes.iter().any(|s| s.id == o.id && matches!(s.kind, ShapeKind::TextBox | ShapeKind::WordArt)) => {
            OpenAction::EditText(o.id)
        }
        ObjKind::Control => OpenAction::EditControl(o.id),
        ObjKind::Shape | ObjKind::Image | ObjKind::Slicer => OpenAction::Select,
    }
}

impl SheetApp {
    /// The active sheet's objects in stacking order, bottom first: the `arrange.selectionPane` list.
    pub(crate) fn stacking_order(&mut self) -> Vec<ObjRef> {
        let list = self.session.run("arrange.selectionPane", json!({})).unwrap_or(serde_json::Value::Null);
        let items = list.as_array().map(Vec::as_slice).unwrap_or_default();
        items
            .iter()
            .filter_map(|it| {
                let kind = ObjKind::parse(it.get("kind")?.as_str()?)?;
                let id = u32::try_from(it.get("id")?.as_u64()?).ok()?;
                Some(ObjRef::new(kind, id))
            })
            .collect()
    }

    /// Tab / Shift+Tab with an object selected (Excel): selects the next (`forward`) or previous
    /// object in stacking order, wrapping at the ends. The active cell does not move.
    pub(crate) fn cycle_object(&mut self, forward: bool) {
        let order = self.stacking_order();
        let n = order.len();
        if n == 0 {
            return;
        }
        let at = self.selected_object.and_then(|o| order.iter().position(|x| *x == o));
        let next = match at {
            Some(i) if forward => (i + 1) % n,
            Some(i) => (i + n - 1) % n,
            None => 0,
        };
        self.selected_object = order.get(next).copied();
    }

    /// Ctrl+Alt+5 (Excel): selects the bottom object of the stack; nothing on a sheet without objects.
    pub(crate) fn select_first_object(&mut self) {
        if let Some(o) = self.stacking_order().first().copied() {
            self.selected_object = Some(o);
        }
    }

    /// Double-click on an object: selects it and opens what edits it (a text box in place, the
    /// Format Chart pane, the equation editor).
    pub fn open_object(&mut self, o: ObjRef) -> OpenAction {
        self.selected_object = Some(o);
        let action = self.session.active().and_then(|d| d.wb.active()).map_or(OpenAction::Select, |sh| open_action(sh, o));
        match action {
            OpenAction::EditText(id) => {
                self.begin_text_box_edit(id);
            }
            OpenAction::FormatChart(_) => self.grid.pane = Some("formatChart".into()),
            OpenAction::EditControl(id) => crate::control_ui::edit(self, id),
            OpenAction::EditEquation(id) => self.open_dialog("equation", json!({"id": id})),
            OpenAction::Select => {}
        }
        action
    }

    /// The selected object's id when it is a chart (the Chart Design tab and Format Chart pane).
    pub fn selected_chart(&self) -> Option<u32> {
        self.selected_object.filter(|o| o.kind == ObjKind::Chart).map(|o| o.id)
    }

    /// The selected object's id when it is a picture (Picture Format, Crop).
    pub fn selected_image(&self) -> Option<u32> {
        self.selected_object.filter(|o| o.kind == ObjKind::Image).map(|o| o.id)
    }

    /// The selected object's id when it is a shape, text box or WordArt (Shape Format).
    pub fn selected_shape(&self) -> Option<u32> {
        self.selected_object.filter(|o| o.kind == ObjKind::Shape).map(|o| o.id)
    }

    /// Selects the object with id `id` on the active sheet, whatever its kind; `None` (or an id
    /// that is not there) clears the selection.
    pub fn select_object_id(&mut self, id: Option<u32>) {
        self.selected_object = id.and_then(|id| self.session.active().and_then(|d| d.wb.active()).and_then(|sh| sh.object_ref(id)));
    }

    /// The objects selected beside the primary, when they still belong to it: anything that
    /// set or cleared [`SheetApp::selected_object`] since makes them stale.
    fn other_selected(&self) -> &[ObjRef] {
        match (&self.other_objects, self.selected_object) {
            (Some((owner, others)), Some(primary)) if *owner == primary => others,
            _ => &[],
        }
    }

    /// Every selected floating object, the primary ([`SheetApp::selected_object`]) first, then
    /// the others in the order they were added. Empty when nothing is selected.
    pub fn selected_objects(&self) -> Vec<ObjRef> {
        let mut all: Vec<ObjRef> = self.selected_object.into_iter().collect();
        all.extend(self.other_selected().iter().copied().filter(|o| Some(*o) != self.selected_object));
        all
    }

    /// Replaces the whole selection: `list[0]` becomes the primary, the rest the others.
    fn set_selected_objects(&mut self, list: Vec<ObjRef>) {
        let mut it = list.into_iter();
        self.selected_object = it.next();
        let others: Vec<ObjRef> = it.collect();
        self.other_objects = match self.selected_object {
            Some(primary) if !others.is_empty() => Some((primary, others)),
            _ => None,
        };
    }

    /// Selects only `o` (a plain click): the other selected objects are dropped.
    pub(crate) fn select_only_object(&mut self, o: ObjRef) {
        self.set_selected_objects(vec![o]);
    }

    /// Makes `o`, already one of the selected objects, the primary and keeps the others (a drag
    /// on one of several selected objects). An object that is not selected becomes the only one.
    pub(crate) fn make_primary_object(&mut self, o: ObjRef) {
        let mut all = self.selected_objects();
        if !all.contains(&o) {
            all.clear();
        }
        all.retain(|x| *x != o);
        all.insert(0, o);
        self.set_selected_objects(all);
    }

    /// Ctrl+click / Shift+click on a floating object: adds it to the selection as the new
    /// primary, or takes it out when it is already selected (the next one then becomes the
    /// primary). An object not on the active sheet is ignored.
    pub fn toggle_object_selection(&mut self, o: ObjRef) {
        if !self.session.active().and_then(|d| d.wb.active()).is_some_and(|sh| sh.has_object(o)) {
            return;
        }
        let mut all = self.selected_objects();
        if let Some(i) = all.iter().position(|x| *x == o) {
            all.remove(i);
        } else {
            all.insert(0, o);
        }
        self.set_selected_objects(all);
    }

    /// Deletes every selected object in one undo step (Delete and Backspace). False when
    /// nothing on the active sheet is selected, so the key clears cells instead.
    pub fn delete_selected_object(&mut self) -> bool {
        let all = self.selected_objects();
        self.selected_object = None;
        self.other_objects = None;
        let Some(sh) = self.session.active().and_then(|d| d.wb.active()) else { return false };
        let present: Vec<ObjRef> = all.into_iter().filter(|o| sh.has_object(*o)).collect();
        match present.as_slice() {
            [] => return false,
            [o] => self.run_or_alert("object.delete", json!({"kind": o.kind.name(), "id": o.id})),
            list => {
                let objects: Vec<_> = list.iter().map(|o| json!({"kind": o.kind.name(), "id": o.id})).collect();
                self.run_or_alert("object.delete", json!({"objects": objects}))
            }
        }
        true
    }

    /// Drops the selection when its object is gone from the active sheet (deleted, undone, or
    /// another sheet or workbook became active), and the other selected objects that are gone
    /// or no longer belong to the primary.
    pub fn prune_selected_object(&mut self) {
        let sh = self.session.active().and_then(|d| d.wb.active());
        let all: Vec<ObjRef> = self.selected_objects().into_iter().filter(|o| sh.is_some_and(|sh| sh.has_object(*o))).collect();
        if self.selected_object.is_some_and(|o| !all.contains(&o)) {
            self.selected_object = None;
            self.other_objects = None;
        } else if all.len() != self.selected_objects().len() || (self.other_objects.is_some() && all.len() < 2) {
            self.set_selected_objects(all);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, vec2};

    #[test]
    fn handles_sit_on_the_frame_and_corners_win() {
        let r = Rect::from_min_size(pos2(100.0, 100.0), vec2(200.0, 100.0));
        for h in Handle::ALL {
            assert_eq!(handle_at(r, h.pos(r)), Some(h));
        }
        assert_eq!(handle_at(r, r.center()), None);
        assert_eq!(handle_at(r, pos2(106.0, 106.0)), Some(Handle::TopLeft));
        // A tiny object keeps its middle for moving.
        let tiny = Rect::from_min_size(pos2(0.0, 0.0), vec2(12.0, 12.0));
        assert_eq!(handle_at(tiny, tiny.center()), None);
    }

    #[test]
    fn resizing_moves_only_the_grabbed_edges_and_never_inverts() {
        let o = [10.0, 20.0, 110.0, 70.0];
        let m = vec2(8.0, 8.0);
        assert_eq!(resized(o, Handle::BottomRight, vec2(5.0, 6.0), m), [10.0, 20.0, 115.0, 76.0]);
        assert_eq!(resized(o, Handle::TopLeft, vec2(5.0, 6.0), m), [15.0, 26.0, 110.0, 70.0]);
        assert_eq!(resized(o, Handle::Top, vec2(50.0, 6.0), m), [10.0, 26.0, 110.0, 70.0]);
        assert_eq!(resized(o, Handle::Right, vec2(-500.0, 6.0), m), [10.0, 20.0, 18.0, 70.0]);
        assert_eq!(resized(o, Handle::Left, vec2(-500.0, 0.0), m), [0.0, 20.0, 110.0, 70.0]);
        assert_eq!(resized(o, Handle::BottomLeft, vec2(500.0, 500.0), m), [102.0, 20.0, 110.0, 570.0]);
    }

    #[test]
    fn diagonal_cursors_swap_on_a_mirrored_sheet() {
        assert_eq!(Handle::BottomRight.cursor(false), CursorIcon::ResizeNwSe);
        assert_eq!(Handle::BottomRight.cursor(true), CursorIcon::ResizeNeSw);
        assert_eq!(Handle::TopRight.cursor(false), CursorIcon::ResizeNeSw);
        assert_eq!(Handle::TopRight.cursor(true), CursorIcon::ResizeNwSe);
        assert_eq!(Handle::Left.cursor(true), CursorIcon::ResizeHorizontal);
    }
}
