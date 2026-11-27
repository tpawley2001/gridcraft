use super::draw::{Block, PdfMeasure, Xf, draw_prims, rgb_of};
use super::text::wrap_lines;
use super::{Anchor, Baseline, CellRef, Font, Page, Point, RangeRef, Rect, ShapeKind, Sheet, TextDirection, Value, Workbook};
use std::borrow::Cow;
use std::collections::hash_map::Entry;

/// A decoded picture: RGBA pixels, width, height.
type Decoded = (Vec<u8>, u32, u32);

/// Most bytes of decoded pictures one render memoizes; a picture decoded past it is used once
/// and dropped (and decoded again on the next page that prints it).
const MAX_PIC_CACHE_BYTES: u64 = 256 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum PicKey {
    /// A floating picture: sheet index and position in `Sheet::images`.
    Floating(usize, usize),
    /// A cell picture: sheet index, cell and the thumbnail size it is decoded at.
    Cell(usize, CellRef, u32, u32),
    /// The saved preview picture of an embedded object: sheet index and position in
    /// `Sheet::embedded_objects`.
    Preview(usize, usize),
}

/// Decoded pictures reused across the pages (and repeated title rows) that print them, so a
/// picture is decoded once per render instead of once per page (#2389).
#[derive(Default)]
pub(super) struct PicCache {
    map: std::collections::HashMap<PicKey, Option<Decoded>>,
    /// Bytes of pixels in `map`.
    bytes: u64,
    /// Laid-out charts (with their [`chart_cost`](super::chart_cost)) keyed by (sheet, chart),
    /// rendered once however many pages they touch. Only charts that can still be drawn are kept.
    pub(super) charts: std::collections::HashMap<(usize, usize), (Vec<gridcraft_chart::Prim>, usize)>,
    /// Charts too big for what was left of the budget: never drawn, so not rendered again.
    pub(super) rejected_charts: std::collections::HashSet<(usize, usize)>,
    /// Chart cost units emitted so far. Each page a chart touches gets its own copy in the PDF,
    /// so a workbook-controlled anchor over thousands of pages would multiply them without bound.
    pub(super) chart_prims: usize,
    /// Parsed EMF/WMF pictures keyed by (sheet, picture); `None` = not a usable metafile.
    metafiles: std::collections::HashMap<(usize, usize), Option<crate::metafile::Drawing>>,
    /// Parsed EMF/WMF preview pictures of embedded objects keyed by (sheet, object), as for `metafiles`.
    preview_metafiles: std::collections::HashMap<(usize, usize), Option<crate::metafile::Drawing>>,
    /// Bytes of metafile bitmaps embedded so far, held under [`super::MAX_EMBEDDED_IMAGE_BYTES`].
    image_bytes: usize,
}

impl PicCache {
    /// The decoded picture for `key`, running `decode` the first time. A failed decode is
    /// remembered too; a decode that does not fit in the cache is returned without being kept.
    fn get(&mut self, key: PicKey, decode: impl FnOnce() -> Option<Decoded>) -> Option<Cow<'_, Decoded>> {
        let slot = match self.map.entry(key) {
            Entry::Occupied(e) => e.into_mut(),
            Entry::Vacant(e) => {
                let decoded = decode();
                let size = decoded.as_ref().map_or(0, |d| d.0.len() as u64);
                if self.bytes.saturating_add(size) > MAX_PIC_CACHE_BYTES {
                    return decoded.map(Cow::Owned);
                }
                self.bytes = self.bytes.saturating_add(size);
                e.insert(decoded)
            }
        };
        slot.as_ref().map(Cow::Borrowed)
    }

    /// The chart's primitives for one more page, or `None` once they no longer fit
    /// [`MAX_CHART_PRIMS`](super::MAX_CHART_PRIMS). `render` runs at most once per chart; a chart
    /// that doesn't fit is dropped at once and remembered, so its vectors are never retained.
    pub(super) fn chart(&mut self, key: (usize, usize), render: impl FnOnce() -> Vec<gridcraft_chart::Prim>) -> Option<&[gridcraft_chart::Prim]> {
        if self.rejected_charts.contains(&key) {
            return None;
        }
        let (prims, cost) = match self.charts.remove(&key) {
            Some(cached) => cached,
            None => {
                let prims = render();
                let cost = super::chart_cost(&prims);
                (prims, cost)
            }
        };
        if self.chart_prims.saturating_add(cost) > super::MAX_CHART_PRIMS {
            self.rejected_charts.insert(key);
            return None;
        }
        self.chart_prims += cost;
        Some(&self.charts.entry(key).or_insert((prims, cost)).0)
    }
}

/// Whether a picture decoded into at most `max_w`×`max_h` pixels can still be kept by the PDF.
/// The document's image room only shrinks while it is built, so a picture refused here would be
/// refused on every later page too and is not decoded at all.
fn fits(room: u64, max_w: u32, max_h: u32) -> bool {
    u64::from(max_w).saturating_mul(u64::from(max_h)).saturating_mul(4) <= room
}

/// Cell pictures fit the current cell (or merged-cell) rectangle without changing aspect ratio.
/// `at` (sheet index and cell) keys the decode in `pics`.
pub(super) fn draw_cell_picture(pg: &mut Page, pics: &mut PicCache, at: (usize, CellRef), data: &[u8], rect: (f32, f32, f32, f32), k: f32) {
    let (x, y, w, h) = rect;
    let pad = 2.0 * k;
    let (w, h) = ((w - 2.0 * pad).max(0.0), (h - 2.0 * pad).max(0.0));
    if w <= 0.0 || h <= 0.0 || data.len() > 16 * 1024 * 1024 {
        return;
    }
    let Some((iw, ih)) = crate::io::image_size(data) else { return };
    if iw == 0 || ih == 0 || iw > 8192 || ih > 8192 || u64::from(iw) * u64::from(ih) > 16_000_000 {
        return;
    }
    let (tw, th) = (((w / 72.0) * 150.0).ceil().clamp(1.0, 4000.0) as u32, ((h / 72.0) * 150.0).ceil().clamp(1.0, 4000.0) as u32);
    let room = pg.image_room();
    let Some(image) = pics.get(PicKey::Cell(at.0, at.1, tw, th), || decode_cell_picture(data, tw, th, room)) else { return };
    let (px, px_w, px_h) = &*image;
    let fit = (w / iw as f32).min(h / ih as f32);
    let (pw, ph) = (iw as f32 * fit, ih as f32 * fit);
    pg.image_rgba(Rect::new(x + pad + (w - pw) / 2.0, y + pad + (h - ph) / 2.0, pw, ph), px, [*px_w, *px_h]);
}

/// Decodes a cell picture to RGBA scaled to fit `tw`×`th` pixels, unless the PDF has no `room`
/// left for it.
fn decode_cell_picture(data: &[u8], tw: u32, th: u32, room: u64) -> Option<Decoded> {
    if !fits(room, tw, th) {
        return None;
    }
    let mut reader = image::ImageReader::new(std::io::Cursor::new(data)).with_guessed_format().ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let image = reader.decode().ok()?.thumbnail(tw, th).to_rgba8();
    let (pw, ph) = (image.width(), image.height());
    Some((image.into_raw(), pw, ph))
}

/// Sheet pixel rectangle of an anchor.
/// Most source lines printed for an equation that has no layout.
pub(super) const MAX_FALLBACK_LINES: usize = 500;

/// The lines of `text` printed in place of an equation that has no layout: those of its first
/// `MAX_SOURCE_BYTES` (a longer source never lays out, and a file can carry megabytes) that fit a
/// frame `h` points tall at `line_h` points per line (at least the first), and never more than
/// [`MAX_FALLBACK_LINES`]. A single `pg.text` call would print every newline as `?`.
pub(super) fn fallback_lines(text: &str, h: f32, line_h: f32) -> impl Iterator<Item = &str> {
    let text = crate::cmd::equation::source_excerpt(text);
    let fit = h / line_h;
    let n = if fit >= MAX_FALLBACK_LINES as f32 {
        MAX_FALLBACK_LINES
    } else if fit >= 1.0 {
        fit as usize
    } else {
        1
    };
    text.lines().take(n)
}

/// A picture's border (Picture Border) for print: its colour and a solid stroke width in points
/// (`w` / 12700, 0.75 pt without one), scaled like every other printed length. The stroke is centred
/// on the picture's edge; dashes are not drawn.
pub(super) fn picture_border_stroke(wb: &Workbook, im: &gridcraft_model::Image, scale: f32) -> Option<(super::Rgb, f32)> {
    let b = im.border.as_ref()?;
    let c = rgb_of(b.color, wb)?;
    Some((c, (b.width_pt().max(0.0) * scale).clamp(0.0, 1600.0)))
}

fn anchor_rect(sh: &Sheet, a: &Anchor) -> (f64, f64, f64, f64) {
    (sh.col_left(a.cell.col) + a.dx as f64, sh.row_top(a.cell.row) + a.dy as f64, a.width.max(0.0) as f64, a.height.max(0.0) as f64)
}

/// Decodes an embedded picture to RGBA, downscaled to at most `max_w`×`max_h` pixels, unless the
/// PDF has no `room` left for it.
fn decode_image(data: &[u8], max_w: u32, max_h: u32, room: u64) -> Option<Decoded> {
    let (w, h) = crate::io::image_size(data)?;
    if w == 0 || h == 0 || w as u64 * h as u64 > 60_000_000 || !fits(room, w.min(max_w.max(1)), h.min(max_h.max(1))) {
        return None;
    }
    let img = image::load_from_memory(data).ok()?;
    let img = if img.width() > max_w.max(1) || img.height() > max_h.max(1) { img.thumbnail(max_w.max(1), max_h.max(1)) } else { img };
    let rgba = img.to_rgba8();
    let (pw, ph) = (rgba.width(), rgba.height());
    Some((rgba.into_raw(), pw, ph))
}

/// Parses an EMF or WMF picture.
fn parse_metafile(data: &[u8]) -> Option<crate::metafile::Drawing> {
    if crate::metafile::is_wmf(data) { crate::metafile::parse_wmf(data) } else { crate::metafile::parse_emf(data) }
}

/// Draws a parsed EMF picture into the frame `(x, y, w, h)`, in record order (text over the
/// shapes before it). Its bitmaps count towards
/// `image_bytes` and are left out past [`super::MAX_EMBEDDED_IMAGE_BYTES`].
pub(super) fn draw_metafile(pg: &mut Page, d: &crate::metafile::Drawing, frame: (f32, f32, f32, f32), image_bytes: &mut usize) {
    use crate::metafile::Item;
    let (x, y, w, h) = frame;
    let map = |p: &[f32; 2]| [x + p[0] * w, y + p[1] * h];
    // The rectangle region and the clip paths in force, applied together inside one q/Q pair.
    let mut clip_saved = false;
    let mut clipped_away = false;
    let mut region: Option<&Vec<[f32; 4]>> = None;
    let mut shapes: &[crate::metafile::ClipShape] = &[];
    for item in &d.items {
        if clipped_away && !matches!(item, Item::Clip(_) | Item::ClipPath(_)) {
            continue;
        }
        match item {
            Item::Path { subpaths, closed, fill, stroke, even_odd } => {
                let stroke = stroke.map(|(c, f)| (c, (f * w).max(0.1)));
                let rings: Vec<Vec<[f32; 2]>> = subpaths.iter().map(|s| s.iter().map(map).collect()).collect();
                if !*closed {
                    if let Some((c, lw)) = stroke {
                        for r in &rings {
                            pg.polyline(r, lw, c, &[]);
                        }
                    }
                } else if let [ring] = rings.as_slice() {
                    pg.polygon(ring, *fill, stroke);
                } else if *even_odd {
                    pg.polygons_even_odd(&rings, *fill, stroke);
                } else {
                    pg.polygons_nonzero(&rings, *fill, stroke);
                }
            }
            Item::Image { rect, rgba, size } => {
                let bytes = rgba.len();
                if image_bytes.saturating_add(bytes) <= super::MAX_EMBEDDED_IMAGE_BYTES {
                    *image_bytes += bytes;
                    pg.image_rgba(Rect::new(x + rect[0] * w, y + rect[1] * h, rect[2] * w, rect[3] * h), rgba, *size);
                }
            }
            Item::Clip(_) | Item::ClipPath(_) => {
                match item {
                    Item::Clip(r) => region = r.as_ref(),
                    Item::ClipPath(s) => shapes = s,
                    _ => {}
                }
                if clip_saved {
                    pg.restore();
                    clip_saved = false;
                }
                clipped_away = region.is_some_and(Vec::is_empty);
                if region.is_some() || !shapes.is_empty() {
                    pg.save();
                    clip_saved = true;
                }
                if let Some(rects) = region {
                    let rects: Vec<Rect> = rects.iter().map(|r| Rect::new(x + r[0] * w, y + r[1] * h, r[2] * w, r[3] * h)).collect();
                    pg.clip_rects(&rects);
                }
                for shape in shapes {
                    let rings: Vec<Vec<[f32; 2]>> = shape.subpaths.iter().map(|s| s.iter().map(map).collect()).collect();
                    pg.clip_polygons(&rings, shape.even_odd);
                }
            }
            Item::Text { origin, size, angle, text, face, bold, italic, color } => {
                // `size` is the em height as a fraction of the frame height.
                let size_pt = size * h;
                if !size_pt.is_finite() || size_pt < 0.5 {
                    continue;
                }
                let font = Font::styled(Font::family_for(face), *bold, *italic);
                let [px, py] = map(origin);
                if *angle == 0.0 {
                    pg.text(px, py, size_pt, font, *color, text);
                } else {
                    // `text_rotated` turns clockwise (radians); the run's angle is counter-clockwise.
                    pg.text_rotated(Point::new(px, py), size_pt, font, *color, text, -angle.to_radians());
                }
            }
        }
    }
    if clip_saved {
        pg.restore();
    }
}

/// Draws charts, pictures, shapes and sparklines overlapping the body block of a page.
/// `pics` memoizes decoded pictures for the whole render (one page at a time draws each
/// picture again, but the decode happens once).
pub(super) fn draw_objects(pg: &mut Page, wb: &Workbook, si: usize, sh: &Sheet, b: &Block, pics: &mut PicCache) {
    let block = b.range();
    let (sx0, sy0) = (sh.col_left(block.start.col), sh.row_top(block.start.row));
    let (sx1, sy1) = (sh.col_left(block.end.col.saturating_add(1)), sh.row_top(block.end.row.saturating_add(1)));
    let (bx, by) = (b.xs.first().copied().unwrap_or(0.0), b.ys.first().copied().unwrap_or(0.0));
    let (bw, bh) = (b.xs.last().copied().unwrap_or(bx) - bx, b.ys.last().copied().unwrap_or(by) - by);
    let visible = |r: (f64, f64, f64, f64)| r.2 > 0.0 && r.3 > 0.0 && r.0 < sx1 && r.0 + r.2 > sx0 && r.1 < sy1 && r.1 + r.3 > sy0;
    // An object moves with the row it is anchored to (rows print at their printed pitch); its
    // own size scales like every printed length.
    let place = |a: &Anchor, r: (f64, f64, f64, f64)| {
        (b.text_x(bx + ((r.0 - sx0) as f32) * b.k, r.2 as f32 * b.k), b.y(a.cell.row) + a.dy * b.k, r.2 as f32 * b.k, r.3 as f32 * b.k)
    };
    pg.save();
    pg.clip_rect(b.text_x(bx, bw), by, bw, bh);
    draw_sparklines(pg, wb, si, sh, b, block);
    // A linked picture without a cached copy has no bytes to draw.
    for (imi, im) in sh.images.iter().enumerate().filter(|(_, o)| !o.hidden && !o.no_print && !o.data.is_empty()) {
        let r = anchor_rect(sh, &im.anchor);
        if !visible(r) {
            continue;
        }
        let (x, y, w, h) = place(&im.anchor, r);
        // A cropped picture (`a:srcRect`) is drawn whole, scaled so its kept part fills the frame,
        // and clipped to the frame; an outset side leaves that side of the frame empty.
        let (px0, py0, pw0, ph0) = im.whole_picture_rect((x, y, w, h));
        let clip = im.crop.iter().any(|c| *c > 0.0);
        if clip {
            pg.save();
            pg.clip_rect(x, y, w, h);
        }
        if im.data.get(40..44) == Some(b" EMF") || crate::metafile::is_wmf(&im.data) {
            let drawing = pics.metafiles.entry((si, imi)).or_insert_with(|| parse_metafile(&im.data));
            if let Some(d) = drawing.as_ref() {
                draw_metafile(pg, d, (px0, py0, pw0, ph0), &mut pics.image_bytes);
            }
            if clip {
                pg.restore();
            }
            if let Some((c, width)) = picture_border_stroke(wb, im, b.scale) {
                pg.rect_stroke(x, y, w, h, width, c);
            }
            continue;
        }
        // About 150 dpi is plenty for print.
        let (mw, mh) = (((pw0 / 72.0) * 150.0).ceil().clamp(1.0, 4000.0) as u32, ((ph0 / 72.0) * 150.0).ceil().clamp(1.0, 4000.0) as u32);
        let room = pg.image_room();
        if let Some(decoded) = pics.get(PicKey::Floating(si, imi), || decode_image(&im.data, mw, mh, room)) {
            let (px, pw, ph) = &*decoded;
            pg.image_rgba(Rect::new(px0, py0, pw0, ph0), px, [*pw, *ph]);
        }
        if clip {
            pg.restore();
        }
        if let Some((c, width)) = picture_border_stroke(wb, im, b.scale) {
            pg.rect_stroke(x, y, w, h, width, c);
        }
    }
    // Embedded objects and ActiveX controls print their saved preview picture, stretched to their
    // place like a picture. One without a preview (or whose preview can't be decoded) draws nothing.
    for (oi, o) in sh.embedded_objects.iter().enumerate().filter(|(_, o)| o.print) {
        let Some(preview) = o.preview.as_ref().filter(|p| !p.data.is_empty()) else { continue };
        let r = anchor_rect(sh, &o.anchor);
        if !visible(r) {
            continue;
        }
        let (x, y, w, h) = place(&o.anchor, r);
        if preview.data.get(40..44) == Some(b" EMF") || crate::metafile::is_wmf(&preview.data) {
            let drawing = pics.preview_metafiles.entry((si, oi)).or_insert_with(|| parse_metafile(&preview.data));
            if let Some(d) = drawing.as_ref() {
                draw_metafile(pg, d, (x, y, w, h), &mut pics.image_bytes);
            }
            continue;
        }
        let (mw, mh) = (((w / 72.0) * 150.0).ceil().clamp(1.0, 4000.0) as u32, ((h / 72.0) * 150.0).ceil().clamp(1.0, 4000.0) as u32);
        let room = pg.image_room();
        if let Some(decoded) = pics.get(PicKey::Preview(si, oi), || decode_image(&preview.data, mw, mh, room)) {
            let (px, pw, ph) = &*decoded;
            pg.image_rgba(Rect::new(x, y, w, h), px, [*pw, *ph]);
        }
    }
    for shp in sh.shapes.iter().filter(|o| !o.hidden && !o.no_print) {
        let r = anchor_rect(sh, &shp.anchor);
        if !visible(r) {
            continue;
        }
        let (x, y, w, h) = place(&shp.anchor, r);
        if shp.kind == ShapeKind::Equation {
            let ink = rgb_of(shp.line, wb).unwrap_or([0, 0, 0]);
            match shp.math.get(&shp.text) {
                Some(Ok(list)) => crate::cmd::equation::draw_pdf(pg, list, (x, y, w, h), crate::cmd::equation::PADDING * b.k, ink),
                _ => {
                    // No layout (the source does not parse, or the file was past the layout
                    // budget): the source, one text run per line, as many as the frame holds.
                    let line_h = 12.0 * b.scale;
                    // A long line stays inside the frame; this clip nests in the block's.
                    pg.save();
                    pg.clip_rect(x, y, w, h);
                    for (i, line) in fallback_lines(&shp.text, h, line_h).enumerate() {
                        pg.text(x + 2.0 * b.k, y + line_h * (i + 1) as f32, 10.0 * b.scale, Font::Courier, ink, line);
                    }
                    pg.restore();
                }
            }
            continue;
        }
        draw_shape(pg, wb, shp, b, (x, y, w, h));
    }
    for (chi, ch) in sh.charts.iter().enumerate().filter(|(_, o)| !o.hidden && !o.no_print) {
        let r = anchor_rect(sh, &ch.anchor);
        if !visible(r) {
            continue;
        }
        let (x, y, _, _) = place(&ch.anchor, r);
        // As for pictures, each page gets its own copy of the drawing commands.
        let prims = pics.chart((si, chi), || {
            let data = gridcraft_chart::resolve(wb, si, ch);
            gridcraft_chart::render(ch, &data, r.2 as f32, r.3 as f32, &PdfMeasure)
        });
        if let Some(prims) = prims {
            draw_prims(pg, prims, Xf { ox: x, oy: y, k: b.k });
        }
    }
    // Form controls lie on top of charts, pictures and shapes.
    for c in sh.controls.iter().filter(|o| o.print) {
        let r = anchor_rect(sh, &c.anchor);
        if !visible(r) {
            continue;
        }
        draw_control(pg, c, b, place(&c.anchor, r));
    }
    pg.restore();
}

/// Draws a form control with "Print object" on: its box, mark and caption.
fn draw_control(pg: &mut Page, c: &gridcraft_model::FormControl, b: &Block, (x, y, w, h): (f32, f32, f32, f32)) {
    use gridcraft_model::ControlKind;
    const INK: [u8; 3] = [0, 0, 0];
    const EDGE: [u8; 3] = [0x80, 0x80, 0x80];
    let thin = (0.5 * b.k).max(0.25);
    let rect = |x: f32, y: f32, w: f32, h: f32| [[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
    let size = 8.0 * b.scale;
    let font = Font::Helvetica;
    // The caption on one line, clipped to the control.
    let caption = |pg: &mut Page, tx: f32, ty: f32| {
        if c.text.is_empty() {
            return;
        }
        let line = c.text.lines().next().unwrap_or("");
        pg.save();
        pg.clip_rect(x, y, w, h);
        pg.text(tx, ty, size, font, INK, line);
        pg.restore();
    };
    let mid = y + h / 2.0 + size * 0.35;
    let mark = (9.0 * b.k).min(h.max(0.0)).min(w.max(0.0));
    let (mx, my) = (x + 2.0 * b.k, y + (h - mark) / 2.0);
    match c.kind {
        ControlKind::CheckBox => {
            pg.polygon(&rect(mx, my, mark, mark), Some([255, 255, 255]), Some((INK, thin)));
            match c.value {
                1 => pg.polyline(
                    &[[mx + mark * 0.2, my + mark * 0.5], [mx + mark * 0.42, my + mark * 0.75], [mx + mark * 0.8, my + mark * 0.25]],
                    (1.0 * b.k).max(0.3),
                    INK,
                    &[],
                ),
                2 => pg.polygon(&rect(mx + mark * 0.25, my + mark * 0.25, mark * 0.5, mark * 0.5), Some(EDGE), None),
                _ => {}
            }
            caption(pg, mx + mark + 3.0 * b.k, mid);
        }
        ControlKind::OptionButton => {
            let circle = |cx: f32, cy: f32, r: f32| -> Vec<[f32; 2]> {
                (0..36)
                    .map(|i| {
                        let a = i as f32 / 36.0 * std::f32::consts::TAU;
                        [cx + r * a.cos(), cy + r * a.sin()]
                    })
                    .collect()
            };
            let (cx, cy, r) = (mx + mark / 2.0, my + mark / 2.0, mark / 2.0);
            pg.polygon(&circle(cx, cy, r), Some([255, 255, 255]), Some((INK, thin)));
            if c.value == 1 {
                pg.polygon(&circle(cx, cy, r * 0.45), Some(INK), None);
            }
            caption(pg, mx + mark + 3.0 * b.k, mid);
        }
        ControlKind::Button => {
            pg.polygon(&rect(x, y, w, h), Some([0xE6, 0xE6, 0xE6]), Some((EDGE, thin)));
            let tw = gridcraft_pdf::text_width(font, size, c.text.lines().next().unwrap_or(""));
            caption(pg, x + (w - tw) / 2.0, mid);
        }
        ControlKind::Label => caption(pg, x + 2.0 * b.k, y + size),
        ControlKind::GroupBox => {
            pg.polygon(&rect(x, y + size / 2.0, w, (h - size / 2.0).max(0.0)), None, Some((EDGE, thin)));
            caption(pg, x + 6.0 * b.k, y + size * 0.85);
        }
        ControlKind::DropDown => {
            pg.polygon(&rect(x, y, w, h), Some([255, 255, 255]), Some((EDGE, thin)));
            let aw = h.min(w).max(0.0);
            let ax = x + w - aw;
            pg.polygon(&rect(ax, y, aw, h), Some([0xE6, 0xE6, 0xE6]), Some((EDGE, thin)));
            let (cx, cy, s) = (ax + aw / 2.0, y + h / 2.0, aw * 0.2);
            pg.polygon(&[[cx - s, cy - s / 2.0], [cx + s, cy - s / 2.0], [cx, cy + s / 2.0]], Some(INK), None);
        }
        ControlKind::ListBox | ControlKind::Slider | ControlKind::Spin => {
            pg.polygon(&rect(x, y, w, h), Some([255, 255, 255]), Some((EDGE, thin)));
        }
    }
}

fn draw_sparklines(pg: &mut Page, wb: &Workbook, si: usize, sh: &Sheet, b: &Block, block: RangeRef) {
    let values_of = |sp: &gridcraft_model::Sparkline| -> Vec<Option<f64>> {
        match gridcraft_calc::evaluate(wb, si, sp.cell, &sp.source) {
            Value::Array(a) => a.iter().take(10_000).map(Value::as_f64).collect(),
            v => vec![v.as_f64()],
        }
    };
    if !sh.sparklines.iter().any(|sp| block.contains(sp.cell)) {
        return;
    }
    let groups = gridcraft_chart::SparklineGroupLimits::new(&sh.sparklines, values_of);
    for sp in &sh.sparklines {
        if !block.contains(sp.cell) {
            continue;
        }
        let vals = values_of(sp);
        let style = gridcraft_chart::sparkline_style(sp, &wb.theme, [0x15, 0x60, 0x82], &vals, &groups);
        let (x, y, w, h) = b.drawn_rect(RangeRef::cell(sp.cell));
        let (wpx, hpx) = (w / b.k, h / b.k);
        let mut prims = gridcraft_chart::render_sparkline_styled(sp.kind, &vals, &style, wpx, hpx);
        if sh.right_to_left {
            for prim in &mut prims {
                match prim {
                    gridcraft_chart::Prim::Rect { x, w, .. } => *x = wpx - *x - *w,
                    gridcraft_chart::Prim::Line { pts, .. } => pts.iter_mut().for_each(|p| p[0] = wpx - p[0]),
                    gridcraft_chart::Prim::Circle { cx, .. } => *cx = wpx - *cx,
                    _ => {}
                }
            }
        }
        draw_prims(pg, &prims, Xf { ox: x, oy: y, k: b.k });
    }
}

fn draw_shape(pg: &mut Page, wb: &Workbook, shp: &gridcraft_model::Shape, b: &Block, (x, y, w, h): (f32, f32, f32, f32)) {
    // The shape's own fill and outline, else what its theme style gives them.
    let fill = rgb_of(shp.drawn_fill(), wb);
    // `a:ln w` is in EMU (12700 per point), scaled like every other printed length; without it
    // the outline keeps the default hairline.
    let width = match shp.drawn_line_width_emu() {
        Some(emu) => (emu.max(0) as f32 / 12700.0 * b.scale).clamp(0.0, 1600.0),
        None => (0.75 * b.k).max(0.25),
    };
    let line = rgb_of(shp.drawn_line(), wb).filter(|_| !shp.format.no_line && !shp.style_hides_line()).map(|c| (c, width));
    let dash = outline_dash(shp, width);
    let dash = dash.as_slice();
    // The outer shadow first, under the shape: its outline moved, filled with the shadow colour
    // (a shape without a fill strokes it instead, as does a line).
    if let Some(((dx, dy), c)) = shape_shadow(wb, shp, b.scale) {
        let line_kind = matches!(shp.kind, ShapeKind::Line | ShapeKind::Arrow);
        let (sf, sl) = match (fill, line) {
            (Some(_), _) if !line_kind => (Some(c), None),
            (_, Some((_, lw))) => (None, Some((c, lw))),
            _ => (None, None),
        };
        if sf.is_some() || sl.is_some() {
            let sdash = if sf.is_some() { &[][..] } else { dash };
            draw_geometry(pg, shp, b, (x + dx, y + dy, w, h), sf, sl, sdash);
        }
    }
    draw_geometry(pg, shp, b, (x, y, w, h), fill, line, dash);
    if shp.text.is_empty() {
        return;
    }
    draw_shape_text(pg, wb, shp, b, (x, y, w, h));
}

/// Draws a shape's outline at `(x, y, w, h)`, filled with `fill` and stroked with `line`.
fn draw_geometry(
    pg: &mut Page,
    shp: &gridcraft_model::Shape,
    b: &Block,
    (x, y, w, h): (f32, f32, f32, f32),
    fill: Option<[u8; 3]>,
    line: Option<([u8; 3], f32)>,
    dash: &[f32],
) {
    match shp.kind {
        ShapeKind::Ellipse => {
            let pts: Vec<[f32; 2]> = (0..72)
                .map(|i| {
                    let a = i as f32 / 72.0 * std::f32::consts::TAU;
                    [x + w / 2.0 + w / 2.0 * a.cos(), y + h / 2.0 + h / 2.0 * a.sin()]
                })
                .collect();
            outline(pg, &placed(shp, (x, y, w, h), pts), fill, line, dash);
        }
        ShapeKind::Triangle => outline(pg, &placed(shp, (x, y, w, h), vec![[x + w / 2.0, y], [x + w, y + h], [x, y + h]]), fill, line, dash),
        ShapeKind::Line | ShapeKind::Arrow => {
            let c = line.map(|l| l.0).or(fill).unwrap_or([0, 0, 0]);
            let lw = (1.0 * b.k).max(0.3);
            let d = outline_dash(shp, lw);
            // The flips pick the diagonal and its direction; the rotation then turns it.
            let ((sx, sy), (ex, ey)) = shp.line_endpoints(w, h);
            let (cx, cy) = (f64::from(x) + f64::from(w) / 2.0, f64::from(y) + f64::from(h) / 2.0);
            let turn = |px: f32, py: f32| {
                let (tx, ty) = shp.rotate_point(cx, cy, (f64::from(x + px), f64::from(y + py)));
                (tx as f32, ty as f32)
            };
            let ((sx, sy), (ex, ey)) = (turn(sx, sy), turn(ex, ey));
            pg.stroke_line_dashed(gridcraft_pdf::Point::new(sx, sy), gridcraft_pdf::Point::new(ex, ey), lw, c, &d);
            if shp.kind == ShapeKind::Arrow {
                let ang = (ey - sy).atan2(ex - sx);
                let al = 8.0 * b.k;
                let p = |da: f32| [ex - al * (ang + da).cos(), ey - al * (ang + da).sin()];
                pg.polygon(&[[ex, ey], p(0.4), p(-0.4)], Some(c), None);
            }
        }
        ShapeKind::RoundedRectangle => outline(pg, &placed(shp, (x, y, w, h), rounded_rect_points((x, y, w, h))), fill, line, dash),
        ShapeKind::Freeform if draw_freeform(pg, shp, b, (x, y, w, h), fill, line, dash) => {}
        _ if draw_preset(pg, shp, b, (x, y, w, h), fill, line, dash) => {}
        _ => {
            outline(pg, &placed(shp, (x, y, w, h), vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]]), fill, line, dash);
        }
    }
}

/// Prints a shape's text in its box.
fn draw_shape_text(pg: &mut Page, wb: &Workbook, shp: &gridcraft_model::Shape, b: &Block, (x, y, w, h): (f32, f32, f32, f32)) {
    // The text turns with the shape about the box centre (the flips leave it readable).
    let angle = if shp.rotation.is_finite() { shp.rotation.to_radians() } else { 0.0 };
    let (sn, cs) = angle.sin_cos();
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    let turn = |[px, py]: [f32; 2]| {
        let (dx, dy) = (px - cx, py - cy);
        [cx + dx * cs - dy * sn, cy + dx * sn + dy * cs]
    };
    use gridcraft_model::{ShapeTextAlign, ShapeTextAnchor};
    let fm = &shp.format;
    let text_box = shp.kind == ShapeKind::TextBox;
    let size = fm.font_size.unwrap_or(11.0).clamp(1.0, 4000.0) * b.scale;
    let font = Font::styled(Font::family_for(fm.font.as_deref().unwrap_or("")), fm.bold, fm.italic);
    let color = shp.drawn_text_color().and_then(|c| rgb_of(c, wb)).unwrap_or([0, 0, 0]);
    let align = fm.align.unwrap_or(if text_box { ShapeTextAlign::Left } else { ShapeTextAlign::Center });
    let anchor = fm.anchor.unwrap_or(if text_box { ShapeTextAnchor::Top } else { ShapeTextAnchor::Middle });
    // `a:bodyPr` insets in EMU (§21.1.2.1.1 defaults: 91440 left and right, 45720 top and
    // bottom), in points at the page's scale.
    let inset = |v: Option<i32>, default: i32| (v.unwrap_or(default) as f32 / 12700.0 * b.scale).clamp(-1.0e4, 1.0e4);
    let (il, it, ir, ib) = (inset(fm.inset_left, 91440), inset(fm.inset_top, 45720), inset(fm.inset_right, 91440), inset(fm.inset_bottom, 45720));
    let lines = wrap_lines(&shp.text, font, size, (w - il - ir).max(size), TextDirection::Auto);
    let block_h = lines.len().min(500) as f32 * size * 1.2;
    let mut yy = match anchor {
        ShapeTextAnchor::Top => y + it,
        ShapeTextAnchor::Middle => y + it + (h - it - ib - block_h) / 2.0,
        ShapeTextAnchor::Bottom => y + h - ib - block_h,
    } + size * 0.8;
    for l in lines.iter().take(500) {
        let lw = gridcraft_pdf::text_width_with_direction(font, size, &l.text, l.direction);
        let lx = match align {
            ShapeTextAlign::Left => x + il,
            ShapeTextAlign::Center => x + il + (w - il - ir - lw) / 2.0,
            ShapeTextAlign::Right => x + w - ir - lw,
        };
        // WordArt's drop shadow: the line again, offset, in the shadow colour (under the text).
        if let Some(sc) = fm.text_shadow.and_then(|c| rgb_of(c, wb)) {
            let off = (size * 0.06).max(0.5);
            let [sx, sy] = turn([lx + off, yy + off]);
            pg.text_rotated_with_direction(Baseline { origin: Point::new(sx, sy), angle }, size, font, sc, &l.text, l.direction);
        }
        // WordArt's text outline, as on screen: the line in the outline colour, offset in eight
        // directions by half the outline width, under the filled text.
        if let Some((c, ow)) = fm.text_outline
            && let Some(oc) = rgb_of(c, wb)
        {
            let d = (ow * b.scale / 2.0).clamp(0.25, 20.0);
            for (dx, dy) in [(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (0.0, 1.0), (1.0, 1.0)] {
                let [ox, oy] = turn([lx + dx * d, yy + dy * d]);
                pg.text_rotated_with_direction(Baseline { origin: Point::new(ox, oy), angle }, size, font, oc, &l.text, l.direction);
            }
        }
        let [tx, ty] = turn([lx, yy]);
        pg.text_rotated_with_direction(Baseline { origin: Point::new(tx, ty), angle }, size, font, color, &l.text, l.direction);
        yy += size * 1.2;
    }
}

/// An outline's points as drawn: mirrored by the shape's flips, then turned by its rotation, both
/// about the centre of the box `(x, y, w, h)` (ECMA-376 Part 1 §20.1.7.6).
fn placed(shp: &gridcraft_model::Shape, (x, y, w, h): (f32, f32, f32, f32), mut pts: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    if !shp.flip_h && !shp.flip_v && shp.rotation == 0.0 {
        return pts;
    }
    let (cx, cy) = (f64::from(x) + f64::from(w) / 2.0, f64::from(y) + f64::from(h) / 2.0);
    for p in &mut pts {
        let (px, py) = shp.transform_point(cx, cy, (f64::from(p[0]), f64::from(p[1])));
        *p = [px as f32, py as f32];
    }
    pts
}

/// The PDF dash array of a shape's outline stroked `width` wide: its preset dash
/// (`a:prstDash`, ECMA-376 Part 1 §20.1.10.48) in units of the width; empty for a solid outline.
pub(super) fn outline_dash(shp: &gridcraft_model::Shape, width: f32) -> Vec<f32> {
    let width = if width.is_finite() { width.max(0.0) } else { 0.0 };
    shp.format.line_dash.map(|d| d.pattern().iter().map(|v| v * width).collect()).unwrap_or_default()
}

/// A closed polygon, filled with `fill` and outlined with `line`, dashed by `dash` (a PDF dash
/// array; empty for a solid outline).
fn outline(pg: &mut Page, pts: &[[f32; 2]], fill: Option<[u8; 3]>, line: Option<([u8; 3], f32)>, dash: &[f32]) {
    match line {
        Some((c, lw)) if !dash.is_empty() => {
            pg.polygon(pts, fill, None);
            let mut closed = pts.to_vec();
            if let Some(&first) = pts.first() {
                closed.push(first);
            }
            pg.polyline(&closed, lw, c, dash);
        }
        _ => pg.polygon(pts, fill, line),
    }
}

/// Most points one shape's outline flattens into, so a hostile path can't exhaust memory.
const MAX_OUTLINE_POINTS: usize = 200_000;

/// A rounded rectangle (`roundRect`, ECMA-376 Part 1 §20.1.10.56) with the default corner radius,
/// 16667/100000 of the shorter side, each corner a quarter ellipse of 6 segments.
fn rounded_rect_points((x, y, w, h): (f32, f32, f32, f32)) -> Vec<[f32; 2]> {
    const SEGS: usize = 6;
    let r = 0.16667 * w.abs().min(h.abs());
    // Corner centres and the angle each quarter arc starts at, clockwise from the top right.
    let corners = [(x + w - r, y + r, -90.0f32), (x + w - r, y + h - r, 0.0), (x + r, y + h - r, 90.0), (x + r, y + r, 180.0)];
    let mut pts = Vec::with_capacity(4 * (SEGS + 1));
    for (cx, cy, start) in corners {
        for i in 0..=SEGS {
            let a = (start + 90.0 * i as f32 / SEGS as f32).to_radians();
            pts.push([cx + r * a.cos(), cy + r * a.sin()]);
        }
    }
    pts
}

/// Draws a freeform's custom geometry paths (`a:custGeom`, §20.1.9.8) flattened into polygons and
/// polylines; false when there is nothing to draw, so the caller prints the box instead.
fn draw_freeform(
    pg: &mut Page,
    shp: &gridcraft_model::Shape,
    b: &Block,
    rect: (f32, f32, f32, f32),
    fill: Option<[u8; 3]>,
    line: Option<([u8; 3], f32)>,
    dash: &[f32],
) -> bool {
    let Some(geom) = shp.geometry.as_ref() else { return false };
    draw_paths(pg, shp, &geom.paths, b, rect, fill, line, dash)
}

/// Draws a preset shape kept in `geometry` (block arrows, chevron, diamond, …) by its own outline
/// from [`gridcraft_model::preset_paths`]; false for a preset without one, so the caller prints
/// the box instead. The outline's resolution is the box in hundredths of a point.
fn draw_preset(
    pg: &mut Page,
    shp: &gridcraft_model::Shape,
    b: &Block,
    rect: (f32, f32, f32, f32),
    fill: Option<[u8; 3]>,
    line: Option<([u8; 3], f32)>,
    dash: &[f32],
) -> bool {
    let Some(geom) = shp.geometry.as_ref() else { return false };
    let res = |v: f32| (v.abs() * 100.0).round().min(1.0e9) as i64;
    let Some(paths) = gridcraft_model::preset_paths(geom, res(rect.2), res(rect.3)) else { return false };
    draw_paths(pg, shp, &paths, b, rect, fill, line, dash)
}

/// Draws geometry paths flattened into polygons and polylines on the shape box; false when there
/// is nothing to draw.
#[allow(clippy::too_many_arguments)]
fn draw_paths(
    pg: &mut Page,
    shp: &gridcraft_model::Shape,
    paths: &[gridcraft_model::GeometryPath],
    b: &Block,
    rect: (f32, f32, f32, f32),
    fill: Option<[u8; 3]>,
    line: Option<([u8; 3], f32)>,
    dash: &[f32],
) -> bool {
    let mut budget = MAX_OUTLINE_POINTS;
    let mut drew = false;
    for path in paths {
        let line = line.filter(|_| path.stroke);
        let subs: Vec<Subpath> = flatten_path(path, rect, b.k, &mut budget)
            .into_iter()
            .map(|sub| Subpath { points: placed(shp, rect, sub.points), closed: sub.closed })
            .collect();
        // Several closed subpaths of one filled path are filled together, even-odd, so one inside
        // another is a hole (donut, frame). A single subpath prints as before.
        if path.fill && subs.iter().filter(|s| s.closed && s.points.len() >= 2).count() >= 2 {
            let mut rings = Vec::new();
            for sub in subs.into_iter().filter(|s| s.points.len() >= 2) {
                drew = true;
                if sub.closed {
                    rings.push(sub.points);
                } else if let Some((c, lw)) = line {
                    pg.polyline(&sub.points, lw, c, dash);
                }
            }
            match line {
                Some((c, lw)) if !dash.is_empty() => {
                    pg.polygons_even_odd(&rings, fill.map(|c| path.shade.apply(c)), None);
                    for ring in &rings {
                        outline(pg, ring, None, Some((c, lw)), dash);
                    }
                }
                _ => pg.polygons_even_odd(&rings, fill.map(|c| path.shade.apply(c)), line),
            }
            continue;
        }
        for sub in subs {
            if sub.points.len() < 2 {
                continue;
            }
            drew = true;
            if path.fill {
                outline(pg, &sub.points, fill.map(|c| path.shade.apply(c)), line, dash);
            } else if let Some((c, lw)) = line {
                if sub.closed {
                    outline(pg, &sub.points, None, Some((c, lw)), dash);
                } else {
                    pg.polyline(&sub.points, lw, c, dash);
                }
            }
        }
    }
    drew
}

struct Subpath {
    points: Vec<[f32; 2]>,
    closed: bool,
}

/// Flattens one geometry path into subpaths on the shape box, path coordinates stretched from the
/// path's `w` × `h` (the shape's extent in EMU when omitted). Spends at most `budget` points.
fn flatten_path(path: &gridcraft_model::GeometryPath, (x, y, w, h): (f32, f32, f32, f32), k: f32, budget: &mut usize) -> Vec<Subpath> {
    use gridcraft_model::PathCommand;
    let emu = |len: f32| f64::from(len) / f64::from(k) * 12_700.0;
    let pw = if path.w > 0 { path.w as f64 } else { emu(w) };
    let ph = if path.h > 0 { path.h as f64 } else { emu(h) };
    let (sx, sy) = (f64::from(w) / pw, f64::from(h) / ph);
    let map = |p: (f64, f64)| [(f64::from(x) + p.0 * sx) as f32, (f64::from(y) + p.1 * sy) as f32];
    let mut out: Vec<Subpath> = Vec::new();
    let mut cur: Vec<[f32; 2]> = Vec::new();
    // The current point and the current subpath's start, in path coordinates.
    let mut pos = (0.0f64, 0.0f64);
    let mut start = pos;
    let push = |cur: &mut Vec<[f32; 2]>, budget: &mut usize, p: (f64, f64)| {
        if *budget > 0 {
            *budget -= 1;
            cur.push(map(p));
        }
    };
    for cmd in &path.commands {
        if *budget == 0 {
            break;
        }
        // A drawing command after a close (or before any move) continues from the current point.
        if cur.is_empty() && !matches!(cmd, PathCommand::MoveTo(..) | PathCommand::Close) {
            push(&mut cur, budget, pos);
            start = pos;
        }
        match *cmd {
            PathCommand::MoveTo(px, py) => {
                if !cur.is_empty() {
                    out.push(Subpath { points: std::mem::take(&mut cur), closed: false });
                }
                pos = (px as f64, py as f64);
                start = pos;
                push(&mut cur, budget, pos);
            }
            PathCommand::LineTo(px, py) => {
                pos = (px as f64, py as f64);
                push(&mut cur, budget, pos);
            }
            PathCommand::CubicBezTo([c1, c2, e]) => {
                let (p0, p1, p2, p3) = (pos, (c1.0 as f64, c1.1 as f64), (c2.0 as f64, c2.1 as f64), (e.0 as f64, e.1 as f64));
                for i in 1..=8 {
                    let t = f64::from(i) / 8.0;
                    let u = 1.0 - t;
                    let (a, bb, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                    push(&mut cur, budget, (a * p0.0 + bb * p1.0 + c * p2.0 + d * p3.0, a * p0.1 + bb * p1.1 + c * p2.1 + d * p3.1));
                }
                pos = p3;
            }
            PathCommand::QuadBezTo([c1, e]) => {
                let (p0, p1, p2) = (pos, (c1.0 as f64, c1.1 as f64), (e.0 as f64, e.1 as f64));
                for i in 1..=8 {
                    let t = f64::from(i) / 8.0;
                    let u = 1.0 - t;
                    let (a, bb, c) = (u * u, 2.0 * u * t, t * t);
                    push(&mut cur, budget, (a * p0.0 + bb * p1.0 + c * p2.0, a * p0.1 + bb * p1.1 + c * p2.1));
                }
                pos = p2;
            }
            PathCommand::ArcTo { w_r, h_r, st_ang, sw_ang } => {
                // Visual angles turned into the ellipse's parameter; the sweep is at most one turn.
                let (wr, hr) = (w_r as f64, h_r as f64);
                let (st, sw) = gridcraft_model::arc_parameters(w_r, h_r, st_ang, sw_ang);
                let (cx, cy) = (pos.0 - wr * st.cos(), pos.1 - hr * st.sin());
                // One segment per 15° of sweep, at least 4.
                let segs = (sw.to_degrees().abs() / 15.0).ceil().clamp(4.0, 1440.0) as u32;
                for i in 1..=segs {
                    let a = st + sw * f64::from(i) / f64::from(segs);
                    pos = (cx + wr * a.cos(), cy + hr * a.sin());
                    push(&mut cur, budget, pos);
                }
            }
            PathCommand::Close => {
                if !cur.is_empty() {
                    out.push(Subpath { points: std::mem::take(&mut cur), closed: true });
                }
                pos = start;
            }
        }
    }
    if !cur.is_empty() {
        out.push(Subpath { points: cur, closed: false });
    }
    out
}

/// A shape's outer shadow for print: its offset in points times `scale` (x to the right, y down the
/// page) and its colour blended over white (PDF output has no transparency); `None` when the shape
/// has no outer shadow to draw.
pub(super) fn shape_shadow(wb: &gridcraft_model::Workbook, shp: &gridcraft_model::Shape, scale: f32) -> Option<((f32, f32), [u8; 3])> {
    let Some(gridcraft_model::ShapeEffects::OuterShadow(sh)) = shp.format.effects.as_ref() else { return None };
    let (dx, dy) = sh.offset_pt()?;
    let (rgb, alpha) = sh.rgba(&wb.theme)?;
    let scale = if scale.is_finite() { scale } else { 1.0 };
    let over_white = |c: u8| (255.0 - alpha * (255.0 - f32::from(c))).round().clamp(0.0, 255.0) as u8;
    Some(((dx * scale, dy * scale), rgb.map(over_white)))
}

#[cfg(test)]
mod metafile_clip_tests {
    use super::*;
    use crate::metafile::{Drawing, Item};
    use gridcraft_pdf::PdfDoc;

    #[test]
    fn picture_clips_are_balanced_and_empty_regions_skip_all_drawing() {
        let text = |value: &str| Item::Text {
            origin: [0.0, 0.5],
            size: 0.1,
            angle: 0.0,
            text: value.into(),
            face: "Arial".into(),
            bold: false,
            italic: false,
            color: [0, 0, 0],
        };
        let drawing = Drawing {
            items: vec![
                Item::Clip(Some(vec![[0.0, 0.0, 0.2, 1.0], [0.8, 0.0, 0.2, 1.0]])),
                text("bands"),
                Item::Clip(Some(vec![])),
                text("hidden"),
                Item::Image { rect: [0.0, 0.0, 1.0, 1.0], rgba: vec![255; 4], size: [1, 1] },
                Item::Path {
                    subpaths: vec![vec![[0.0, 0.0], [1.0, 1.0]]],
                    closed: false,
                    fill: None,
                    stroke: Some(([0, 0, 0], 1.0)),
                    even_odd: false,
                },
                Item::Clip(None),
                text("reset"),
                Item::Clip(Some(vec![[0.0, 0.0, 0.5, 0.5]])),
                text("last"),
            ],
        };
        let mut doc = PdfDoc::new();
        let pg = doc.add_page(200.0, 100.0);
        pg.save();
        pg.clip_rect(0.0, 0.0, 200.0, 100.0);
        let mut image_bytes = 0;
        draw_metafile(pg, &drawing, (10.0, 20.0, 100.0, 50.0), &mut image_bytes);
        pg.restore();
        assert_eq!(image_bytes, 0);
        let bytes = doc.finish().unwrap();
        let pdf = String::from_utf8_lossy(&bytes);
        assert!(pdf.contains("10 30 20 50 re\n90 30 20 50 re\nW n"));
        assert!(!pdf.contains("hidden"));
        assert!(!pdf.contains("/Subtype /Image"));
        assert!(pdf.contains("(bands) Tj"));
        assert!(pdf.contains("(reset) Tj"));
        assert!(pdf.contains("(last) Tj"));
        assert_eq!(pdf.lines().filter(|line| *line == "q").count(), 4);
        assert_eq!(pdf.lines().filter(|line| *line == "Q").count(), 4);
    }

    fn triangle(even_odd: bool) -> crate::metafile::ClipShape {
        crate::metafile::ClipShape { subpaths: vec![vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]], even_odd }
    }

    fn render(items: Vec<Item>) -> String {
        let mut doc = PdfDoc::new();
        let pg = doc.add_page(200.0, 100.0);
        let mut image_bytes = 0;
        draw_metafile(pg, &Drawing { items }, (10.0, 20.0, 100.0, 50.0), &mut image_bytes);
        String::from_utf8_lossy(&doc.finish().unwrap()).into_owned()
    }

    fn mark(name: &str) -> Item {
        Item::Text {
            origin: [0.1, 0.1],
            size: 0.1,
            angle: 0.0,
            text: name.into(),
            face: "Arial".into(),
            bold: false,
            italic: false,
            color: [0, 0, 0],
        }
    }

    #[test]
    fn clip_paths_add_polygon_clips_inside_balanced_saves() {
        let pdf = render(vec![
            Item::Clip(Some(vec![[0.0, 0.0, 0.5, 1.0]])),
            Item::ClipPath(vec![triangle(true), triangle(false)]),
            mark("both"),
            Item::Clip(None),
            mark("paths"),
            Item::ClipPath(vec![]),
            mark("none"),
        ]);
        // Frame (10, 20) 100 x 50 on a 100 pt high page: (0,0) -> (10, 80), (1,0) -> (110, 80), (0,1) -> (10, 30).
        assert!(pdf.contains("10 80 m 110 80 l 10 30 l h\nW* n"), "{pdf}");
        assert!(pdf.contains("10 80 m 110 80 l 10 30 l h\nW n"), "{pdf}");
        let before = |a: &str, b: &str| pdf.find(a).zip(pdf.find(b)).is_some_and(|(x, y)| x < y);
        // The rect clip comes first, then the shapes; each change restores before re-clipping.
        assert!(before("re\nW n", "W* n"));
        assert_eq!(pdf.matches("W* n").count(), 2, "both the rect+paths and the paths-only state clip: {pdf}");
        assert!(before("(paths) Tj", "(none) Tj"));
        // Each of the first three clip items opens one save; the empty path list closes the last.
        assert_eq!(pdf.lines().filter(|line| *line == "q").count(), 3);
        assert_eq!(pdf.lines().filter(|line| *line == "Q").count(), 3);
        let none = pdf.find("(none) Tj").unwrap_or(0);
        assert!(pdf.get(..none).is_some_and(|head| head.rfind("Q\n") > head.rfind("W* n")), "{pdf}");
    }

    #[test]
    fn clip_paths_survive_an_empty_rect_region() {
        let pdf = render(vec![Item::Clip(Some(vec![])), Item::ClipPath(vec![triangle(true)]), mark("hidden"), Item::Clip(None), mark("shown")]);
        assert!(!pdf.contains("hidden"));
        assert!(pdf.contains("(shown) Tj"));
        // The path clip set while everything was clipped away still applies afterwards.
        let shown = pdf.find("(shown) Tj").unwrap_or(0);
        assert!(pdf.get(..shown).is_some_and(|head| head.rfind("W* n") > head.rfind("Q\n")), "{pdf}");
        assert_eq!(pdf.lines().filter(|line| *line == "q").count(), pdf.lines().filter(|line| *line == "Q").count());
    }
}
