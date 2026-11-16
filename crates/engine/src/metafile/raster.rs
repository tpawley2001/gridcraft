//! Paints a parsed metafile [`Drawing`] into an RGBA bitmap for on-screen display.
//!
//! Filled paths are scanline-filled (nonzero or even-odd winding, sampled at pixel centres),
//! strokes are drawn as one filled quad per segment, and bitmaps are stretched with
//! nearest-neighbour sampling and blended over what is below. Every pixel is painted only inside
//! the current clip region (`Item::Clip`) and inside every current clip path (`Item::ClipPath`),
//! tested at its centre. Text runs are left to the caller,
//! which has the fonts.

use super::{ClipShape, Drawing, Item, MAX_POINTS};

/// Most pixels in the bitmap (4096 x 4096).
const MAX_PIXELS: u64 = 16_777_216;

/// Paints `d` into a `width` x `height` RGBA8 bitmap (unpremultiplied, rows top-down,
/// transparent where nothing is drawn). The picture's frame (0..1, 0..1) maps onto the whole
/// bitmap. `None` when a side is 0 or width * height > 16_777_216.
pub fn rasterize(d: &Drawing, width: u32, height: u32) -> Option<Vec<u8>> {
    if width == 0 || height == 0 || u64::from(width) * u64::from(height) > MAX_PIXELS {
        return None;
    }
    let len = usize::try_from(u64::from(width) * u64::from(height) * 4).ok()?;
    let mut canvas = Canvas { w: width as usize, h: height as usize, px: vec![0; len], clip: None };
    let (sx, sy) = (width as f32, height as f32);
    let mut budget = MAX_POINTS;
    // The rectangle mask and the path masks, combined into `canvas.clip` whenever one changes.
    let mut rect_mask: Option<Vec<bool>> = None;
    let mut path_mask: Option<Vec<bool>> = None;
    for item in &d.items {
        if budget == 0 {
            break;
        }
        match item {
            Item::Path { subpaths, closed, fill, stroke, even_odd } => {
                let points: usize = subpaths.iter().map(Vec::len).fold(0, usize::saturating_add);
                if points > budget {
                    break;
                }
                budget -= points;
                let scaled: Vec<Vec<[f32; 2]>> = subpaths.iter().map(|sp| sp.iter().map(|p| [p[0] * sx, p[1] * sy]).collect()).collect();
                if let (Some(rgb), true) = (fill, closed) {
                    let mut edges = Vec::new();
                    for sp in &scaled {
                        ring_edges(sp, &mut edges);
                    }
                    canvas.fill(&mut edges, *even_odd, *rgb);
                }
                if let Some((rgb, w)) = stroke {
                    let lw = if w.is_finite() { (w * sx).max(1.0) } else { 1.0 };
                    for sp in &scaled {
                        canvas.polyline(sp, *closed, lw, *rgb);
                    }
                }
            }
            Item::Image { rect, rgba, size } => {
                budget = budget.saturating_sub(1);
                canvas.image([rect[0] * sx, rect[1] * sy, rect[2] * sx, rect[3] * sy], rgba, *size);
            }
            Item::Text { .. } => {}
            Item::ClipPath(shapes) => {
                let points: usize = shapes.iter().flat_map(|s| &s.subpaths).map(Vec::len).fold(0, usize::saturating_add);
                if points > budget {
                    break;
                }
                budget -= points;
                path_mask = (!shapes.is_empty()).then(|| path_clip_mask(shapes, canvas.w, canvas.h));
                canvas.clip = combine_masks(&rect_mask, &path_mask);
            }
            Item::Clip(None) => {
                rect_mask = None;
                canvas.clip = combine_masks(&rect_mask, &path_mask);
            }
            Item::Clip(Some(rects)) => {
                if rects.len() > budget {
                    break;
                }
                budget -= rects.len();
                rect_mask = Some(clip_mask(rects, canvas.w, canvas.h));
                canvas.clip = combine_masks(&rect_mask, &path_mask);
            }
        }
    }
    Some(canvas.px)
}

/// A polygon edge in pixel coordinates, `y0 < y1`; `dir` is +1 when it ran downwards.
#[derive(Clone, Copy)]
struct Edge {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    dir: i32,
}

/// Adds the edges of the closed ring `pts` (the last point joins the first). Horizontal edges
/// and edges with non-finite ends are left out.
fn ring_edges(pts: &[[f32; 2]], out: &mut Vec<Edge>) {
    let n = pts.len();
    if n < 2 {
        return;
    }
    for i in 0..n {
        let (Some(a), Some(b)) = (pts.get(i), pts.get((i + 1) % n)) else { continue };
        push_edge(*a, *b, out);
    }
}

fn push_edge(a: [f32; 2], b: [f32; 2], out: &mut Vec<Edge>) {
    if !(a[0].is_finite() && a[1].is_finite() && b[0].is_finite() && b[1].is_finite()) || a[1] == b[1] {
        return;
    }
    if a[1] < b[1] {
        out.push(Edge { x0: a[0], y0: a[1], x1: b[0], y1: b[1], dir: 1 });
    } else {
        out.push(Edge { x0: b[0], y0: b[1], x1: a[0], y1: a[1], dir: -1 });
    }
}

struct Canvas {
    w: usize,
    h: usize,
    px: Vec<u8>,
    /// One flag per pixel, set where drawing is allowed; `None` = no clip.
    clip: Option<Vec<bool>>,
}

/// The pixels (row-major, `w` x `h`) whose centres lie in the union of the picture-relative
/// `rects` ([x, y, w, h], half-open). A rect with a non-finite value or no area holds no pixel.
fn clip_mask(rects: &[[f32; 4]], w: usize, h: usize) -> Vec<bool> {
    let mut mask = vec![false; w.saturating_mul(h)];
    let (sx, sy) = (w as f32, h as f32);
    for r in rects {
        let [x, y, rw, rh] = *r;
        if !r.iter().all(|v| v.is_finite()) || rw <= 0.0 || rh <= 0.0 {
            continue;
        }
        let (c0, c1) = (row_from(x * sx - 0.5, w), row_from((x + rw) * sx - 0.5, w));
        let (r0, r1) = (row_from(y * sy - 0.5, h), row_from((y + rh) * sy - 0.5, h));
        for row in r0..r1 {
            if let Some(cells) = mask.get_mut(row * w + c0..row * w + c1.max(c0)) {
                cells.fill(true);
            }
        }
    }
    mask
}

/// Both masks (a pixel is allowed when every present mask allows it); `None` when neither is set.
fn combine_masks(a: &Option<Vec<bool>>, b: &Option<Vec<bool>>) -> Option<Vec<bool>> {
    match (a, b) {
        (None, None) => None,
        (Some(m), None) | (None, Some(m)) => Some(m.clone()),
        (Some(a), Some(b)) => Some(a.iter().zip(b).map(|(x, y)| *x && *y).collect()),
    }
}

/// The pixels (row-major, `w` x `h`) whose centres lie inside every one of `shapes`
/// (picture-relative, each subpath closed, under the shape's fill rule).
fn path_clip_mask(shapes: &[ClipShape], w: usize, h: usize) -> Vec<bool> {
    let (sx, sy) = (w as f32, h as f32);
    let mut mask = vec![true; w.saturating_mul(h)];
    let mut inside = vec![false; w.saturating_mul(h)];
    for shape in shapes {
        inside.fill(false);
        let mut edges = Vec::new();
        for sp in &shape.subpaths {
            let scaled: Vec<[f32; 2]> = sp.iter().map(|p| [p[0] * sx, p[1] * sy]).collect();
            ring_edges(&scaled, &mut edges);
        }
        scan(&mut edges, shape.even_odd, h, |row, xa, xb| {
            let (x0, x1) = (row_from(xa - 0.5, w), row_from(xb - 0.5, w));
            if let Some(cells) = inside.get_mut(row * w + x0..row * w + x1.max(x0)) {
                cells.fill(true);
            }
        });
        for (m, i) in mask.iter_mut().zip(&inside) {
            *m = *m && *i;
        }
    }
    mask
}

/// Scanline-fills the polygon made of `edges` over rows `0..h`, sampling pixel centres: calls
/// `span(row, xa, xb)` for every inside run of `row` between the crossings `xa` and `xb`.
fn scan(edges: &mut [Edge], even_odd: bool, h: usize, mut span: impl FnMut(usize, f32, f32)) {
    if edges.is_empty() {
        return;
    }
    edges.sort_by(|a, b| a.y0.total_cmp(&b.y0));
    let top = edges.iter().map(|e| e.y0).fold(f32::INFINITY, f32::min);
    let bottom = edges.iter().map(|e| e.y1).fold(f32::NEG_INFINITY, f32::max);
    let first = row_from(top - 0.5, h);
    let last = row_from(bottom - 0.5, h);
    let mut next = 0;
    let mut active: Vec<Edge> = Vec::new();
    let mut hits: Vec<(f32, i32)> = Vec::new();
    for row in first..last {
        let yc = row as f32 + 0.5;
        while let Some(e) = edges.get(next) {
            if e.y0 > yc {
                break;
            }
            active.push(*e);
            next += 1;
        }
        active.retain(|e| e.y1 > yc);
        hits.clear();
        for e in active.iter().filter(|e| e.y0 <= yc) {
            let t = (yc - e.y0) / (e.y1 - e.y0);
            hits.push((e.x0 + (e.x1 - e.x0) * t, e.dir));
        }
        hits.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut winding = 0;
        for pair in hits.windows(2) {
            let [(xa, d), (xb, _)] = *pair else { continue };
            winding += d;
            let inside = if even_odd { winding % 2 != 0 } else { winding != 0 };
            if inside {
                span(row, xa, xb);
            }
        }
    }
}

impl Canvas {
    /// Fills the polygon made of `edges` with `rgb`, sampling pixel centres.
    fn fill(&mut self, edges: &mut [Edge], even_odd: bool, rgb: [u8; 3]) {
        let h = self.h;
        scan(edges, even_odd, h, |row, xa, xb| self.span(row, xa, xb, rgb));
    }

    /// Paints the pixels of `row` whose centres lie in `[xa, xb)`.
    fn span(&mut self, row: usize, xa: f32, xb: f32, rgb: [u8; 3]) {
        let x0 = row_from(xa - 0.5, self.w);
        let x1 = row_from(xb - 0.5, self.w);
        let start = (row * self.w + x0) * 4;
        let end = (row * self.w + x1) * 4;
        let Some(px) = self.px.get_mut(start..end.max(start)) else { return };
        let pixels = px.as_chunks_mut::<4>().0;
        match &self.clip {
            None => pixels.fill([rgb[0], rgb[1], rgb[2], 255]),
            Some(mask) => {
                let Some(allowed) = mask.get(row * self.w + x0..row * self.w + x1.max(x0)) else { return };
                for (p, ok) in pixels.iter_mut().zip(allowed) {
                    if *ok {
                        *p = [rgb[0], rgb[1], rgb[2], 255];
                    }
                }
            }
        }
    }

    /// Strokes `pts` as `lw`-pixel-wide segments (and the closing one when `closed`).
    fn polyline(&mut self, pts: &[[f32; 2]], closed: bool, lw: f32, rgb: [u8; 3]) {
        let n = pts.len();
        let segments = if closed && n > 2 { n } else { n.saturating_sub(1) };
        if n == 1
            && let Some(p) = pts.first()
        {
            self.segment(*p, *p, lw, rgb);
        }
        for i in 0..segments {
            let (Some(a), Some(b)) = (pts.get(i), pts.get((i + 1) % n)) else { continue };
            self.segment(*a, *b, lw, rgb);
        }
    }

    /// One stroke segment: a quad `lw` wide around a..b, with a square cap of `lw` on each end
    /// for wide lines so consecutive segments join without notches.
    fn segment(&mut self, a: [f32; 2], b: [f32; 2], lw: f32, rgb: [u8; 3]) {
        if !(a[0].is_finite() && a[1].is_finite() && b[0].is_finite() && b[1].is_finite()) {
            return;
        }
        let h = lw / 2.0;
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = (dx * dx + dy * dy).sqrt();
        let mut edges = Vec::with_capacity(4);
        if len > f32::EPSILON {
            let (nx, ny) = (-dy / len * h, dx / len * h);
            let quad = [[a[0] + nx, a[1] + ny], [b[0] + nx, b[1] + ny], [b[0] - nx, b[1] - ny], [a[0] - nx, a[1] - ny]];
            ring_edges(&quad, &mut edges);
            self.fill(&mut edges, false, rgb);
        }
        if lw >= 3.0 || len <= f32::EPSILON {
            for p in [a, b] {
                edges.clear();
                ring_edges(&[[p[0] - h, p[1] - h], [p[0] + h, p[1] - h], [p[0] + h, p[1] + h], [p[0] - h, p[1] + h]], &mut edges);
                self.fill(&mut edges, false, rgb);
            }
        }
    }

    /// Stretches the `size` bitmap `rgba` into `rect` = [x, y, w, h] (pixels), nearest
    /// neighbour, blended over the canvas.
    fn image(&mut self, rect: [f32; 4], rgba: &[u8], size: [u32; 2]) {
        let [x, y, w, h] = rect;
        let [iw, ih] = size;
        if iw == 0 || ih == 0 || !rect.iter().all(|v| v.is_finite()) || w == 0.0 || h == 0.0 {
            return;
        }
        let need = u64::from(iw) * u64::from(ih) * 4;
        if (rgba.len() as u64) < need {
            return;
        }
        let (left, right) = if w > 0.0 { (x, x + w) } else { (x + w, x) };
        let (top, bottom) = if h > 0.0 { (y, y + h) } else { (y + h, y) };
        let (c0, c1) = (row_from(left - 0.5, self.w), row_from(right - 0.5, self.w));
        let (r0, r1) = (row_from(top - 0.5, self.h), row_from(bottom - 0.5, self.h));
        for row in r0..r1 {
            let v = ((row as f32 + 0.5 - y) / h * ih as f32).floor();
            let sy = (v.max(0.0) as u32).min(ih - 1);
            for col in c0..c1 {
                let u = ((col as f32 + 0.5 - x) / w * iw as f32).floor();
                let sx = (u.max(0.0) as u32).min(iw - 1);
                let si = ((u64::from(sy) * u64::from(iw) + u64::from(sx)) * 4) as usize;
                let at = row * self.w + col;
                if let Some(mask) = &self.clip
                    && !mask.get(at).copied().unwrap_or(false)
                {
                    continue;
                }
                let di = at * 4;
                let (Some(src), Some(dst)) = (rgba.get(si..si + 4), self.px.get_mut(di..di + 4)) else { continue };
                blend(dst, src);
            }
        }
    }
}

/// The first pixel index whose centre is at or past `v + 0.5`, clamped to `0..=n`.
fn row_from(v: f32, n: usize) -> usize {
    let c = v.ceil();
    if c.is_nan() || c <= 0.0 {
        0
    } else if c >= n as f32 {
        n
    } else {
        c as usize
    }
}

/// Source-over blending of unpremultiplied RGBA `src` onto `dst`.
fn blend(dst: &mut [u8], src: &[u8]) {
    let (Some(&sa), Some(&da)) = (src.get(3), dst.get(3)) else { return };
    if sa == 255 || da == 0 {
        dst.copy_from_slice(src);
        return;
    }
    if sa == 0 {
        return;
    }
    let (sa, da) = (f32::from(sa) / 255.0, f32::from(da) / 255.0);
    let oa = sa + da * (1.0 - sa);
    for (d, s) in dst.iter_mut().zip(src).take(3) {
        let c = (f32::from(*s) * sa + f32::from(*d) * da * (1.0 - sa)) / oa;
        *d = c.round().clamp(0.0, 255.0) as u8;
    }
    if let Some(a) = dst.get_mut(3) {
        *a = (oa * 255.0).round().clamp(0.0, 255.0) as u8;
    }
}
