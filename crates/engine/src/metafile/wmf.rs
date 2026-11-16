//! Windows Metafiles ([MS-WMF]) for print, played through the EMF interpreter.
//!
//! A WMF has 16-bit logical coordinates and no world transform. The picture is stretched to its
//! frame, so only the window matters: a logical point (x, y) lands at
//! ((x - window x) / window width, (y - window y) / window height) of the frame, with a negative
//! extent flipping that axis. Viewport and mapping-mode records are ignored. Before the first
//! `META_SETWINDOWEXT` the placeable header's bounding box frames the picture; a bare WMF without
//! one is framed by the bounding box of the coordinates its drawing records use.
//!
//! The interpreter's "device" is the window measured in logical units with y down: the frame is
//! (0, 0, |width|, |height|) and the page transform maps the window onto it, so pen widths, font
//! heights and text orientation follow the EMF rules unchanged.
//!
//! Objects take the lowest free slot of the object table ([MS-WMF] §3.1.4.1). Rectangle clipping
//! is applied; bitmaps drawn with source raster operations (the SRCAND/SRCPAINT mask idioms) are
//! combined into one image with transparency like EMF's; clip paths and ROP2 modes are not drawn;
//! every record not listed is skipped by its size; a record size below 3 words or past the end
//! ends the picture (what was drawn so far is kept).

use std::collections::BTreeSet;

use super::text::{ETO_GLYPH_INDEX, ETO_OPAQUE, decode_ansi, windows_1252};
use super::{Dib, Drawing, Interp, LogFont, MAX_POINTS, MAX_RECORDS, Obj, Pen, colorref, ellipse, i16_at, points_at, u16_at, u32_at};

/// The placeable header's key, and its length (the META_HEADER follows it).
const PLACEABLE_KEY: u32 = 0x9AC6_CDD7;
const PLACEABLE_LEN: usize = 22;
/// Object-table indexes are 16-bit.
const MAX_OBJECTS: u32 = 0x1_0000;
const ETO_CLIPPED: u16 = 0x04;
/// Pattern brushes are not drawn as patterns: a mid grey stands in.
const PATTERN_GREY: [u8; 3] = [128, 128, 128];

/// True when `data` starts like a WMF: placeable key D7 CD C6 9A, or a META_HEADER with Type 1
/// or 2, HeaderSize 9 and Version 0x0100 or 0x0300.
pub fn is_wmf(data: &[u8]) -> bool {
    u32_at(data, 0) == Some(PLACEABLE_KEY) || meta_header_at(data, 0)
}

fn meta_header_at(d: &[u8], at: usize) -> bool {
    matches!(u16_at(d, at), Some(1 | 2))
        && u16_at(d, at.saturating_add(2)) == Some(9)
        && matches!(u16_at(d, at.saturating_add(4)), Some(0x0100 | 0x0300))
}

/// Parses a Windows Metafile ([MS-WMF]), with or without the 22-byte placeable header, into the
/// same picture-relative `Drawing` as `parse_emf`; `None` when `data` is not a WMF or its header is unusable.
pub fn parse_wmf(data: &[u8]) -> Option<Drawing> {
    let placeable = u32_at(data, 0)? == PLACEABLE_KEY;
    let start = if placeable { PLACEABLE_LEN } else { 0 };
    if !meta_header_at(data, start) {
        return None;
    }
    let first = start + 2 * usize::from(u16_at(data, start + 2)?);
    let bbox = if placeable {
        let [l, t, r, b] = [6, 8, 10, 12].map(|at| i16_at(data, at).map(f64::from).unwrap_or(0.0));
        Some([l, t, r - l, b - t]).filter(|w| w[2] != 0.0 && w[3] != 0.0)
    } else {
        None
    };
    let window = bbox.unwrap_or_else(|| drawn_bounds(data, first));
    let mut w = Wmf::new(window);
    for (func, rec) in records(data, first) {
        if w.it.points >= MAX_POINTS {
            break;
        }
        w.record(func, rec);
    }
    Some(Drawing { items: w.it.finish() })
}

/// The records from `at` up to META_EOF, a malformed record size or the end of `data`, at most
/// `MAX_RECORDS` of them: (RecordFunction, the whole record).
fn records(data: &[u8], mut at: usize) -> impl Iterator<Item = (u16, &[u8])> {
    std::iter::from_fn(move || {
        let words = u32_at(data, at)? as usize;
        let func = u16_at(data, at.checked_add(4)?)?;
        let size = words.checked_mul(2)?;
        if words < 3 || func == 0 {
            return None;
        }
        let rec = data.get(at..at.checked_add(size)?)?;
        at += size;
        Some((func, rec))
    })
    .take(MAX_RECORDS)
}

/// The window (x, y, width, height) of a bare WMF that draws before setting one: the bounding box
/// of every coordinate its drawing records use (an empty or flat box keeps a unit extent).
fn drawn_bounds(data: &[u8], first: usize) -> [f64; 4] {
    let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for (func, r) in records(data, first) {
        for p in coords(func, r) {
            b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
        }
    }
    if b[0] > b[2] {
        return [0.0, 0.0, 1.0, 1.0];
    }
    let ext = |lo: f64, hi: f64| if hi > lo { hi - lo } else { 1.0 };
    [b[0], b[1], ext(b[0], b[2]), ext(b[1], b[3])]
}

/// The logical coordinates a drawing record uses (for [`drawn_bounds`]).
fn coords(func: u16, r: &[u8]) -> Vec<[f64; 2]> {
    let corners = |b: [f64; 4]| vec![[b[0], b[1]], [b[2], b[3]]];
    match func {
        0x0213 | 0x0214 => yx(r, 6).into_iter().collect(),
        0x041B | 0x0418 => ltrb(r, 6).map(corners).unwrap_or_default(),
        0x061C => ltrb(r, 10).map(corners).unwrap_or_default(),
        0x0324 | 0x0325 => poly(r).unwrap_or_default(),
        0x0538 => polypoly(r).map(|f| f.concat()).unwrap_or_default(),
        0x0940 | 0x0B41 | 0x0F43 => blt(func, r).map(|b| vec![b.dest, [b.dest[0] + b.size[0], b.dest[1] + b.size[1]]]).unwrap_or_default(),
        0x0A32 => ext_text_out(r).map(|t| vec![t.reference]).unwrap_or_default(),
        0x0521 => text_out(r).map(|t| vec![t.reference]).unwrap_or_default(),
        _ => Vec::new(),
    }
}

fn num(r: &[u8], at: usize) -> Option<f64> {
    i16_at(r, at).map(f64::from)
}
/// A point stored y first, then x.
fn yx(r: &[u8], at: usize) -> Option<[f64; 2]> {
    Some([num(r, at + 2)?, num(r, at)?])
}
/// A rectangle stored Bottom, Right, Top, Left, as [left, top, right, bottom].
fn ltrb(r: &[u8], at: usize) -> Option<[f64; 4]> {
    Some([num(r, at + 6)?, num(r, at + 4)?, num(r, at + 2)?, num(r, at)?])
}
/// META_POLYGON / META_POLYLINE points.
fn poly(r: &[u8]) -> Option<Vec<[f64; 2]>> {
    let n = usize::try_from(i16_at(r, 6)?).ok()?;
    points_at(r, 8, n, false)
}
/// META_POLYPOLYGON figures.
fn polypoly(r: &[u8]) -> Option<Vec<Vec<[f64; 2]>>> {
    let polys = usize::from(u16_at(r, 6)?);
    let counts_end = 8usize.checked_add(polys.checked_mul(2)?)?;
    if counts_end > r.len() {
        return None;
    }
    let counts: Vec<usize> = (0..polys).map(|i| u16_at(r, 8 + 2 * i).map(usize::from)).collect::<Option<_>>()?;
    let total = counts.iter().try_fold(0usize, |a, c| a.checked_add(*c))?;
    let pts = points_at(r, counts_end, total, false)?;
    let mut at = 0usize;
    counts
        .iter()
        .map(|c| {
            let end = at.checked_add(*c)?;
            let f = pts.get(at..end)?.to_vec();
            at = end;
            Some(f)
        })
        .collect()
}

/// A bitmap record's fields: raster operation, source rectangle [x, y, w, h], destination
/// point and size (logical), and the DIB's offset in the record (`None`: a pattern fill).
struct Blt {
    rop: u32,
    src: [i32; 4],
    dest: [f64; 2],
    size: [f64; 2],
    dib: Option<usize>,
    usage: u16,
}

fn blt(func: u16, r: &[u8]) -> Option<Blt> {
    let rop = u32_at(r, 6)?;
    let v = |at: usize| i16_at(r, at).map(i32::from);
    // Without a bitmap the record is (func >> 8) + 3 words long and has a reserved field.
    let bare = r.len() == 2 * (usize::from(func >> 8) + 3);
    let (src, dest_at, dib, usage) = match (func, bare) {
        // META_DIBBITBLT: YSrc, XSrc, [Reserved,] Height, Width, YDest, XDest.
        (0x0940, _) => {
            let k = if bare { 2 } else { 0 };
            let (h, w) = (v(14 + k)?, v(16 + k)?);
            ([v(12)?, v(10)?, w, h], 18 + k, (!bare).then_some(22), 0)
        }
        // META_DIBSTRETCHBLT: SrcHeight, SrcWidth, YSrc, XSrc, [Reserved,] DestHeight, DestWidth, YDest, XDest.
        (0x0B41, _) => ([v(16)?, v(14)?, v(12)?, v(10)?], if bare { 20 } else { 18 }, (!bare).then_some(26), 0),
        // META_STRETCHDIB: ColorUsage, SrcHeight, SrcWidth, YSrc, XSrc, DestHeight, DestWidth, yDst, xDst.
        (0x0F43, _) => ([v(18)?, v(16)?, v(14)?, v(12)?], 20, Some(28), u16_at(r, 10)?),
        _ => return None,
    };
    let (dest, size) = if func == 0x0940 {
        (yx(r, dest_at)?, [f64::from(src[2]), f64::from(src[3])])
    } else {
        (yx(r, dest_at + 4)?, [num(r, dest_at + 2)?, num(r, dest_at)?])
    };
    Some(Blt { rop, src, dest, size, dib, usage })
}

/// The length of a DIB's BITMAPINFO (header, colour masks and colour table).
fn dib_info_len(d: &[u8]) -> Option<usize> {
    let header = u32_at(d, 0)? as usize;
    let (bpp, used, masks, entry) = if header == 12 {
        (u16_at(d, 10)?, 0usize, 0usize, 3usize)
    } else if header >= 40 {
        let masks = if header == 40 && u32_at(d, 16)? == 3 { 12 } else { 0 };
        (u16_at(d, 14)?, u32_at(d, 32)? as usize, masks, 4)
    } else {
        return None;
    };
    let entries = if bpp <= 8 && used == 0 { 1usize << bpp } else { used };
    header.checked_add(masks)?.checked_add(entries.checked_mul(entry)?)
}

/// A text record's fields.
struct TextRec<'a> {
    reference: [f64; 2],
    bytes: &'a [u8],
    options: u16,
    rect: Option<[f64; 4]>,
    /// The run's advance from the Dx array, when present.
    advances: Option<f64>,
}

/// META_EXTTEXTOUT: Y, X, StringLength, fwOpts, [Rectangle,] String (padded), [Dx].
fn ext_text_out(r: &[u8]) -> Option<TextRec<'_>> {
    let reference = yx(r, 6)?;
    let n = usize::try_from(i16_at(r, 10)?).ok()?;
    let options = u16_at(r, 12)?;
    let (rect, at) = if options & (ETO_OPAQUE as u16 | ETO_CLIPPED) != 0 {
        // Left, Top, Right, Bottom.
        (Some([num(r, 14)?, num(r, 16)?, num(r, 18)?, num(r, 20)?]), 22usize)
    } else {
        (None, 14)
    };
    let bytes = r.get(at..at.checked_add(n)?)?;
    let dx_at = at + n.next_multiple_of(2);
    let advances = (n > 0 && dx_at.checked_add(2 * n).is_some_and(|end| end <= r.len()))
        .then(|| (0..n).map(|i| num(r, dx_at + 2 * i)).sum::<Option<f64>>())
        .flatten();
    Some(TextRec { reference, bytes, options, rect, advances })
}

/// META_TEXTOUT: StringLength, String (padded), YStart, XStart.
fn text_out(r: &[u8]) -> Option<TextRec<'_>> {
    let n = usize::try_from(i16_at(r, 6)?).ok()?;
    let bytes = r.get(8..8usize.checked_add(n)?)?;
    let reference = yx(r, 8 + n.next_multiple_of(2))?;
    Some(TextRec { reference, bytes, options: 0, rect: None, advances: None })
}

/// The WMF player: the shared interpreter plus the object table's free slots.
struct Wmf {
    it: Interp,
    /// Freed indexes below `next`.
    free: BTreeSet<u32>,
    /// The lowest index never used.
    next: u32,
}

impl Wmf {
    fn new(window: [f64; 4]) -> Self {
        let mut it = Interp::new([0.0, 0.0, 1.0, 1.0]);
        it.dc.win_org = [window[0], window[1]];
        it.dc.win_ext = [window[2], window[3]];
        let mut w = Wmf { it, free: BTreeSet::new(), next: 0 };
        w.sync();
        w
    }

    /// Points the interpreter's page transform and frame at the current window.
    fn sync(&mut self) {
        let dc = &mut self.it.dc;
        let ext = [dc.win_ext[0].abs(), dc.win_ext[1].abs()];
        dc.map_mode = 8; // MM_ANISOTROPIC: the window maps onto the viewport per axis.
        dc.vp_org = [0.0, 0.0];
        dc.vp_ext = ext;
        self.it.frame = [0.0, 0.0, ext[0], ext[1]];
    }

    /// A new object takes the lowest free index.
    fn add(&mut self, obj: Obj) {
        let idx = match self.free.pop_first() {
            Some(i) => i,
            None if self.next < MAX_OBJECTS => {
                self.next += 1;
                self.next - 1
            }
            None => return,
        };
        self.it.objects.insert(idx, obj);
    }

    fn record(&mut self, func: u16, r: &[u8]) {
        let _ = self.try_record(func, r);
        self.sync();
    }

    fn try_record(&mut self, func: u16, r: &[u8]) -> Option<()> {
        let it = &mut self.it;
        match func {
            0x020B => it.dc.win_org = yx(r, 6)?,
            0x020C => {
                let ext = yx(r, 6)?;
                if ext[0] != 0.0 && ext[1] != 0.0 {
                    it.dc.win_ext = ext;
                }
            }
            0x0106 => it.dc.even_odd = u16_at(r, 6)? != 2,
            0x0102 => it.dc.text.opaque = u16_at(r, 6)? != 1,
            0x0201 => it.dc.text.bk_color = colorref(u32_at(r, 6)?),
            0x0209 => it.dc.text.color = colorref(u32_at(r, 6)?),
            0x012E => it.dc.text.align = u32::from(u16_at(r, 6)?),
            0x0415 | 0x0416 => it.clip_rect(ltrb(r, 6)?, func == 0x0416)?,
            0x001E => it.save_dc(),
            0x0127 => it.restore_dc(i64::from(i16_at(r, 6)?))?,
            0x0214 => it.move_to(yx(r, 6)?),
            0x0213 => it.line_to(vec![yx(r, 6)?]),
            // META_RECTANGLE, and META_ROUNDRECT drawn square-cornered.
            0x041B | 0x061C => {
                let [l, t, rt, b] = ltrb(r, if func == 0x041B { 6 } else { 10 })?;
                it.shape(vec![vec![[l, t], [rt, t], [rt, b], [l, b]]]);
            }
            0x0418 => {
                let [l, t, rt, b] = ltrb(r, 6)?;
                it.shape(vec![ellipse([l, t], [rt, b])]);
            }
            0x0324 => it.shape(vec![poly(r)?]),
            0x0325 => it.lines(vec![poly(r)?]),
            0x0538 => it.shape(polypoly(r)?),
            0x012D => it.select(u32::from(u16_at(r, 6)?)),
            0x01F0 => {
                let idx = u32::from(u16_at(r, 6)?);
                if it.objects.remove(&idx).is_some() {
                    self.free.insert(idx);
                }
            }
            0x02FA => {
                // META_CREATEPENINDIRECT: PenStyle, Width (x, y), COLORREF.
                let style = u16_at(r, 6)?;
                let width = num(r, 8)?.abs();
                let color = colorref(u32_at(r, 12)?);
                self.add(Obj::Pen((style & 0xF != 5).then_some(Pen { color, width, cosmetic: width == 0.0 })));
            }
            0x02FC => {
                // META_CREATEBRUSHINDIRECT: BrushStyle, COLORREF, Hatch (hatches fill solid).
                let color = colorref(u32_at(r, 8)?);
                let brush = match u16_at(r, 6)? {
                    1 => None,
                    0 | 2 => Some(color),
                    _ => Some(PATTERN_GREY),
                };
                self.add(Obj::Brush(brush));
            }
            0x0142 | 0x01F9 => self.add(Obj::Brush(Some(PATTERN_GREY))),
            0x02FB => {
                // META_CREATEFONTINDIRECT: a 16-bit LOGFONT with an 8-bit face name.
                let face: Vec<u8> = r.get(24..r.len().min(56)).unwrap_or_default().iter().copied().take_while(|b| *b != 0).collect();
                let font = LogFont::new(
                    i32::from(i16_at(r, 6)?),
                    i32::from(i16_at(r, 10)?),
                    i16_at(r, 14)? >= 600,
                    *r.get(16)? != 0,
                    windows_1252(&face),
                    *r.get(19)?,
                );
                self.add(Obj::Font(font));
            }
            // Palettes and regions hold a slot.
            0x00F7 | 0x06FF => self.add(Obj::Other),
            0x0940 | 0x0B41 | 0x0F43 => self.bitmap(func, r)?,
            0x0A32 => self.text(ext_text_out(r)?)?,
            0x0521 => self.text(text_out(r)?)?,
            _ => {}
        }
        Some(())
    }

    /// A DIB copied into its destination, or (without one) a pattern fill of it.
    fn bitmap(&mut self, func: u16, r: &[u8]) -> Option<()> {
        let b = blt(func, r)?;
        let it = &mut self.it;
        let Some(at) = b.dib else {
            let fill = match b.rop {
                0x00F0_0021 => it.dc.brush,
                0x0000_0042 => Some([0, 0, 0]),
                0x00FF_0062 => Some([255, 255, 255]),
                _ => return None,
            };
            let (a, c) = (b.dest, [b.dest[0] + b.size[0], b.dest[1] + b.size[1]]);
            let rect = it.map(&[a, [c[0], a[1]], c, [a[0], c[1]]]);
            it.emit(vec![rect], true, fill, None);
            return Some(());
        };
        let info = dib_info_len(r.get(at..)?)?;
        let bits = at.checked_add(info)?;
        let cb_bits = r.len().checked_sub(bits)?;
        let dib = Dib {
            off_bmi: u32::try_from(at).ok()?,
            cb_bmi: u32::try_from(info).ok()?,
            off_bits: u32::try_from(bits).ok()?,
            cb_bits: u32::try_from(cb_bits).ok()?,
            usage: u32::from(b.usage),
        };
        it.bitmap(r, &dib, b.src, b.dest, b.size, b.rop)
    }

    /// A text run, decoded by the selected font's CharSet ([`decode_ansi`]).
    fn text(&mut self, t: TextRec<'_>) -> Option<()> {
        let options = u32::from(t.options);
        if options & ETO_GLYPH_INDEX != 0 {
            return None;
        }
        let opaque_rect = t.rect.filter(|_| options & ETO_OPAQUE != 0);
        self.it.draw_run(t.reference, &decode_ansi(t.bytes, self.it.dc.text.font.charset()), options, opaque_rect, t.advances)
    }
}

#[cfg(test)]
mod tests;
