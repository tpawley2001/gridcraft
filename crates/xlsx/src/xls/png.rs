//! Device-independent bitmaps ([MS-WMF] BitmapCoreHeader, BitmapInfoHeader, BitmapV4Header and
//! BitmapV5Header) as PNG files: the bitmaps of `.xls` IMDATA
//! records ([MS-XLS] 2.4.140) and of OfficeArt DIB blips ([MS-ODRAW] 2.2.23). 1-, 4- and 8-bit
//! indexed, 16- and 32-bit (BI_RGB or BI_BITFIELDS) and 24-bit bitmaps are encoded as an 8-bit RGB
//! PNG with stored (uncompressed) deflate blocks; run-length and embedded JPEG/PNG compression are
//! not converted.

/// Pixels a bitmap may have at most (64 Mi).
const MAX_PIXELS: u64 = 64 * 1024 * 1024;
/// Bytes a stored deflate block holds at most.
const MAX_STORED: usize = 65_535;
/// Compression values ([MS-WMF] Compression enumeration): none, and colour masks.
const BI_RGB: u32 = 0;
const BI_BITFIELDS: u32 = 3;

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    let s = b.get(at..at.checked_add(2)?)?;
    Some(u16::from_le_bytes([*s.first()?, *s.get(1)?]))
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    let s = b.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes([*s.first()?, *s.get(1)?, *s.get(2)?, *s.get(3)?]))
}

/// A colour mask of a 16- or 32-bit pixel: its lowest set bit and the largest value it holds.
#[derive(Clone, Copy)]
struct Mask {
    shift: u32,
    max: u32,
}

impl Mask {
    fn new(mask: u32) -> Self {
        let shift = mask.trailing_zeros().min(31);
        Self { shift, max: mask.checked_shr(shift).unwrap_or(0) }
    }

    /// The channel of `pixel` scaled to 0..=255, rounded to the nearest value.
    fn channel(self, pixel: u32) -> u8 {
        if self.max == 0 {
            return 0;
        }
        let v = u64::from((pixel >> self.shift) & self.max);
        let max = u64::from(self.max);
        u8::try_from((v * 255 + max / 2) / max).unwrap_or(u8::MAX)
    }
}

/// How the pixels of a bitmap give their colours.
enum Pixels {
    /// 1, 4 or 8 bits of index into a table of R, G, B colours.
    Indexed(Vec<[u8; 3]>),
    /// B, G, R bytes.
    Rgb24,
    /// 16- or 32-bit little-endian values split by red, green and blue masks.
    Masked([Mask; 3]),
}

/// A device-independent bitmap (header, optional colour masks and colour table, then the pixel
/// rows; no BITMAPFILEHEADER) as a PNG. `None` for an unknown header, bit count or compression, a
/// zero or oversized size, a colour index past the table, or rows running past the data.
pub(super) fn bitmap_to_png(dib: &[u8]) -> Option<Vec<u8>> {
    bitmap_to_png_within(dib, usize::MAX)
}

/// [`bitmap_to_png`], or `None` when the PNG would be longer than `limit` bytes (checked before
/// any pixel is converted).
pub(super) fn bitmap_to_png_within(dib: &[u8], limit: usize) -> Option<Vec<u8>> {
    let Layout { width, height, bottom_up, bits, pixels, rows_at } = layout(dib)?;
    if width == 0 || height == 0 || u64::from(width) * u64::from(height) > MAX_PIXELS {
        return None;
    }
    let (w, h) = (usize::try_from(width).ok()?, usize::try_from(height).ok()?);
    let row_bytes = w.checked_mul(3)?;
    let raw_len = row_bytes.checked_add(1)?.checked_mul(h)?;
    if encoded_len(raw_len)? > limit {
        return None;
    }
    let stride = w.checked_mul(usize::from(bits))?.checked_add(31)? / 32 * 4;
    let rows = dib.get(rows_at..rows_at.checked_add(stride.checked_mul(h)?)?)?;
    // PNG scanlines: a filter byte (0, none) then R, G, B per pixel, top row first.
    let mut raw = Vec::with_capacity(raw_len);
    for y in 0..h {
        let src = if bottom_up { h - 1 - y } else { y };
        let at = src.checked_mul(stride)?;
        let row = rows.get(at..at.checked_add(stride)?)?;
        raw.push(0);
        for x in 0..w {
            raw.extend_from_slice(&pixel(row, x, bits, &pixels)?);
        }
    }
    Some(encode_rgb(width, height, &raw))
}

/// What a bitmap's header, colour masks and colour table say.
struct Layout {
    width: u32,
    height: u32,
    bottom_up: bool,
    bits: u16,
    pixels: Pixels,
    /// Where the pixel rows start.
    rows_at: usize,
}

/// The layout of a bitmap with a core, info, V4 or V5 header. `None` for an unknown header, bit
/// count or compression, or a colour table running past the data.
fn layout(dib: &[u8]) -> Option<Layout> {
    let size = u32_at(dib, 0)?;
    let (width, height, bottom_up, bits, compression, clr_used, entry) = match size {
        12 => {
            let (w, h) = (u32::from(u16_at(dib, 4)?), u32::from(u16_at(dib, 6)?));
            (w, h, true, u16_at(dib, 10)?, BI_RGB, 0, 3usize)
        }
        40 | 108 | 124 => {
            let w = u32::try_from(i32::from_le_bytes(u32_at(dib, 4)?.to_le_bytes())).ok()?;
            let h = i32::from_le_bytes(u32_at(dib, 8)?.to_le_bytes());
            (w, h.unsigned_abs(), h > 0, u16_at(dib, 14)?, u32_at(dib, 16)?, u32_at(dib, 32)?, 4)
        }
        _ => return None,
    };
    // Planes 1 (at offset 8 in a core header, 12 otherwise).
    if u16_at(dib, if size == 12 { 8 } else { 12 })? != 1 {
        return None;
    }
    let header = usize::try_from(size).ok()?;
    let (masks, table_at) = match (compression, bits) {
        (BI_RGB, 1 | 4 | 8 | 24) => (None, header),
        (BI_RGB, 16) if size != 12 => (Some([0x7C00, 0x03E0, 0x001F]), header),
        (BI_RGB, 32) if size != 12 => (Some([0x00FF_0000, 0x0000_FF00, 0x0000_00FF]), header),
        // The masks follow a 40-byte header and sit at the same place inside the longer ones.
        (BI_BITFIELDS, 16 | 32) if size != 12 => {
            let m = [u32_at(dib, 40)?, u32_at(dib, 44)?, u32_at(dib, 48)?];
            (Some(m), if size == 40 { 52 } else { header })
        }
        _ => return None,
    };
    let colours = match (masks, clr_used) {
        (None, 0) if bits <= 8 => 1usize << bits,
        _ => usize::try_from(clr_used).ok()?,
    };
    let rows_at = table_at.checked_add(colours.checked_mul(entry)?)?;
    let table = dib.get(table_at..rows_at)?;
    let pixels = match masks {
        Some([r, g, b]) => Pixels::Masked([Mask::new(r), Mask::new(g), Mask::new(b)]),
        None if bits == 24 => Pixels::Rgb24,
        None => Pixels::Indexed(table.chunks_exact(entry).filter_map(|c| Some([*c.get(2)?, *c.get(1)?, *c.first()?])).collect()),
    };
    Some(Layout { width, height, bottom_up, bits, pixels, rows_at })
}

/// The R, G, B colour of pixel `x` of `row`.
fn pixel(row: &[u8], x: usize, bits: u16, pixels: &Pixels) -> Option<[u8; 3]> {
    match pixels {
        Pixels::Indexed(table) => {
            // Packed most significant bits first.
            let bit = x.checked_mul(usize::from(bits))?;
            let byte = *row.get(bit / 8)?;
            let shift = 8usize.checked_sub(usize::from(bits))?.checked_sub(bit % 8)?;
            let mask = (1u16 << bits) - 1;
            let index = (u16::from(byte) >> shift) & mask;
            table.get(usize::from(index)).copied()
        }
        Pixels::Rgb24 => {
            let at = x.checked_mul(3)?;
            let p = row.get(at..at.checked_add(3)?)?;
            Some([*p.get(2)?, *p.get(1)?, *p.first()?])
        }
        Pixels::Masked(masks) => {
            let value = if bits == 16 { u32::from(u16_at(row, x.checked_mul(2)?)?) } else { u32_at(row, x.checked_mul(4)?)? };
            Some(masks.map(|m| m.channel(value)))
        }
    }
}

/// The length of the PNG [`encode_rgb`] writes for `raw` bytes of scanlines.
fn encoded_len(raw: usize) -> Option<usize> {
    let blocks = raw.div_ceil(MAX_STORED).max(1);
    // Signature, IHDR chunk, IDAT chunk (zlib header, block headers, data, Adler-32), IEND chunk.
    raw.checked_add(blocks.checked_mul(5)?)?.checked_add(8 + 25 + 12 + 2 + 4 + 12)
}

/// An 8-bit RGB PNG (colour type 2) from its filtered scanlines.
fn encode_rgb(width: u32, height: u32, scanlines: &[u8]) -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    // Bit depth 8, colour type 2 (RGB), deflate, adaptive filtering, no interlace.
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &zlib_stored(scanlines));
    chunk(&mut out, b"IEND", &[]);
    out
}

/// A zlib stream (RFC 1950) of stored deflate blocks (RFC 1951 3.2.4).
fn zlib_stored(data: &[u8]) -> Vec<u8> {
    let blocks = data.len() / MAX_STORED + 1;
    let mut out = Vec::with_capacity(data.len() + blocks * 5 + 6);
    // CMF: deflate with a 32 KiB window; FLG: no dictionary, check bits making CMF*256+FLG a
    // multiple of 31.
    out.extend_from_slice(&[0x78, 0x01]);
    let mut pieces = data.chunks(MAX_STORED).peekable();
    if pieces.peek().is_none() {
        out.extend_from_slice(&[1, 0, 0, 0xFF, 0xFF]);
    }
    while let Some(piece) = pieces.next() {
        out.push(u8::from(pieces.peek().is_none()));
        let len = u16::try_from(piece.len()).unwrap_or(u16::MAX);
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(piece);
    }
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for chunk in data.chunks(5552) {
        for &x in chunk {
            a += u32::from(x);
            b += a;
        }
        a %= 65_521;
        b %= 65_521;
    }
    (b << 16) | a
}

/// Appends a PNG chunk: length, type, data and the CRC-32 of the type and data.
fn chunk(out: &mut Vec<u8>, ty: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&u32::try_from(data.len()).unwrap_or(u32::MAX).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(ty);
    out.extend_from_slice(data);
    let crc = crc32(out.get(start..).unwrap_or_default());
    out.extend_from_slice(&crc.to_be_bytes());
}

fn crc32(bytes: &[u8]) -> u32 {
    let table = crc_table();
    let mut c = 0xFFFF_FFFFu32;
    for &b in bytes {
        c = table.get(((c ^ u32::from(b)) & 0xFF) as usize).copied().unwrap_or(0) ^ (c >> 8);
    }
    !c
}

fn crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    for (n, slot) in (0u32..).zip(table.iter_mut()) {
        let mut c = n;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
        *slot = c;
    }
    table
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_and_adler_match_known_values() {
        assert_eq!(crc32(b"IEND"), 0xAE42_6082);
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
        assert_eq!(adler32(&[]), 1);
    }

    #[test]
    fn stored_blocks_split_at_65535_bytes() {
        let data = vec![7u8; 70_000];
        let z = zlib_stored(&data);
        assert_eq!(z.len(), 2 + 5 + 65_535 + 5 + (70_000 - 65_535) + 4);
        assert_eq!(z[2], 0, "first block is not final");
        assert_eq!(&z[3..5], &65_535u16.to_le_bytes());
        assert_eq!(z[2 + 5 + 65_535], 1, "last block is final");
        assert_eq!(zlib_stored(&[]), [0x78, 0x01, 1, 0, 0, 0xFF, 0xFF, 0, 0, 0, 1]);
    }

    #[test]
    fn info_header_top_down_bitmap_converts() {
        // 1 x 2, top-down (negative height): red then blue.
        let mut dib = 40u32.to_le_bytes().to_vec();
        dib.extend_from_slice(&1i32.to_le_bytes());
        dib.extend_from_slice(&(-2i32).to_le_bytes());
        dib.extend_from_slice(&[1, 0, 24, 0]);
        dib.extend_from_slice(&[0; 24]);
        dib.extend_from_slice(&[0, 0, 255, 0, 255, 0, 0, 0]);
        let png = bitmap_to_png(&dib).unwrap();
        // IDAT data starts after signature (8), IHDR (25) and the IDAT length and type (8);
        // then the zlib header (2) and the stored block header (5).
        let at = 8 + 25 + 8 + 2 + 5;
        assert_eq!(&png[at..at + 8], &[0, 255, 0, 0, 0, 0, 0, 255]);
    }

    #[test]
    fn limit_refuses_a_png_longer_than_it() {
        // 2 x 2, 1-bit, two-colour table.
        let mut dib = 40u32.to_le_bytes().to_vec();
        dib.extend_from_slice(&2i32.to_le_bytes());
        dib.extend_from_slice(&2i32.to_le_bytes());
        dib.extend_from_slice(&[1, 0, 1, 0]);
        dib.extend_from_slice(&[0; 24]);
        dib.extend_from_slice(&[0, 0, 0, 0, 255, 255, 255, 0]);
        dib.extend_from_slice(&[0x40, 0, 0, 0, 0x80, 0, 0, 0]);
        let png = bitmap_to_png(&dib).unwrap();
        assert_eq!(bitmap_to_png_within(&dib, png.len()), Some(png.clone()));
        assert!(bitmap_to_png_within(&dib, png.len() - 1).is_none());
    }

    #[test]
    fn other_bitmaps_are_refused() {
        let mut core = 12u32.to_le_bytes().to_vec();
        core.extend_from_slice(&[1, 0, 1, 0, 1, 0, 32, 0, 0, 0, 0, 0]);
        assert!(bitmap_to_png(&core).is_none(), "32 bits per pixel");
        assert!(bitmap_to_png(&[]).is_none());
        assert!(bitmap_to_png(&64u32.to_le_bytes()).is_none());
    }
}
