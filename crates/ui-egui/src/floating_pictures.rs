//! Floating pictures (Insert › Pictures) as textures: decoded once at about the size they are
//! drawn, and kept in a cache per egui context that is bounded by bytes. The cache used to be
//! process-wide, with no limit, decoding every picture at full size and keeping it until the app
//! closed, after its workbook was closed too.

use std::collections::HashMap;
use std::io::Cursor;
use std::sync::{Arc, Mutex};

use egui::TextureHandle;
use gridcraft_engine::metafile::{self, Item};
use gridcraft_engine::model::Image;

/// Larger pictures are not decoded: the header is read first, so nothing is allocated for them.
const MAX_SIDE: u32 = 16_384;
const MAX_PIXELS: u64 = 64_000_000;
const MAX_DECODE_BYTES: u64 = 512 * 1024 * 1024;
/// A texture is never wider or taller than this (nor than the GPU allows).
const MAX_TEXTURE_SIDE: u32 = 4096;
/// The smallest texture side, so a picture drawn small and zoomed in a little isn't decoded again.
const MIN_TEXTURE_SIDE: u32 = 64;
/// Pictures drawn in the last frame stay whatever this says, so none turns into a placeholder;
/// the others are dropped, least recently drawn first, to keep the cache under it.
const MAX_CACHE_BYTES: usize = 128 * 1024 * 1024;
const MAX_CACHE_ITEMS: usize = 4096;

/// A picture: its workbook, its object id there, and its size in bytes (object ids are per
/// workbook, so two open workbooks can both have a picture 1).
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
struct Key {
    doc: u64,
    id: u32,
    len: usize,
}

#[derive(Default)]
struct Cache {
    entries: HashMap<Key, Entry>,
    bytes: usize,
    /// The open workbooks when the cache was last pruned.
    docs: Vec<u64>,
}

/// A decoded picture: its texture, and for a metafile the text runs drawn over it (the texture
/// holds its shapes and bitmaps only).
#[derive(Clone)]
pub(crate) struct Picture {
    pub(crate) texture: TextureHandle,
    texts: Arc<[TextRun]>,
}

/// A metafile text run, in picture-relative coordinates (see [`metafile::Item::Text`]).
#[derive(Clone, Debug, PartialEq)]
struct TextRun {
    origin: [f32; 2],
    size: f32,
    /// Degrees, counter-clockwise (the font's escapement, as in [`metafile::Item::Text`]).
    angle: f32,
    text: String,
    color: [u8; 3],
    /// The clip region current when the run was drawn (see [`metafile::Item::Clip`]): `None` =
    /// the whole picture, `Some(empty)` = hidden.
    clip: Option<Arc<[[f32; 4]]>>,
}

/// What [`decode`] gives: the image, whether it is the whole picture, and its text runs.
struct Decoded {
    image: egui::ColorImage,
    complete: bool,
    texts: Arc<[TextRun]>,
}

struct Entry {
    /// `None` when the picture can't be decoded: kept, so it isn't tried again every frame.
    picture: Option<Picture>,
    bytes: usize,
    /// The longest side it was decoded for; `u32::MAX` when it holds all there is (the source
    /// size or the largest texture allowed), or when it can't be decoded.
    side: u32,
    used: u64,
}

impl Cache {
    /// Drops the pictures of workbooks that are no longer open.
    fn forget_closed(&mut self, open: &[u64]) {
        if self.docs == open {
            return;
        }
        self.entries.retain(|key, entry| {
            let keep = open.contains(&key.doc);
            if !keep {
                self.bytes = self.bytes.saturating_sub(entry.bytes);
            }
            keep
        });
        self.docs = open.to_vec();
    }

    /// The texture for picture `key` drawn with its longer side `want` pixels long.
    fn texture(&mut self, ctx: &egui::Context, key: Key, data: &[u8], want: u32) -> Option<Picture> {
        let frame = ctx.cumulative_frame_nr();
        let side = texture_side(want, ctx.input(|i| i.max_texture_side));
        if let Some(entry) = self.entries.get_mut(&key) {
            entry.used = frame;
            if entry.side >= side {
                return entry.picture.clone();
            }
        }
        // Not cached, or drawn larger than it was decoded for: decode it again at the new size.
        if let Some(old) = self.entries.remove(&key) {
            self.bytes = self.bytes.saturating_sub(old.bytes);
        }
        let decoded = decode(data, side);
        let bytes = decoded.as_ref().map_or(0, |d| d.image.pixels.len().saturating_mul(4));
        while self.entries.len() >= MAX_CACHE_ITEMS || self.bytes.saturating_add(bytes) > MAX_CACHE_BYTES {
            let oldest = self.entries.iter().filter(|(_, e)| e.used.saturating_add(1) < frame).min_by_key(|(_, e)| e.used).map(|(key, _)| *key);
            let Some(oldest) = oldest else { break };
            if let Some(entry) = self.entries.remove(&oldest) {
                self.bytes = self.bytes.saturating_sub(entry.bytes);
            }
        }
        let (picture, side) = match decoded {
            Some(Decoded { image, complete, texts }) => {
                let texture = ctx.load_texture(format!("img{}", key.id), image, egui::TextureOptions::LINEAR);
                (Some(Picture { texture, texts }), if complete { u32::MAX } else { side })
            }
            None => (None, u32::MAX),
        };
        // Eviction only frees entries used before this frame, so a workbook covered in same-frame
        // pictures can leave the cache unable to make room. Then draw the texture without
        // retaining it: the handle is dropped at the end of the frame and the GPU memory goes
        // with it, instead of the budget being outflanked (finding: cache admission).
        if self.entries.len() >= MAX_CACHE_ITEMS || self.bytes.saturating_add(bytes) > MAX_CACHE_BYTES {
            return picture;
        }
        self.bytes = self.bytes.saturating_add(bytes);
        self.entries.insert(key, Entry { picture: picture.clone(), bytes, side, used: frame });
        picture
    }
}

/// The texture side for a picture drawn `want` pixels long: the next power of two or three
/// quarters of one (…, 768, 1024, 1536, 2048), so zooming in decodes it again only at every
/// half or third larger, within the smallest and largest sides allowed.
fn texture_side(want: u32, gpu_max: usize) -> u32 {
    let max = MAX_TEXTURE_SIDE.min(u32::try_from(gpu_max).unwrap_or(u32::MAX)).max(1);
    let want = want.max(MIN_TEXTURE_SIDE);
    let Some(p) = want.checked_next_power_of_two() else { return max };
    let side = if want <= p / 4 * 3 { p / 4 * 3 } else { p };
    side.min(max)
}

/// Decodes a picture to fit a `side` × `side` square, and says whether that is the whole picture
/// (it was no larger, or `side` is as large as a texture may be).
fn decode(data: &[u8], side: u32) -> Option<Decoded> {
    if data.get(40..44) == Some(b" EMF") || metafile::is_wmf(data) {
        return decode_metafile(data, side);
    }
    let format = image::guess_format(data).ok()?;
    let (w, h) = image::ImageReader::with_format(Cursor::new(data), format).into_dimensions().ok()?;
    if w == 0 || h == 0 || w > MAX_SIDE || h > MAX_SIDE || u64::from(w) * u64::from(h) > MAX_PIXELS {
        return None;
    }
    let mut reader = image::ImageReader::with_format(Cursor::new(data), format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(MAX_DECODE_BYTES);
    reader.limits(limits);
    let mut picture = reader.decode().ok()?;
    let complete = w.max(h) <= side || side >= MAX_TEXTURE_SIDE;
    if w.max(h) > side {
        picture = picture.thumbnail(side, side);
    }
    let rgba = picture.into_rgba8();
    let image = egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw());
    Some(Decoded { image, complete, texts: Arc::from(Vec::new()) })
}

/// Paints an EMF or WMF picture's shapes and bitmaps into a texture whose longer side is
/// `side`, in the shape of its frame; its unrotated text runs are kept to be drawn over it.
/// Vector pictures can be drawn at any size, so the texture is only complete at the largest
/// side allowed: drawn larger later, the picture is painted again at the new size.
fn decode_metafile(data: &[u8], side: u32) -> Option<Decoded> {
    let drawing = if metafile::is_wmf(data) { metafile::parse_wmf(data)? } else { metafile::parse_emf(data)? };
    let (w, h) = fit(metafile_aspect(data), side.clamp(1, MAX_TEXTURE_SIDE));
    let rgba = metafile::rasterize(&drawing, w, h)?;
    let image = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
    Some(Decoded { image, complete: side >= MAX_TEXTURE_SIDE, texts: Arc::from(text_runs(drawing.items)) })
}

/// The non-blank text runs of a drawing, each with the clip region current where it
/// was drawn. Clip paths (`Item::ClipPath`) narrow a run's region to their bounding boxes.
fn text_runs(items: Vec<Item>) -> Vec<TextRun> {
    let mut region: Option<Vec<[f32; 4]>> = None;
    let mut shapes: Option<[f32; 4]> = None;
    let mut clip: Option<Arc<[[f32; 4]]>> = None;
    let mut texts = Vec::new();
    for item in items {
        match item {
            Item::Clip(c) => {
                region = c;
                clip = run_clip(region.as_deref(), shapes);
            }
            Item::ClipPath(list) => {
                shapes = shapes_bounds(&list);
                clip = run_clip(region.as_deref(), shapes);
            }
            Item::Text { origin, size, angle, text, color, .. } if !text.trim().is_empty() => {
                texts.push(TextRun { origin, size, angle, text, color, clip: clip.clone() });
            }
            _ => {}
        }
    }
    texts
}

/// The intersection of the clip shapes' bounding boxes ([x, y, w, h], possibly empty); `None`
/// when there is no shape.
fn shapes_bounds(shapes: &[metafile::ClipShape]) -> Option<[f32; 4]> {
    let mut out: Option<[f32; 4]> = None;
    for shape in shapes {
        let pts = shape.subpaths.iter().flatten().filter(|p| p[0].is_finite() && p[1].is_finite());
        let (mut l, mut t, mut r, mut b) = (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
        for p in pts {
            l = l.min(p[0]);
            t = t.min(p[1]);
            r = r.max(p[0]);
            b = b.max(p[1]);
        }
        let bounds = if l <= r && t <= b { [l, t, r - l, b - t] } else { [0.0; 4] };
        out = Some(match out {
            None => bounds,
            Some(prev) => rect_overlap(prev, bounds).unwrap_or([0.0; 4]),
        });
    }
    out
}

fn rect_overlap(a: [f32; 4], b: [f32; 4]) -> Option<[f32; 4]> {
    let (l, t) = (a[0].max(b[0]), a[1].max(b[1]));
    let (r, btm) = ((a[0] + a[2]).min(b[0] + b[2]), (a[1] + a[3]).min(b[1] + b[3]));
    (r > l && btm > t).then_some([l, t, r - l, btm - t])
}

/// A text run's clip: the rectangle `region` (`None` = whole picture) narrowed to `shapes`, the
/// clip paths' bounding box.
fn run_clip(region: Option<&[[f32; 4]]>, shapes: Option<[f32; 4]>) -> Option<Arc<[[f32; 4]]>> {
    let Some(bounds) = shapes else { return region.map(Arc::from) };
    let rects: Vec<[f32; 4]> = match region {
        None => rect_overlap(bounds, bounds).into_iter().collect(),
        Some(rects) => rects.iter().filter_map(|r| rect_overlap(*r, bounds)).collect(),
    };
    Some(Arc::from(rects))
}

/// Width over height of a metafile's frame: the EMF header's frame (0.01 mm), or a WMF
/// placeable header's bounding box; 1 when neither says.
fn metafile_aspect(data: &[u8]) -> f32 {
    let i32_at = |at: usize| data.get(at..at + 4).and_then(|b| b.try_into().ok()).map(i32::from_le_bytes).map(f64::from);
    let i16_at = |at: usize| data.get(at..at + 2).and_then(|b| b.try_into().ok()).map(i16::from_le_bytes).map(f64::from);
    let bounds = if data.get(40..44) == Some(b" EMF") {
        [24, 28, 32, 36].map(i32_at)
    } else if data.get(0..4) == Some(&[0xD7, 0xCD, 0xC6, 0x9A]) {
        [6, 8, 10, 12].map(i16_at)
    } else {
        [None; 4]
    };
    let [Some(l), Some(t), Some(r), Some(b)] = bounds else { return 1.0 };
    let aspect = ((r - l) / (b - t)).abs() as f32;
    if aspect.is_finite() && aspect > 0.0 { aspect.clamp(1.0 / 64.0, 64.0) } else { 1.0 }
}

/// The bitmap size of `aspect` (width over height) whose longer side is `side`.
fn fit(aspect: f32, side: u32) -> (u32, u32) {
    let short = |a: f32| ((side as f32 * a).round() as u32).clamp(1, side);
    if aspect >= 1.0 { (side, short(1.0 / aspect)) } else { (short(aspect), side) }
}

/// Draws a metafile picture's text runs over it, drawn in `rect`: each at its baseline origin,
/// its em height scaled by the picture's on-screen height, clipped to the picture and to the
/// run's clip region.
pub(crate) fn paint_texts(p: &egui::Painter, rect: egui::Rect, picture: &Picture) {
    if picture.texts.is_empty() {
        return;
    }
    let p = p.with_clip_rect(rect.intersect(p.clip_rect()));
    for run in picture.texts.iter() {
        match &run.clip {
            None => paint_run(&p, rect, run),
            Some(rects) => {
                // Region rects do not overlap, so the run is drawn once inside each.
                for &[x, y, w, h] in rects.iter() {
                    if ![x, y, w, h].iter().all(|v| v.is_finite()) || w <= 0.0 || h <= 0.0 {
                        continue;
                    }
                    let min = rect.min + egui::vec2(x * rect.width(), y * rect.height());
                    let area = egui::Rect::from_min_size(min, egui::vec2(w * rect.width(), h * rect.height()));
                    let clip = area.intersect(p.clip_rect());
                    if clip.is_positive() {
                        paint_run(&p.with_clip_rect(clip), rect, run);
                    }
                }
            }
        }
    }
}

/// Where a text run of a picture drawn in `rect` goes: the galley's top-left, the font size in
/// pixels and egui's rotation in radians; `None` when the run can't be drawn.
fn run_placement(rect: egui::Rect, run: &TextRun) -> Option<(egui::Pos2, f32, f32)> {
    let size = run.size * rect.height();
    if !size.is_finite() || !(1.0..=2000.0).contains(&size) || !run.origin.iter().all(|v| v.is_finite()) || !run.angle.is_finite() {
        return None;
    }
    let [x, y] = run.origin;
    let baseline = rect.min + egui::vec2(x * rect.width(), y * rect.height());
    let theta = run.angle.to_radians();
    let (sin, cos) = theta.sin_cos();
    // Move from the baseline along the rotated em box's up direction on a y-down screen.
    let pos = baseline + egui::vec2(-sin, -cos) * (size * 0.9);
    if !pos.is_finite() {
        return None;
    }
    Some((pos, size, -theta))
}

/// Draws one text run of a picture drawn in `rect`.
fn paint_run(p: &egui::Painter, rect: egui::Rect, run: &TextRun) {
    let Some((pos, size, rot)) = run_placement(rect, run) else {
        return;
    };
    let color = egui::Color32::from_rgb(run.color[0], run.color[1], run.color[2]);
    let galley = p.layout_no_wrap(run.text.clone(), egui::FontId::proportional(size), color);
    if rot == 0.0 {
        p.galley(pos, galley, color);
    } else {
        p.add(egui::epaint::TextShape::new(pos, galley, color).with_angle(rot));
    }
}

/// Returns the context-local shared cache of floating-picture textures.
fn cache(ctx: &egui::Context) -> Arc<Mutex<Cache>> {
    // Context-local, like cell pictures: texture handles never leak between offscreen, native
    // and browser contexts.
    ctx.data_mut(|data| data.get_temp_mut_or_default::<Arc<Mutex<Cache>>>(egui::Id::unique("gridcraft.floating_pictures")).clone())
}

/// Drops the textures of workbooks that are no longer open. Called every frame the grid paints.
pub(crate) fn forget_closed(ctx: &egui::Context, open: &[u64]) {
    cache(ctx).lock().unwrap_or_else(std::sync::PoisonError::into_inner).forget_closed(open);
}

/// The texture of picture `image` of workbook `doc`, drawn in `rect` (points); `None` when it
/// can't be decoded or is too large to be.
pub(crate) fn texture(ctx: &egui::Context, doc: u64, image: &Image, rect: egui::Rect) -> Option<Picture> {
    let px = (rect.width().max(rect.height()) * ctx.pixels_per_point()).ceil();
    let want = if px.is_finite() && px > 0.0 { px.min(u32::MAX as f32) as u32 } else { 1 };
    let key = Key { doc, id: image.id, len: image.data.len() };
    cache(ctx).lock().unwrap_or_else(std::sync::PoisonError::into_inner).texture(ctx, key, &image.data, want)
}

#[cfg(test)]
#[path = "floating_pictures/rotated_text_tests.rs"]
mod rotated_text_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_runs_keep_the_clip_they_were_drawn_in() {
        let text = |t: &str| Item::Text {
            origin: [0.1, 0.5],
            size: 0.2,
            angle: 0.0,
            text: t.to_string(),
            face: String::new(),
            bold: false,
            italic: false,
            color: [0, 0, 0],
        };
        let runs = text_runs(vec![text("A"), Item::Clip(Some(vec![])), text("B"), Item::Clip(None), text("C")]);
        let got: Vec<(&str, Option<usize>)> = runs.iter().map(|r| (r.text.as_str(), r.clip.as_ref().map(|c| c.len()))).collect();
        assert_eq!(got, vec![("A", None), ("B", Some(0)), ("C", None)]);
        let runs = text_runs(vec![Item::Clip(Some(vec![[0.0, 0.0, 0.5, 1.0]])), text("D")]);
        assert_eq!(runs.first().and_then(|r| r.clip.as_deref()), Some(&[[0.0, 0.0, 0.5, 1.0]][..]));
    }

    #[test]
    fn text_runs_are_clipped_to_the_clip_paths_bounds() {
        let text = |t: &str| Item::Text {
            origin: [0.1, 0.5],
            size: 0.2,
            angle: 0.0,
            text: t.to_string(),
            face: String::new(),
            bold: false,
            italic: false,
            color: [0, 0, 0],
        };
        let shape = |pts: Vec<[f32; 2]>| metafile::ClipShape { subpaths: vec![pts], even_odd: true };
        let tri = shape(vec![[0.0, 0.0], [0.5, 0.0], [0.0, 0.5]]);
        let right = shape(vec![[0.25, 0.0], [1.0, 0.0], [1.0, 1.0]]);
        let runs = text_runs(vec![
            Item::ClipPath(vec![tri.clone()]),
            text("A"),
            Item::Clip(Some(vec![[0.0, 0.0, 0.25, 1.0], [0.75, 0.0, 0.25, 1.0]])),
            text("B"),
            Item::ClipPath(vec![tri, right]),
            Item::Clip(None),
            text("C"),
            Item::ClipPath(vec![]),
            text("D"),
        ]);
        let clips: Vec<Option<Vec<[f32; 4]>>> = runs.iter().map(|r| r.clip.as_deref().map(<[_]>::to_vec)).collect();
        assert_eq!(clips, vec![Some(vec![[0.0, 0.0, 0.5, 0.5]]), Some(vec![[0.0, 0.0, 0.25, 0.5]]), Some(vec![[0.25, 0.0, 0.25, 0.5]]), None,]);
    }

    fn png(w: u32, h: u32, color: [u8; 4]) -> Vec<u8> {
        let image = image::RgbaImage::from_pixel(w, h, image::Rgba(color));
        let mut bytes = Cursor::new(Vec::new());
        image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
        bytes.into_inner()
    }

    fn key(doc: u64, id: u32, data: &[u8]) -> Key {
        Key { doc, id, len: data.len() }
    }

    /// Runs one frame, so the frame number moves on as it does when the app paints.
    fn frame(ctx: &egui::Context) {
        let mut out = ctx.run_ui(Default::default(), |_| {});
        out.textures_delta.clear(); // nothing consumes the uploads in a headless test
    }

    #[test]
    fn pictures_are_decoded_at_about_the_size_drawn() {
        let ctx = egui::Context::default();
        let mut cache = Cache::default();
        let data = png(3000, 1000, [10, 120, 200, 255]);
        let k = key(1, 1, &data);
        let small = cache.texture(&ctx, k, &data, 300).unwrap().texture;
        assert_eq!(small.size(), [384, 128], "drawn 300 px long: decoded for 384");
        assert_eq!(cache.texture(&ctx, k, &data, 380).unwrap().texture.id(), small.id(), "still within its size: not decoded again");
        let larger = cache.texture(&ctx, k, &data, 900).unwrap().texture;
        assert_eq!(larger.size(), [1024, 341], "drawn larger: decoded again for 1024");
        assert_eq!(cache.entries.len(), 1);
        assert_eq!(cache.bytes, 1024 * 341 * 4, "the smaller texture's bytes are given back");
        assert_eq!(texture_side(1280, 8192), 1536);
        assert_eq!(texture_side(1600, 8192), 2048);
        assert_eq!(texture_side(1, 8192), MIN_TEXTURE_SIDE);
        assert_eq!(texture_side(u32::MAX, 8192), MAX_TEXTURE_SIDE);
        // Never past the GPU's limit (2048 in a default context) nor the source.
        assert_eq!(cache.texture(&ctx, k, &data, 50_000).unwrap().texture.size(), [2048, 683]);
        let tiny = png(40, 20, [0, 0, 0, 255]);
        assert_eq!(cache.texture(&ctx, key(1, 2, &tiny), &tiny, 4000).unwrap().texture.size(), [40, 20]);
        assert_eq!(cache.entries.get(&key(1, 2, &tiny)).map(|e| e.side), Some(u32::MAX), "the whole picture: never decoded again");
    }

    #[test]
    fn the_cache_stays_within_its_budget_but_keeps_what_is_on_screen() {
        let ctx = egui::Context::default();
        let mut cache = Cache::default();
        // 40 pictures of 2048 × 2048 drawn in turn, one frame each: 640 MB decoded in all.
        let data: Vec<Vec<u8>> = (0..40u8).map(|i| png(2048, 2048, [i, 0, 0, 255])).collect();
        for (i, d) in data.iter().enumerate() {
            assert!(cache.texture(&ctx, key(1, i as u32, d), d, 2048).is_some());
            frame(&ctx);
        }
        assert!(cache.bytes <= MAX_CACHE_BYTES, "{} bytes kept", cache.bytes);
        assert!(cache.entries.len() < data.len());
        // Many on screen at once, over the budget: each still gets a texture this frame, but the
        // cache cannot grow past its budget whatever the workbook shows. Eight of the 16 MB
        // textures fit the 128 MB budget, and those stay pinned; the rest re-upload each frame
        // instead of being retained over it (finding: cache admission).
        // Two frames pass so the rehearsal's entries are old enough to be evictable.
        frame(&ctx);
        frame(&ctx);
        let shown: Vec<_> =
            data.iter().enumerate().take(12).map(|(i, d)| cache.texture(&ctx, key(1, i as u32, d), d, 2048).unwrap().texture.id()).collect();
        for _ in 0..3 {
            frame(&ctx);
            for (i, d) in data.iter().enumerate().take(12) {
                let id = cache.texture(&ctx, key(1, i as u32, d), d, 2048).unwrap().texture.id();
                if i < 8 {
                    assert_eq!(id, shown[i], "a picture that fits keeps its texture");
                }
            }
            assert!(cache.bytes <= MAX_CACHE_BYTES, "{} bytes kept", cache.bytes);
            assert!(cache.entries.len() <= 8, "{} entries kept", cache.entries.len());
        }
    }

    #[test]
    fn a_closed_workbook_takes_its_pictures_with_it() {
        let ctx = egui::Context::default();
        let mut cache = Cache::default();
        let data = png(64, 64, [0, 200, 0, 255]);
        let first = cache.texture(&ctx, key(1, 1, &data), &data, 64).unwrap().texture;
        // Another workbook's picture 1, of the same size: a texture of its own.
        let other = png(64, 64, [200, 0, 0, 255]);
        assert_eq!(other.len(), data.len());
        assert_ne!(cache.texture(&ctx, key(2, 1, &other), &other, 64).unwrap().texture.id(), first.id());
        cache.forget_closed(&[1, 2]);
        assert_eq!(cache.entries.len(), 2);
        cache.forget_closed(&[2]);
        assert_eq!(cache.entries.len(), 1);
        assert_eq!(cache.bytes, 64 * 64 * 4);
        cache.forget_closed(&[]);
        assert!(cache.entries.is_empty());
        assert_eq!(cache.bytes, 0);
    }

    #[test]
    fn broken_and_oversized_pictures_are_refused_once() {
        let ctx = egui::Context::default();
        let mut cache = Cache::default();
        let garbage = vec![0xAB; 100];
        assert!(cache.texture(&ctx, key(1, 1, &garbage), &garbage, 100).is_none());
        assert_eq!(cache.entries.get(&key(1, 1, &garbage)).map(|e| (e.side, e.bytes)), Some((u32::MAX, 0)), "remembered, not retried");
        // A PNG whose header says 20,000 × 20,000 is refused from its header: nothing is decoded.
        let mut huge = png(1, 1, [0, 0, 0, 255]);
        let ihdr = huge.windows(4).position(|w| w == b"IHDR").unwrap();
        huge[ihdr + 4..ihdr + 8].copy_from_slice(&20_000u32.to_be_bytes());
        huge[ihdr + 8..ihdr + 12].copy_from_slice(&20_000u32.to_be_bytes());
        let crc = crc32(&huge[ihdr..ihdr + 17]);
        huge[ihdr + 17..ihdr + 21].copy_from_slice(&crc.to_be_bytes());
        assert_eq!(image::ImageReader::with_format(Cursor::new(&huge), image::ImageFormat::Png).into_dimensions().unwrap(), (20_000, 20_000));
        assert!(decode(&huge, 64).is_none());
        assert!(decode(&png(4, 2, [255, 0, 0, 255]), 64).is_some_and(|d| d.image.size == [4, 2] && d.complete));
    }

    /// A 1000 x 500 (0.01 mm) EMF on a 100 x 50 pixel frame holding one rectangle over all of
    /// it, drawn with the default white brush and black pen.
    fn emf_rectangle() -> Vec<u8> {
        let le = |v: &[u32]| -> Vec<u8> { v.iter().flat_map(|x| x.to_le_bytes()).collect() };
        let rec = |ty: u32, body: &[u8]| [&ty.to_le_bytes()[..], &((body.len() + 8) as u32).to_le_bytes(), body].concat();
        let mut head = le(&[0, 0, 99, 49, 0, 0, 1000, 500]);
        head.extend(le(&[0x464D_4520, 0x0001_0000, 0, 0, 0, 0, 0, 0, 1000, 1000, 100, 100]));
        [rec(1, &head), rec(43, &le(&[0, 0, 100, 50])), rec(14, &le(&[0, 16, 20]))].concat()
    }

    #[test]
    fn emf_pictures_are_drawn_in_the_shape_of_their_frame() {
        let data = emf_rectangle();
        let d = decode(&data, 256).expect("an EMF decodes");
        assert_eq!(d.image.size, [256, 128], "1000 x 500 frame: twice as wide as tall");
        assert!(!d.complete, "vector pictures are painted again when drawn larger");
        assert_eq!(d.image.pixels[64 * 256 + 128], egui::Color32::WHITE, "the white rectangle fills the middle");
        let ctx = egui::Context::default();
        let mut cache = Cache::default();
        assert_eq!(cache.texture(&ctx, key(1, 1, &data), &data, 100).unwrap().texture.size(), [128, 64]);
        // Zoomed in: painted again at the larger size, not stretched from the small texture.
        assert_eq!(cache.texture(&ctx, key(1, 1, &data), &data, 400).unwrap().texture.size(), [512, 256]);
        // Not an EMF after all: refused, not drawn as an empty picture.
        let mut broken = data.clone();
        broken[0] = 9;
        assert!(decode(&broken, 64).is_none());
        assert_eq!(fit(0.25, 64), (16, 64));
        assert_eq!(fit(1.0e9, 64), (64, 1));
    }

    fn crc32(bytes: &[u8]) -> u32 {
        let mut crc = !0u32;
        for &b in bytes {
            crc ^= u32::from(b);
            for _ in 0..8 {
                crc = if crc & 1 == 1 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
            }
        }
        !crc
    }
}
