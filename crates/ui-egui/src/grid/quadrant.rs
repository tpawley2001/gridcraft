use super::active_row::paint_active_row;
use super::baseline;
use super::cell_paint::{
    Look, MergedArea, cell_job, cell_text_y_slack, center_across_end, col32, display_text, fold_wrap_width, galley_baseline_bounds, glyph_slack,
    look, merged_edges, paint_border, paint_cell_galley, paint_cf_icon, painted_halign, rotated_text_pos, row_baseline, shrink_font, text_insets,
    wrapped_cell_text_y_slack,
};
use super::geo::Geo;
use super::tables::{filter_button_rect, paint_filter_button};
use super::{
    CellRef, CfCache, CfLook, Color32, FontId, HAlign, MAX_COLS, Painter, Pos2, RangeRef, Rect, Sheet, Stroke, StrokeKind, Tokens, Underline, VAlign,
    Value, Workbook, pos2, theme, vec2,
};

/// Mirror what the grid painted into `layer` (the shape indices in `range`) for a right-to-left
/// sheet. Geometry is reflected; text and meshes (glyphs, pictures) keep their reading direction
/// and only move so that their box lands mirrored. Floating objects (`objects`: shape index
/// ranges with their logical rect) move as a whole, so a chart keeps its axes and a picture
/// isn't flipped.
pub(super) fn mirror_painted(
    ctx: &egui::Context,
    layer: egui::LayerId,
    range: std::ops::Range<usize>,
    geo: &Geo,
    objects: &[crate::chartview::PaintedObject],
) {
    let axis = geo.rect.left() + geo.rect.right();
    ctx.graphics_mut(|g| {
        let list = g.entry(layer);
        for i in range {
            let object = objects.iter().find(|o| o.shapes.contains(&i));
            list.mutate_shape(egui::layers::ShapeIdx(i), |cs| {
                cs.clip_rect = geo.mirror_rect(cs.clip_rect);
                match object {
                    Some(o) => cs.shape.translate(vec2(axis - o.rect.right() - o.rect.left(), 0.0)),
                    None => mirror_shape(&mut cs.shape, axis),
                }
            });
        }
    });
}

/// Reflect one shape across the vertical line `x = axis / 2`.
fn mirror_shape(shape: &mut egui::Shape, axis: f32) {
    use egui::Shape;
    let flip = |p: &mut Pos2| p.x = axis - p.x;
    match shape {
        Shape::Noop | Shape::Callback(_) => {}
        Shape::Vec(v) => v.iter_mut().for_each(|s| mirror_shape(s, axis)),
        Shape::Circle(c) => flip(&mut c.center),
        Shape::Ellipse(e) => flip(&mut e.center),
        Shape::LineSegment { points, .. } => points.iter_mut().for_each(flip),
        Shape::Path(p) => {
            p.points.iter_mut().for_each(flip);
            // Keep the preferred (clockwise) winding for filled polygons.
            p.points.reverse();
        }
        Shape::Rect(r) => {
            r.rect = Rect::from_min_max(pos2(axis - r.rect.right(), r.rect.top()), pos2(axis - r.rect.left(), r.rect.bottom()));
            let c = r.corner_radius;
            r.corner_radius = egui::CornerRadius { nw: c.ne, ne: c.nw, sw: c.se, se: c.sw };
        }
        Shape::QuadraticBezier(b) => b.points.iter_mut().for_each(flip),
        Shape::CubicBezier(b) => b.points.iter_mut().for_each(flip),
        // Upright text mirrors its layout box, not its ink: a mark that overhangs the line
        // (an Arabic fatha on the first letter) would otherwise shift the whole line.
        Shape::Text(t) if t.angle == 0.0 => {
            let b = t.galley.rect.translate(t.pos.to_vec2());
            if b.is_finite() {
                t.pos.x += axis - b.right() - b.left();
            }
        }
        _ => {
            let b = shape.visual_bounding_rect();
            if b.is_finite() {
                shape.translate(vec2(axis - b.right() - b.left(), 0.0));
            }
        }
    }
}

/// Restrict top-aligned wrapped text to complete lines inside the cell.
///
/// Preserve the cell and viewport clip when every line fits. Otherwise,
/// exclude overflowing lines while retaining the visible fitting lines.
/// A line fits once its text, `line_bottom` below its row's top, does: the line gap egui leaves
/// under it may run past the cell (the row's own bottom when `None`).
pub(super) fn wrapped_text_clip(p: &Painter, rect: Rect, galley: &egui::Galley, y: f32, line_bottom: Option<f32>, valign: VAlign) -> Rect {
    let mut clip = rect.intersect(p.clip_rect());
    if valign != VAlign::Top {
        return clip;
    }

    let Some(last_row) = galley.rows.last() else {
        return clip;
    };

    let fits = |row: &egui::epaint::text::PlacedRow| y + line_bottom.map_or(row.rect().bottom(), |b| row.rect().top() + b) <= rect.bottom() + 0.01;

    if fits(last_row) {
        return clip;
    }

    let last_full_bottom = galley.rows.iter().rfind(|row| fits(row)).map(|row| y + row.rect().bottom());

    clip.max.y = last_full_bottom.map(|bottom| clip.bottom().min(bottom)).unwrap_or(clip.top()).max(clip.top());

    clip
}
pub(crate) struct QuadrantPaint<'a> {
    pub(crate) painter: &'a Painter,
    pub(crate) geo: &'a Geo,
    pub(crate) workbook: &'a Workbook,
    pub(crate) sheet_index: usize,
    pub(crate) sheet: &'a Sheet,
    pub(crate) rows: (u32, u32),
    pub(crate) cols: (u32, u32),
    pub(crate) cf: &'a mut CfCache,
    pub(crate) tokens: &'a Tokens,
    /// The row to tint, when "Highlight the active cell's row" is on.
    pub(crate) active_row: Option<u32>,
    /// Page Break Preview: the printed area on screen. Everything else is greyed.
    pub(crate) printed: Option<Rect>,
}

/// Paint a worksheet quadrant, including backgrounds, borders, and text.
///
/// For top-aligned wrapped text, painting is limited to complete lines
/// fitting within the cell height while respecting viewport clipping.
/// Other vertical alignment modes retain their existing behavior.
pub(crate) fn paint_quadrant(mut quadrant: QuadrantPaint<'_>) {
    let (r0, r1) = quadrant.rows;
    let (c0, c1) = quadrant.cols;
    let range = RangeRef::new(CellRef::new(r0, c0), CellRef::new(r1, c1));
    let merges = visible_merges(&quadrant, range);
    paint_gridlines(&quadrant);
    let cells = visible_cells(&quadrant);
    let looks = paint_backgrounds(&mut quadrant, &cells, &merges);
    let outside = outside_text_cells(&mut quadrant, &merges);
    // Over the fills and under the text and borders.
    paint_active_row(&quadrant, None);
    paint_unprinted(&quadrant);
    paint_cells(&mut quadrant, &looks, &outside, &merges);
    paint_borders(&mut quadrant, &looks, &merges);
    paint_sparklines(&quadrant, range);
    paint_filter_buttons(&quadrant, range);
}

/// Page Break Preview: an opaque grey over the quadrant outside the printed area, as Excel paints
/// it over the fills and gridlines and under the text and borders.
fn paint_unprinted(q: &QuadrantPaint<'_>) {
    let Some(pr) = q.printed else { return };
    let c = q.painter.clip_rect();
    for r in [
        Rect::from_min_max(c.min, pos2(c.right(), pr.top().min(c.bottom()))),
        Rect::from_min_max(pos2(c.left(), pr.bottom().max(c.top())), c.max),
        Rect::from_min_max(pos2(c.left(), pr.top()), pos2(pr.left().min(c.right()), pr.bottom())),
        Rect::from_min_max(pos2(pr.right().max(c.left()), pr.top()), pos2(c.right(), pr.bottom())),
    ] {
        if r.is_positive() {
            q.painter.rect_filled(r, 0.0, q.tokens.unprinted);
        }
    }
}

fn visible_merges(q: &QuadrantPaint<'_>, range: RangeRef) -> Vec<RangeRef> {
    let (r0, r1) = (range.start.row, range.end.row);
    let (c0, c1) = (range.start.col, range.end.col);
    let near = RangeRef::new(CellRef::new(r0, c0.saturating_sub(20)), CellRef::new(r1, c1.saturating_add(20).min(MAX_COLS - 1)));
    q.sheet.merges.iter().filter(|m| m.intersects(&near)).copied().collect()
}

fn paint_gridlines(q: &QuadrantPaint<'_>) {
    let p = q.painter;
    let geo = q.geo;
    let sh = q.sheet;
    let t = q.tokens;
    let (r0, r1) = q.rows;
    let (c0, c1) = q.cols;
    // Gridlines.
    if sh.show_gridlines {
        // The sheet's own gridline colour (File › Options › Advanced), else the theme's.
        let colour = sh.gridline_rgb().map_or(t.gridline, |[r, g, b]| Color32::from_rgb(r, g, b));
        let stroke = Stroke::new(1.0, colour);
        let top = geo.y(sh, r0);
        let bottom = geo.y_end(sh, r1);
        let left = geo.x(sh, c0);
        let right = geo.x_end(sh, c1);
        let xs = geo.shown_cols(c0, c1).map(|c| geo.x(sh, c)).chain([right]);
        for x in xs {
            let x = x.round() - 0.5;
            p.line_segment([pos2(x, top), pos2(x, bottom)], stroke);
        }
        let ys = geo.shown_rows(r0, r1).map(|r| geo.y(sh, r)).chain([bottom]);
        for y in ys {
            let y = y.round() - 0.5;
            p.line_segment([pos2(left, y), pos2(right, y)], stroke);
        }
    }
}

fn visible_cells(q: &QuadrantPaint<'_>) -> Vec<CellRef> {
    let geo = q.geo;
    let (r0, r1) = q.rows;
    let (c0, c1) = q.cols;
    // Merged areas: blank them (no inner gridlines) and paint as one cell.
    let cols: Vec<u32> = geo.shown_cols(c0, c1).collect();
    let mut cells: Vec<CellRef> = Vec::new();
    for r in geo.shown_rows(r0, r1) {
        cells.extend(cols.iter().map(|&c| CellRef::new(r, c)));
    }
    cells
}

fn paint_backgrounds(q: &mut QuadrantPaint<'_>, cells: &[CellRef], merges: &[RangeRef]) -> Vec<(CellRef, Rect, Look, Option<CfLook>)> {
    let p = q.painter;
    let geo = q.geo;
    let wb = q.workbook;
    let si = q.sheet_index;
    let sh = q.sheet;
    let cf = &mut *q.cf;
    let (r0, _) = q.rows;
    let c0 = q.cols.0;
    let in_merge = |c: CellRef| merges.iter().find(|m| m.contains(c)).copied();
    // Backgrounds.
    let mut looks: Vec<(CellRef, Rect, Look, Option<CfLook>)> = Vec::with_capacity(cells.len().min(20_000));
    for &c in cells {
        let (rect, anchor) = match in_merge(c) {
            Some(m) if m.start != c && !(c.row == r0.max(m.start.row) && c.col == c0.max(m.start.col)) => continue,
            Some(m) => (geo.range_rect(sh, m), m.start),
            None => (geo.cell_rect(sh, c), c),
        };
        let (lk, cfl) = look(wb, si, sh, anchor, cf);
        if let Some(f) = lk.fill {
            p.rect_filled(rect.expand(0.0), 0.0, f);
        } else if in_merge(c).is_some() {
            p.rect_filled(rect.shrink(0.5), 0.0, Color32::WHITE);
        }
        looks.push((anchor, rect, lk, cfl));
    }
    looks
}

fn outside_text_cells(q: &mut QuadrantPaint<'_>, merges: &[RangeRef]) -> Vec<(CellRef, Rect, Look, Option<CfLook>)> {
    let geo = q.geo;
    let wb = q.workbook;
    let si = q.sheet_index;
    let sh = q.sheet;
    let cf = &mut *q.cf;
    let (r0, r1) = q.rows;
    let (c0, c1) = q.cols;
    let in_merge = |c: CellRef| merges.iter().find(|m| m.contains(c)).copied();
    let empty_ok = |c: CellRef| sh.value_ref(c).is_none_or(Value::is_empty) && in_merge(c).is_none();
    // Text cells just outside the quadrant whose text may overflow into it: the nearest non-empty
    // cell left of `c0` and right of `c1` in each row, in either pane. A cell in the other pane is
    // placed where this pane would lay it out, so each pane draws its own part of the text.
    let mut outside: Vec<(CellRef, Rect, Look, Option<CfLook>)> = Vec::new();
    for r in geo.shown_rows(r0, r1) {
        let left = (c0.saturating_sub(20)..c0).rev().map(|col| CellRef::new(r, col)).find(|&n| !empty_ok(n));
        let right = (c1.saturating_add(1)..=c1.saturating_add(20).min(MAX_COLS - 1)).map(|col| CellRef::new(r, col)).find(|&n| !empty_ok(n));
        for n in [left, right].into_iter().flatten() {
            if sh.col_width(n.col) > 0.0 && in_merge(n).is_none() {
                let (lk, cfl) = look(wb, si, sh, n, cf);
                let rect = geo.cell_rect(sh, n);
                let rect = rect.translate(vec2(geo.x_in_pane(sh, c0, n.col) - rect.left(), 0.0));
                outside.push((n, rect, lk, cfl));
            }
        }
    }
    outside
}

fn paint_cells(
    q: &mut QuadrantPaint<'_>,
    looks: &[(CellRef, Rect, Look, Option<CfLook>)],
    outside: &[(CellRef, Rect, Look, Option<CfLook>)],
    merges: &[RangeRef],
) {
    for cell in looks.iter().chain(outside) {
        paint_cell(q, cell, merges);
    }
}

fn paint_cell_decorations(q: &QuadrantPaint<'_>, c: CellRef, rect: Rect, lk: &Look, cfl: Option<&CfLook>) -> bool {
    let v = q.sheet.value(c);
    let p = q.painter;
    let z = q.geo.z;
    if let Some(picture) = q.sheet.cell_pictures.get(&c) {
        crate::cell_pictures::paint(p, rect, picture);
        return true;
    }
    if let Some(l) = cfl
        && let Some((frac, rgb, gradient)) = l.bar
    {
        paint_data_bar(p, rect, frac, rgb, gradient);
    }
    if let Some(l) = cfl
        && let Some((set, idx)) = &l.icon
    {
        let r = Rect::from_min_size(pos2(rect.left() + 2.0, rect.center().y - 6.0 * z), vec2(12.0 * z, 12.0 * z));
        paint_cf_icon(p, r, set, *idx);
    }
    if lk.style.num_fmt.as_str() == "checkbox" && matches!(v, Value::Bool(_) | Value::Empty) {
        paint_checkbox(p, rect, z, v == Value::Bool(true));
        return true;
    }
    false
}

/// Most repeats of a fill character laid out in one cell.
const MAX_FILL_REPEATS: usize = 8192;

fn paint_data_bar(p: &egui::Painter, rect: Rect, frac: f32, rgb: [u8; 3], gradient: bool) {
    let bar = Rect::from_min_size(pos2(rect.left() + 2.0, rect.top() + 2.0), vec2((rect.width() - 4.0) * frac, rect.height() - 4.0));
    let col = theme::color32(rgb);
    if gradient {
        let mut mesh = egui::Mesh::default();
        let light =
            Color32::from_rgb(((rgb[0] as u16 + 255 * 3) / 4) as u8, ((rgb[1] as u16 + 255 * 3) / 4) as u8, ((rgb[2] as u16 + 255 * 3) / 4) as u8);
        let i = mesh.vertices.len() as u32;
        for (pt, cc) in [(bar.left_top(), col), (bar.right_top(), light), (bar.right_bottom(), light), (bar.left_bottom(), col)] {
            mesh.colored_vertex(pt, cc);
        }
        mesh.add_triangle(i, i + 1, i + 2);
        mesh.add_triangle(i, i + 2, i + 3);
        p.add(mesh);
        p.rect_stroke(bar, 0.0, Stroke::new(1.0, col), StrokeKind::Inside);
    } else {
        p.rect_filled(bar, 0.0, col);
    }
}

fn paint_checkbox(p: &egui::Painter, rect: Rect, z: f32, on: bool) {
    let s = (11.0 * z * 1.2).clamp(8.0, 24.0);
    let b = Rect::from_center_size(rect.center(), vec2(s, s));
    let color = if on { Color32::from_rgb(0x10, 0x7C, 0x41) } else { Color32::WHITE };
    p.rect_filled(b, 2.0, color);
    p.rect_stroke(b, 2.0, Stroke::new(1.0, if on { color } else { Color32::from_gray(110) }), StrokeKind::Inside);
    if on {
        crate::icons::paint_on_sheet(p, b.shrink(1.5), crate::icons::Icon::Check, Color32::WHITE);
    }
}

fn text_overflows_cell(numeric: bool, value: &Value, rotation: i16, width: f32, rect_width: f32, pad: f32) -> bool {
    !numeric && !matches!(value, Value::Number(_)) && rotation.abs() != 90 && rotation != 255 && width > rect_width - 2.0 * pad
}

fn should_expand_text(filter_space: f32, overflows: bool, across_end: u32, col: u32, in_merge: bool) -> bool {
    filter_space == 0.0 && (overflows || across_end > col) && !in_merge
}

/// Paint one worksheet cell using its computed appearance and visible geometry.
///
/// Handles text layout, wrapping, alignment, overflow into neighbouring cells,
/// and clipping, while preserving cell decoration and merged-cell constraints.
fn paint_cell(q: &QuadrantPaint<'_>, painted: &(CellRef, Rect, Look, Option<CfLook>), merges: &[RangeRef]) {
    let (cell, rect, lk, cfl) = painted;
    let c = *cell;
    let p = q.painter;
    let geo = q.geo;
    let wb = q.workbook;
    let si = q.sheet_index;
    let sh = q.sheet;
    let t = q.tokens;
    let z = geo.z;
    let (c0, c1) = q.cols;
    let in_merge = |cell| merges.iter().find(|m| m.contains(cell)).copied();
    // Text overflows into empty cells across the freeze line too, laid out in this quadrant's pane:
    // the frozen and scrolled columns move apart when scrolling (#2544), so each draws its own part.
    let empty_ok = |cell: CellRef| sh.value_ref(cell).is_none_or(Value::is_empty) && in_merge(cell).is_none();
    let pane_x = |col: u32| geo.x_in_pane(sh, c0, col);
    let pane_x_end = |col: u32| pane_x(col) + sh.col_width(col) * z;
    if paint_cell_decorations(q, c, *rect, lk, cfl.as_ref()) {
        return;
    }
    let v = sh.value(c);
    let mut text_left = rect.left();
    if let Some(l) = cfl
        && let Some((set, idx)) = &l.icon
    {
        let r = Rect::from_min_size(pos2(rect.left() + 2.0, rect.center().y - 6.0 * z), vec2(12.0 * z, 12.0 * z));
        paint_cf_icon(p, r, set, *idx);
        text_left += 15.0 * z;
    }
    if cfl.as_ref().is_some_and(|l| l.hide_value) || v.is_empty() {
        return;
    }
    // Align and clip header text inside the content area, away from the dropdown. Wrapped text
    // (below) is the exception: Excel lays it out across the whole column, under the dropdown.
    let full_rect = *rect;
    let filter_space = sh.filter_button_space(c) * z;
    let text_rect = Rect::from_min_max(rect.min, pos2((rect.right() - filter_space).max(rect.left()), rect.bottom()));
    let rect = &text_rect;
    let st = &lk.style;
    let size = st.font.size * 96.0 / 72.0 * z;
    let fam = theme::cell_family(&st.font.name, st.font.bold, st.font.italic);
    let font = FontId::new(size, fam);
    let slant = st.font.italic && crate::fonts::is_slanted(&st.font.name, st.font.bold);
    let embolden = st.font.bold && crate::fonts::is_emboldened(&st.font.name, st.font.italic);
    // How far the second impression of imitated bold sits from the first, by the size painted.
    let ppp = p.ctx().pixels_per_point();
    let bold_dx = |size: f32| if embolden { (size / 36.0).max(1.0 / ppp) } else { 0.0 };
    // Digits fit by the cell's own font and size, not the default 11pt (9pt marks in narrow columns).
    let char_w = p.layout_no_wrap("0".to_string(), font.clone(), Color32::PLACEHOLDER).size().x.max(1.0);
    let avail_w = rect.right() - text_left;
    let (mut text, ncolor, numeric, fill_char) = display_text(wb, sh, c, &v, st, avail_w / z.max(0.1) * z, char_w);
    if sh.show_formulas && sh.cell(c).is_some_and(|cell| cell.formula.is_some()) {
        text = crate::formula_locale::display(&text, crate::i18n::current(p.ctx()).formula_locale(), wb, si);
    }
    if text.is_empty() {
        return;
    }
    let color = ncolor.unwrap_or(lk.text_color);
    if st.align.rotation == 255 {
        super::stacked_text::paint_stacked_text(p, *rect, &text, (&font, color), &st.align, z, geo.rtl);
        return;
    }
    let direction = crate::text_direction::cell_direction(st.align.reading_order, &text);
    let halign = match st.align.h {
        HAlign::General => general_halign(&v, numeric, direction == egui::epaint::text::TextDirection::RightToLeft && !sh.right_to_left),
        h => painted_halign(h, geo.rtl),
    };
    let (pad, indent) = text_insets(st, z);
    let rotated = st.align.rotation != 0 && st.align.rotation != 255;
    // Rich text runs: the text draws one section per run, each in its own font and colour (a
    // number format's colour doesn't override them). Runs that don't cover the shown text draw flat.
    let runs = sh.cell_runs.get(&c).filter(|_| !sh.show_formulas);
    let runs_job = |one_line: bool| runs.and_then(|r| super::cell_runs::job(&text, r, &st.font, lk.text_color, wb, z, one_line));
    // Rotated text wraps along its own direction (below), not across the column width.
    if !rotated && st.align.folds() {
        let rect = &full_rect;
        let wrap_w = fold_wrap_width(*rect, pad, indent);
        let rich = runs_job(false);
        let has_runs = rich.is_some();
        let mut job = rich.unwrap_or_else(|| cell_job(text.clone(), font.clone(), color, wrap_w, slant));
        job.wrap.max_width = wrap_w;
        job.direction = direction;
        job.halign_min_is_start = false;
        job.halign = folded_align(painted_halign(halign, geo.rtl));
        let galley = p.layout_job(job);
        let x = folded_x(halign, *rect, &galley, text_left + pad + indent, pad);
        // The first baseline where Excel puts it, by the font's win metrics (grid/baseline.rs).
        let gdi = baseline::gdi_text_y(p.ctx(), &font, &galley, st.align.v, *rect);
        let y = gdi.map_or_else(
            || {
                let (text_top, text_bottom) = galley_baseline_bounds(&galley);
                wrapped_cell_text_y_slack(st.align.v, *rect, text_bottom - text_top, z, glyph_slack(&galley)) - text_top
            },
            |(y, _)| y,
        );
        let text_clip = wrapped_text_clip(p, *rect, &galley, y, gdi.map(|(_, b)| b), st.align.v);
        let cp = p.with_clip_rect(text_clip);
        if !has_runs {
            paint_text_decorations(
                &cp,
                &galley,
                pos2(x, y),
                Decoration { color, size: font.size, underline: st.font.underline, strike: st.font.strike },
            );
        }
        paint_cell_galley(&cp, pos2(x, y), galley, color, bold_dx(size));
        return;
    }
    // Wrap Text off: Excel ignores the line breaks and draws the whole string on one line.
    let first_line: String = text.chars().filter(|&ch| ch != '\n' && ch != '\r').collect();
    // The fill position indexes `text`; move it back by the breaks removed before it.
    let fill_char = fill_char.map(|(ch, pos)| (ch, pos.saturating_sub(text.get(..pos).map_or(0, |s| s.matches(['\n', '\r']).count()))));
    // Shrink to fit: too-wide content is drawn in a smaller font so it fits the cell (or the
    // merged area): it neither spills, nor is clipped, nor turns into ####.
    let small = (st.align.shrink && !rotated && st.align.h != HAlign::Fill && fill_char.is_none())
        .then(|| shrink_font(p, &first_line, &font, avail_w - 2.0 * pad - indent))
        .flatten();
    let shrunk = small.is_some();
    let font = small.unwrap_or(font);
    let layout = |text: String| {
        let mut job = cell_job(text, font.clone(), color, f32::INFINITY, slant);
        job.direction = direction;
        job.halign_min_is_start = false;
        p.layout_job(job)
    };
    // Shrink to fit and fill characters re-lay the text in one font: those cells draw flat.
    let rich = if shrunk || fill_char.is_some() { None } else { runs_job(true) };
    let mut runs_drawn = rich.is_some();
    let mut galley = match rich {
        Some(mut job) => {
            job.direction = direction;
            job.halign_min_is_start = false;
            p.layout_job(job)
        }
        None => layout(first_line.clone()),
    };
    let mut w = galley.size().x;
    // Numbers and dates never overflow: they show #### when too narrow.
    let hashed = !shrunk && (numeric || matches!(v, Value::Number(_))) && w > avail_w - 2.0 * pad && st.align.h != HAlign::Fill;
    if hashed {
        // Measured on `#` itself: it is wider than `0` in some fonts, and #### must fit its cell.
        let hash_w = p.layout_no_wrap("#".to_string(), font.clone(), color).size().x.max(1.0);
        let n = ((avail_w - 2.0 * pad) / hash_w).floor().max(1.0) as usize;
        galley = layout("#".repeat(n));
        w = galley.size().x;
        runs_drawn = false;
    }
    // Repeat fill (`*` in number formats) / Fill alignment. A number already shown as #### keeps
    // it: rebuilding it from the text would overflow and clip its leading digits.
    if let Some((ch, pos)) = fill_char
        && !hashed
        && pos <= first_line.len()
    {
        let base_w = w;
        let cw = p.layout_no_wrap(ch.to_string(), font.clone(), color).size().x.max(1.0);
        // A merged cell's width counts offscreen columns: no screen shows more repeats than this.
        let n = ((((avail_w - 2.0 * pad) - base_w) / cw).floor().max(0.0) as usize).min(MAX_FILL_REPEATS);
        let mut s = first_line.clone();
        if first_line.is_char_boundary(pos) {
            s.insert_str(pos, &ch.to_string().repeat(n));
        }
        galley = layout(s);
        w = galley.size().x;
    }
    // Center Across Selection: the text is centred over this cell and the empty cells to its right that also use it.
    let across_end = if halign == HAlign::CenterAcross && !rotated && in_merge(c).is_none() {
        center_across_end(c.col, c1 + 20, |col| {
            let n = CellRef::new(c.row, col);
            empty_ok(n) && wb.styles.get(sh.style_id(n)).align.h == HAlign::CenterAcross
        })
    } else {
        c.col
    };
    // Overflow into empty neighbours for text (not upright text, whose width is its line height).
    let mut clip = *rect;
    let overflows = text_overflows_cell(numeric, &v, st.align.rotation, w, rect.width(), pad);
    if should_expand_text(filter_space, overflows, across_end, c.col, in_merge(c).is_some()) {
        let mut right = rect.right();
        let mut left = rect.left();
        if across_end > c.col {
            right = pane_x_end(across_end);
        }
        if matches!(halign, HAlign::Left | HAlign::Center | HAlign::Justify) {
            let mut cc = c.col + 1;
            while right - rect.left() < w + 2.0 * pad && cc < MAX_COLS && empty_ok(CellRef::new(c.row, cc)) && cc <= c1 + 20 {
                right = pane_x_end(cc);
                cc += 1;
            }
        }
        if matches!(halign, HAlign::Right | HAlign::Center) {
            let mut cc = c.col;
            while rect.right() - left < w + 2.0 * pad && cc > 0 && empty_ok(CellRef::new(c.row, cc - 1)) && cc + 20 > c0 {
                cc -= 1;
                left = pane_x(cc);
            }
        }
        clip = Rect::from_min_max(pos2(left, rect.top()), pos2(right, rect.bottom()));
        // Paint over the gridlines the text passes through.
        if lk.fill.is_none() {
            let inner = Rect::from_min_max(pos2(clip.left() + 1.0, clip.top() + 0.5), pos2(clip.right() - 1.0, clip.bottom() - 1.0));
            let extra_l = Rect::from_min_max(inner.min, pos2(rect.left() + 1.0, inner.bottom()));
            let extra_r = Rect::from_min_max(pos2(rect.right() - 1.0, inner.top()), inner.max);
            if extra_l.width() > 0.0 {
                p.rect_filled(extra_l, 0.0, t.grid_bg);
                paint_active_row(q, Some(extra_l));
            }
            if extra_r.width() > 0.0 {
                p.rect_filled(extra_r, 0.0, t.grid_bg);
                paint_active_row(q, Some(extra_r));
            }
        }
    }
    // Text from a cell beside the quadrant that doesn't reach into it draws nothing here.
    if !clip.intersect(p.clip_rect()).is_positive() {
        return;
    }
    let x = line_x(halign, (clip, *rect), w, text_left + pad + indent, pad + indent);
    let (text_top, text_bottom) = galley_baseline_bounds(&galley);
    let text_height = text_bottom - text_top;
    // The baseline where Excel puts it, by the font's win metrics (grid/baseline.rs).
    let y = baseline::gdi_text_y(p.ctx(), &font, &galley, st.align.v, *rect)
        .map_or_else(|| cell_text_y_slack(st.align.v, *rect, text_height, z, glyph_slack(&galley)) - text_top, |(y, _)| y);
    let cp = p.with_clip_rect(clip.intersect(p.clip_rect()));
    if rotated {
        let angle = -(st.align.rotation as f32).to_radians();
        // Upright (±90°) wrapped text wraps to the row height: lines then stack across the column.
        let galley = if st.align.folds() && st.align.rotation.abs() == 90 {
            let wrap_h = (rect.height() - 2.0 * pad).max(4.0);
            let mut job = runs_job(false).filter(|_| runs_drawn).unwrap_or_else(|| cell_job(text.clone(), font.clone(), color, wrap_h, slant));
            job.wrap.max_width = wrap_h;
            job.direction = direction;
            p.layout_job(job)
        } else {
            galley.clone()
        };
        let pos = rotated_text_pos(*rect, galley.size(), angle, halign, st.align.v, pad, indent);
        paint_rotated_galley(&cp, pos, galley, color, angle, bold_dx(font.size));
    } else {
        paint_cell_galley(&cp, pos2(x, y), galley.clone(), color, bold_dx(font.size));
    }
    // A runs galley carries each run's own underline and strikethrough. Rotated text keeps a
    // horizontal decoration under its unrotated layout.
    if !runs_drawn {
        paint_text_decorations(&cp, &galley, pos2(x, y), Decoration { color, size: font.size, underline: st.font.underline, strike: st.font.strike });
    }
}

/// Paints rotated cell text; `bold_dx` > 0 first paints it that far along the text's own
/// direction, the second impression of imitated bold.
fn paint_rotated_galley(cp: &Painter, pos: Pos2, galley: std::sync::Arc<egui::Galley>, color: Color32, angle: f32, bold_dx: f32) {
    if bold_dx > 0.0 {
        let mut thick = egui::epaint::TextShape::new(pos + bold_dx * egui::vec2(angle.cos(), angle.sin()), galley.clone(), color);
        thick.angle = angle;
        cp.add(thick);
    }
    let mut shape = egui::epaint::TextShape::new(pos, galley, color);
    shape.angle = angle;
    cp.add(shape);
}

/// Where General alignment puts a value: numbers right, logicals and errors centred, and text
/// left, or right when it reads right to left on a left-to-right sheet (`rtl_text`).
fn general_halign(v: &Value, numeric: bool, rtl_text: bool) -> HAlign {
    match v {
        Value::Number(_) => HAlign::Right,
        Value::Bool(_) | Value::Error(_) => HAlign::Center,
        _ if numeric || rtl_text => HAlign::Right,
        _ => HAlign::Left,
    }
}

/// Where one line of text `w` wide starts across its cell (`rect`, or `clip` for Center Across
/// Selection): `left` for left-aligned text, `right_in` in from the right edge for right-aligned.
fn line_x(h: HAlign, (clip, rect): (Rect, Rect), w: f32, left: f32, right_in: f32) -> f32 {
    match h {
        HAlign::CenterAcross => clip.center().x - w / 2.0,
        HAlign::Center | HAlign::Distributed => rect.center().x - w / 2.0,
        HAlign::Right => rect.right() - right_in - w,
        _ => left,
    }
}

/// How the lines of folded text line up with each other.
fn folded_align(h: HAlign) -> egui::Align {
    match h {
        HAlign::Center | HAlign::CenterAcross | HAlign::Distributed => egui::Align::Center,
        HAlign::Right => egui::Align::RIGHT,
        _ => egui::Align::LEFT,
    }
}

/// Where folded text's galley goes across the cell: `left` is where left-aligned text starts.
fn folded_x(h: HAlign, rect: Rect, galley: &egui::Galley, left: f32, pad: f32) -> f32 {
    match h {
        HAlign::Center | HAlign::CenterAcross | HAlign::Distributed => rect.center().x - galley.rect.center().x,
        HAlign::Right => rect.right() - pad - galley.rect.right(),
        _ => left - galley.rect.left(),
    }
}

/// How a cell's text is decorated: its colour, font pixel size (at the zoom, after shrink to
/// fit), underline and strikethrough.
#[derive(Clone, Copy)]
struct Decoration {
    color: Color32,
    size: f32,
    underline: Underline,
    strike: bool,
}

/// One decoration line: its height on screen, start and end across, and stroke width.
#[derive(Clone, Copy, Debug, PartialEq)]
struct DecorationLine {
    y: f32,
    x0: f32,
    x1: f32,
    width: f32,
}

/// Offsets from the baseline as shares of the font size, the same ones print uses
/// (`cmd/print/text.rs`), so screen and PDF agree: underline just below the baseline, the second
/// line of a double underline under it, strikethrough through the lowercase letters.
const UNDERLINE_OFFSET: f32 = 0.12;
const DOUBLE_UNDERLINE_OFFSET: f32 = 0.24;
const STRIKE_OFFSET: f32 = -0.3;
const DECORATION_WIDTH: f32 = 0.06;

/// The underline and strikethrough lines of every row of `galley` drawn at `origin`, each as
/// long as its row's text and hung off that row's baseline.
fn decoration_lines(galley: &egui::Galley, origin: Pos2, d: Decoration) -> Vec<DecorationLine> {
    let mut out = Vec::new();
    if matches!(d.underline, Underline::None) && !d.strike {
        return out;
    }
    let size = if d.size.is_finite() { d.size.max(0.0) } else { 0.0 };
    let width = (DECORATION_WIDTH * size).max(1.0);
    for row in galley.rows.iter().filter(|r| r.rect().width() > 0.0) {
        let Some(baseline) = row_baseline(row) else { continue };
        let baseline = origin.y + baseline;
        let r = row.rect().translate(origin.to_vec2());
        let mut line = |offset: f32| out.push(DecorationLine { y: baseline + offset * size, x0: r.left(), x1: r.right(), width });
        match d.underline {
            Underline::None => {}
            Underline::Double | Underline::DoubleAccounting => {
                line(UNDERLINE_OFFSET);
                line(DOUBLE_UNDERLINE_OFFSET);
            }
            _ => line(UNDERLINE_OFFSET),
        }
        if d.strike {
            line(STRIKE_OFFSET);
        }
    }
    out
}

/// Paint the underline and strikethrough of `galley` drawn at `origin`: one line for one-line
/// text, one per line for wrapped or justified text.
fn paint_text_decorations(p: &Painter, galley: &egui::Galley, origin: Pos2, d: Decoration) {
    for l in decoration_lines(galley, origin, d) {
        p.line_segment([pos2(l.x0, l.y), pos2(l.x1, l.y)], Stroke::new(l.width, d.color));
    }
}

fn paint_borders(q: &mut QuadrantPaint<'_>, looks: &[(CellRef, Rect, Look, Option<CfLook>)], merges: &[RangeRef]) {
    let p = q.painter;
    let geo = q.geo;
    let wb = q.workbook;
    let si = q.sheet_index;
    let sh = q.sheet;
    let cf = &mut *q.cf;
    let t = q.tokens;
    let z = geo.z;
    let (r0, r1) = q.rows;
    let (c0, c1) = q.cols;
    // Borders (over fills and text).
    for (c, rect, lk, _) in looks {
        let b = &lk.style.borders;
        let merge = merges.iter().find(|m| m.start == *c);
        let edges = match merge {
            // A merged area's outline lives on the cells along each of its edges (Excel writes the
            // right edge on the last column's cells and the bottom edge on the last row's), so each
            // edge is drawn cell by cell from the cell it belongs to.
            Some(m) => merged_edges(wb, si, sh, geo, MergedArea { m: *m, rect: *rect, rows: (r0, r1), cols: (c0, c1) }, cf),
            None => vec![
                (b.top, [rect.left_top(), rect.right_top()]),
                (b.bottom, [rect.left_bottom(), rect.right_bottom()]),
                (b.left, [rect.left_top(), rect.left_bottom()]),
                (b.right, [rect.right_top(), rect.right_bottom()]),
            ],
        };
        for (line, pts) in edges {
            if line.is_none() {
                continue;
            }
            let col = col32(line.color, wb, Color32::BLACK);
            paint_border(p, pts, line.style, col);
        }
        if !b.diag_down.is_none() {
            paint_border(p, [rect.left_top(), rect.right_bottom()], b.diag_down.style, col32(b.diag_down.color, wb, Color32::BLACK));
        }
        if !b.diag_up.is_none() {
            paint_border(p, [rect.left_bottom(), rect.right_top()], b.diag_up.style, col32(b.diag_up.color, wb, Color32::BLACK));
        }
        // Comment / note indicator.
        if let Some(cm) = sh.comments.get(c) {
            let tri_col = if cm.threaded { Color32::from_rgb(0x88, 0x55, 0xC8) } else { Color32::from_rgb(0xD0, 0x2E, 0x2E) };
            let s = 6.0 * z.max(0.7);
            p.add(egui::Shape::convex_polygon(
                vec![rect.right_top(), pos2(rect.right(), rect.top() + s), pos2(rect.right() - s, rect.top())],
                tri_col,
                Stroke::NONE,
            ));
        }
        // Background error checking: Excel's green corner (#1994).
        if !sh.show_formulas && sh.cell(*c).is_some_and(|cell| flagged(sh, *c, cell)) {
            let s = 6.0 * z.max(0.7);
            p.add(egui::Shape::convex_polygon(
                vec![rect.left_top(), pos2(rect.left() + s, rect.top()), pos2(rect.left(), rect.top() + s)],
                t.error_check_green,
                Stroke::NONE,
            ));
        }
    }
}

/// Whether background error checking flags the cell, as Excel: a number stored as text or a formula
/// that evaluates to an error, each unless the sheet's `<ignoredErrors>` turn that rule off there.
pub(super) fn flagged(sh: &Sheet, at: CellRef, cell: &gridcraft_engine::model::Cell) -> bool {
    use gridcraft_engine::cmd::formulas::{error_check_ignored, formula_evaluates_to_error, number_stored_as_text};
    use gridcraft_engine::model::IgnoredErrorRules;
    let off = |name: &str| IgnoredErrorRules::named(name).is_some_and(|rule| error_check_ignored(sh, at, rule));
    (number_stored_as_text(cell).is_some() && !off("numberStoredAsText")) || (formula_evaluates_to_error(cell).is_some() && !off("evalError"))
}

fn paint_sparklines(q: &QuadrantPaint<'_>, range: RangeRef) {
    let p = q.painter;
    let geo = q.geo;
    let wb = q.workbook;
    let si = q.sheet_index;
    let sh = q.sheet;
    // Sparklines.
    let values_of = |sp: &gridcraft_engine::model::Sparkline| -> Vec<Option<f64>> {
        match gridcraft_engine::calc::evaluate(wb, si, sp.cell, &sp.source) {
            Value::Array(a) => a.data.iter().map(Value::as_f64).collect(),
            v => vec![v.as_f64()],
        }
    };
    if !sh.sparklines.iter().any(|sp| range.contains(sp.cell)) {
        return;
    }
    let groups = gridcraft_chart::SparklineGroupLimits::new(&sh.sparklines, values_of);
    for sp in &sh.sparklines {
        if !range.contains(sp.cell) {
            continue;
        }
        let rect = geo.cell_rect(sh, sp.cell).shrink(3.0);
        let vals = values_of(sp);
        let style = gridcraft_chart::sparkline_style(sp, &wb.theme, [0x2B, 0x7C, 0xD3], &vals, &groups);
        let prims = gridcraft_chart::render_sparkline_styled(sp.kind, &vals, &style, rect.width(), rect.height());
        crate::chartview::paint_prims(p, rect.min, &prims, 1.0);
    }
}

fn paint_filter_buttons(q: &QuadrantPaint<'_>, range: RangeRef) {
    let p = q.painter;
    let geo = q.geo;
    let sh = q.sheet;
    // Filter buttons.
    let mut buttons: Vec<(CellRef, bool)> = Vec::new();
    if let Some(af) = &sh.autofilter {
        for col in af.range.start.col..=af.range.end.col {
            let active = af.criteria.iter().any(|(o, _)| af.range.start.col + o == col);
            buttons.push((CellRef::new(af.range.start.row, col), active));
        }
    }
    for tb in &sh.tables {
        if tb.filter_button && tb.header_row {
            for col in tb.range.start.col..=tb.range.end.col {
                buttons.push((CellRef::new(tb.range.start.row, col), false));
            }
        }
    }
    for (c, active) in buttons {
        if !range.contains(c) {
            continue;
        }
        paint_filter_button(p, filter_button_rect(geo, sh, c), active);
    }
}
