//! Bitmaps drawn with raster operations ([MS-EMF] EMR_BITBLT / EMR_STRETCHBLT /
//! EMR_STRETCHDIBITS, [MS-WMF] §2.1.1.31 ternary raster operations) other than a plain copy.
//!
//! Transparent pictures are usually drawn as two blits at one destination: a 1-bpp mask and a
//! colour image combined with AND, OR or XOR. Consecutive bitmaps with the same destination
//! rectangle and pixel size form a group; the group becomes one RGBA image. Each pixel's channels
//! are run through the group's operations twice, over a black (0) and over a white (255)
//! destination: equal results are an opaque colour, black-over-black and white-over-white is a
//! transparent pixel, and anything else is drawn as its result over the white page. Source
//! pixels with alpha 0 (never written by an RLE-compressed DIB) leave the destination unchanged.

use super::{Interp, Item};

/// One raster operation on a source bitmap, per 8-bit channel: `(destination, source) -> result`.
pub(super) type RopFn = fn(u8, u8) -> u8;

/// The per-channel function of a raster operation that uses a source bitmap and no pattern;
/// `None` for any other operation (the record is not drawn).
pub(super) fn source_rop(rop: u32) -> Option<RopFn> {
    Some(match rop {
        0x00CC_0020 => |_, s| s,        // SRCCOPY
        0x0088_00C6 => |d, s| d & s,    // SRCAND
        0x00EE_0086 => |d, s| d | s,    // SRCPAINT
        0x0066_0046 => |d, s| d ^ s,    // SRCINVERT
        0x0044_0328 => |d, s| s & !d,   // SRCERASE
        0x0033_0008 => |_, s| !s,       // NOTSRCCOPY
        0x0011_00A6 => |d, s| !(d | s), // NOTSRCERASE
        0x00BB_0226 => |d, s| !s | d,   // MERGEPAINT
        0x0022_0326 => |d, s| d & !s,   // D & !S
        0x00AA_0029 => |d, _| d,        // DSTCOPY
        0x0055_0009 => |d, _| !d,       // DSTINVERT
        _ => return None,
    })
}

/// Bitmaps waiting to be combined: the results so far over a black (`lo`) and a white (`hi`)
/// destination, RGB per pixel.
pub(super) struct Pending {
    rect: [f32; 4],
    size: [u32; 2],
    lo: Vec<u8>,
    hi: Vec<u8>,
}

/// Picture-relative rectangles closer than this are the same destination.
const SAME_RECT: f32 = 1e-4;

impl Pending {
    fn new(rect: [f32; 4], size: [u32; 2], rgba: &[u8], op: RopFn) -> Self {
        let n = rgba.len() / 4 * 3;
        let (mut lo, mut hi) = (Vec::with_capacity(n), Vec::with_capacity(n));
        for p in rgba.as_chunks::<4>().0 {
            for &s in &p[..3] {
                // A pixel the source never wrote (alpha 0, e.g. skipped by an RLE delta) leaves
                // the destination as it was: black over black, white over white.
                let drawn = p[3] != 0;
                lo.push(if drawn { op(0, s) } else { 0 });
                hi.push(if drawn { op(255, s) } else { 255 });
            }
        }
        Pending { rect, size, lo, hi }
    }

    fn matches(&self, rect: &[f32; 4], size: [u32; 2]) -> bool {
        self.size == size && self.rect.iter().zip(rect).all(|(a, b)| (a - b).abs() <= SAME_RECT)
    }

    fn apply(&mut self, rgba: &[u8], op: RopFn) {
        let sources = rgba.as_chunks::<4>().0.iter().flat_map(|p| p[..3].iter().map(move |&s| (s, p[3] != 0)));
        for ((lo, hi), (s, drawn)) in self.lo.iter_mut().zip(self.hi.iter_mut()).zip(sources) {
            // Unwritten source pixels (alpha 0) leave the destination unchanged.
            if drawn {
                *lo = op(*lo, s);
                *hi = op(*hi, s);
            }
        }
    }

    fn into_item(self) -> Item {
        let mut rgba = Vec::with_capacity(self.lo.len() / 3 * 4);
        for (lo, hi) in self.lo.as_chunks::<3>().0.iter().zip(self.hi.as_chunks::<3>().0) {
            if lo == hi {
                rgba.extend_from_slice(&[lo[0], lo[1], lo[2], 255]);
            } else if lo == &[0; 3] && hi == &[255; 3] {
                rgba.extend_from_slice(&[0, 0, 0, 0]);
            } else {
                rgba.extend_from_slice(&[hi[0], hi[1], hi[2], 255]);
            }
        }
        Item::Image { rect: self.rect, rgba, size: self.size }
    }
}

impl Interp {
    /// Adds a decoded bitmap drawn with `op` at `rect`: to the pending group when it has the same
    /// destination, pixel size, clip and clip paths; otherwise the group is drawn and a new one starts.
    pub(super) fn blend_bitmap(&mut self, rect: [f32; 4], size: [u32; 2], rgba: &[u8], op: RopFn) {
        if self.dc.clip == self.emitted_clip
            && self.dc.clip_paths == self.emitted_clip_paths
            && let Some(p) = self.pending.as_mut().filter(|p| p.matches(&rect, size))
        {
            p.apply(rgba, op);
            return;
        }
        self.flush_bitmaps();
        self.emit_clip();
        self.pending = Some(Pending::new(rect, size, rgba, op));
    }

    /// Draws the pending bitmap group, if any.
    pub(super) fn flush_bitmaps(&mut self) {
        if let Some(p) = self.pending.take() {
            self.items.push(p.into_item());
        }
    }

    /// Appends a drawing item after the pending bitmap group, keeping the drawing order.
    pub(super) fn push_item(&mut self, item: Item) {
        self.flush_bitmaps();
        self.items.push(item);
    }

    /// The drawing, with the pending bitmap group drawn.
    pub(super) fn finish(mut self) -> Vec<Item> {
        self.flush_bitmaps();
        self.items
    }
}
