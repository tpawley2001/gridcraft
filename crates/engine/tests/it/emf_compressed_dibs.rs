//! EMF bitmaps stored as compressed DIBs: BI_BITFIELDS (16/32 bpp with colour masks) and
//! BI_RLE8 / BI_RLE4 run-length encoding decode instead of being dropped.
//!
//! Every EMF has the frame (0, 0)-(1000, 500) in 0.01 mm on a 1000 x 1000 pixel, 100 x 100 mm
//! device; each bitmap is stretched over the whole frame.

use gridcraft_engine::metafile::{Item, parse_emf};

const BI_RLE8: u32 = 1;
const BI_RLE4: u32 = 2;
const BI_BITFIELDS: u32 = 3;

const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

fn i32s(v: &[i32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn u32s(v: &[u32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn rec(ty: u32, body: &[u8]) -> Vec<u8> {
    [&ty.to_le_bytes()[..], &((body.len() + 8) as u32).to_le_bytes(), body].concat()
}

fn emf(records: &[Vec<u8>]) -> Vec<u8> {
    let body: Vec<u8> = records.concat();
    let eof = rec(14, &i32s(&[0, 16, 20]));
    let total = 88 + body.len() + eof.len();
    let mut head = Vec::new();
    head.extend(i32s(&[0, 0, 99, 49]));
    head.extend(i32s(&[0, 0, 1000, 500]));
    head.extend(0x464D_4520u32.to_le_bytes());
    head.extend(0x0001_0000u32.to_le_bytes());
    head.extend((total as u32).to_le_bytes());
    head.extend(((records.len() + 2) as u32).to_le_bytes());
    head.extend([4, 0, 0, 0]);
    head.extend(i32s(&[0, 0, 0]));
    head.extend(i32s(&[1000, 1000]));
    head.extend(i32s(&[100, 100]));
    [rec(1, &head), body, eof].concat()
}

/// A 40-byte BITMAPINFOHEADER (bottom-up, `height` > 0).
fn info(width: i32, height: i32, bpp: u16, compression: u32, size_image: u32, clr_used: u32) -> Vec<u8> {
    [i32s(&[40, width, height]), [1u16, bpp].iter().flat_map(|v| v.to_le_bytes()).collect(), u32s(&[compression, size_image, 0, 0, clr_used, 0])]
        .concat()
}

/// Palette: 0 black, 1 red, 2 green, 3 blue (RGBQUAD = blue, green, red, reserved).
fn palette() -> Vec<u8> {
    vec![0, 0, 0, 0, 0, 0, 255, 0, 0, 255, 0, 0, 255, 0, 0, 0]
}

/// EMR_STRETCHDIBITS (SRCCOPY) of a `w` x `h` DIB over the whole 100 x 50 frame; returns the
/// decoded image (top-down RGBA) and its pixel size, or `None` when nothing was drawn.
fn decode(bmi: Vec<u8>, bits: Vec<u8>, w: i32, h: i32) -> Option<(Vec<u8>, [u32; 2])> {
    let fixed = 80u32;
    let body = [
        i32s(&[0, 0, 99, 49]),
        i32s(&[0, 0, 0, 0, w, h]),
        u32s(&[fixed, bmi.len() as u32, fixed + bmi.len() as u32, bits.len() as u32, 0, 0x00CC_0020]),
        i32s(&[100, 50]),
        bmi,
        bits,
    ]
    .concat();
    let d = parse_emf(&emf(&[rec(81, &body)])).expect("an EMF parses");
    d.items.iter().find_map(|i| match i {
        Item::Image { rgba, size, .. } => Some((rgba.clone(), *size)),
        _ => None,
    })
}

/// Opaque pixels compare in full; `None` = a transparent pixel (alpha 0).
fn assert_pixels(got: Option<(Vec<u8>, [u32; 2])>, size: [u32; 2], want: &[Option<[u8; 4]>], what: &str) {
    let (rgba, s) = got.unwrap_or_else(|| panic!("{what}: no image drawn"));
    assert_eq!(s, size, "{what}: size");
    assert_eq!(rgba.len(), want.len() * 4, "{what}: pixel count");
    for (i, w) in want.iter().enumerate() {
        let p = &rgba[i * 4..i * 4 + 4];
        match w {
            Some(px) => assert_eq!(p, px, "{what}: pixel {i}"),
            None => assert_eq!(p[3], 0, "{what}: pixel {i} transparent, got {p:?}"),
        }
    }
}

#[test]
fn bitfields_565_16bpp_scales_each_channel_to_8_bits() {
    // Masks red 0xF800, green 0x07E0, blue 0x001F. 0x8410 = red 16/31, green 32/63, blue 16/31.
    let bmi = [info(3, 1, 16, BI_BITFIELDS, 8, 0), u32s(&[0xF800, 0x07E0, 0x001F])].concat();
    let bits = [0xF800u16, 0x07E0, 0x8410, 0].iter().flat_map(|v| v.to_le_bytes()).collect();
    let want = [Some(RED), Some(GREEN), Some([132, 130, 132, 255])];
    assert_pixels(decode(bmi, bits, 3, 1), [3, 1], &want, "BI_BITFIELDS 565");
}

#[test]
fn bitfields_32bpp_uses_the_masks_not_the_bgr_byte_order() {
    // Red in the low byte, blue in the third: the reverse of BI_RGB's byte order.
    let bmi = [info(2, 1, 32, BI_BITFIELDS, 8, 0), u32s(&[0x0000_00FF, 0x0000_FF00, 0x00FF_0000])].concat();
    let bits = u32s(&[0x0000_00FF, 0x00FF_0000]);
    assert_pixels(decode(bmi, bits, 2, 1), [2, 1], &[Some(RED), Some(BLUE)], "BI_BITFIELDS 32");
}

#[test]
fn rle8_encoded_and_absolute_runs_fill_rows_bottom_up() {
    // Bottom row: 4 x red (encoded); end of line; top row: absolute green, blue, green, blue; end of bitmap.
    let bits = vec![4, 1, 0, 0, 0, 4, 2, 3, 2, 3, 0, 1];
    let bmi = [info(4, 2, 8, BI_RLE8, bits.len() as u32, 4), palette()].concat();
    let want = [Some(GREEN), Some(BLUE), Some(GREEN), Some(BLUE), Some(RED), Some(RED), Some(RED), Some(RED)];
    assert_pixels(decode(bmi, bits, 4, 2), [4, 2], &want, "RLE8");
}

#[test]
fn rle8_odd_absolute_run_is_padded_to_a_word() {
    let bits = vec![0, 3, 1, 2, 3, 0, 0, 1];
    let bmi = [info(3, 1, 8, BI_RLE8, bits.len() as u32, 4), palette()].concat();
    assert_pixels(decode(bmi, bits, 3, 1), [3, 1], &[Some(RED), Some(GREEN), Some(BLUE)], "RLE8 padding");
}

#[test]
fn rle8_delta_leaves_skipped_pixels_transparent() {
    // 1 red, delta right 1, 1 blue, end of bitmap.
    let bits = vec![1, 1, 0, 2, 1, 0, 1, 3, 0, 1];
    let bmi = [info(3, 1, 8, BI_RLE8, bits.len() as u32, 4), palette()].concat();
    assert_pixels(decode(bmi, bits, 3, 1), [3, 1], &[Some(RED), None, Some(BLUE)], "RLE8 delta");
}

#[test]
fn rle4_encoded_runs_alternate_the_two_nibbles() {
    let bits = vec![4, 0x12, 0, 1];
    let bmi = [info(4, 1, 4, BI_RLE4, bits.len() as u32, 4), palette()].concat();
    assert_pixels(decode(bmi, bits, 4, 1), [4, 1], &[Some(RED), Some(GREEN), Some(RED), Some(GREEN)], "RLE4 encoded");
}

#[test]
fn rle4_absolute_run_then_encoded_run() {
    // Absolute 3 indexes (3, 1, 2) in two bytes, then 1 pixel of index 1, end of bitmap.
    let bits = vec![0, 3, 0x31, 0x20, 1, 0x10, 0, 1];
    let bmi = [info(4, 1, 4, BI_RLE4, bits.len() as u32, 4), palette()].concat();
    assert_pixels(decode(bmi, bits, 4, 1), [4, 1], &[Some(BLUE), Some(RED), Some(GREEN), Some(RED)], "RLE4 absolute");
}

#[test]
fn truncated_rle_does_not_panic() {
    for bits in [vec![0u8], vec![0, 3, 1], vec![0, 2, 200], vec![255, 1, 255, 1, 255, 1]] {
        let bmi = [info(4, 2, 8, BI_RLE8, bits.len() as u32, 4), palette()].concat();
        let _ = decode(bmi, bits, 4, 2);
    }
}
