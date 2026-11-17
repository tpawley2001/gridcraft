//! EMR_ALPHABLEND ([MS-EMF] 2.3.1.1) draws its source bitmap with per-pixel (premultiplied) or
//! constant alpha. The parser turns it into an `Item::Image` with straight (unpremultiplied) RGBA.
//!
//! Every EMF here has the frame (0, 0)-(1000, 500) in 0.01 mm on a device of 1000 x 1000 pixels
//! that is 100 x 100 mm, so one pixel is 0.1 mm and the frame is 100 x 50 pixels.

use gridcraft_engine::metafile::{Item, parse_emf};

fn i32s(v: &[i32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn u32s(v: &[u32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn rec(ty: u32, body: &[u8]) -> Vec<u8> {
    [&ty.to_le_bytes()[..], &((body.len() + 8) as u32).to_le_bytes(), body].concat()
}

/// A whole EMF: header, `records`, EOF.
fn emf(records: &[Vec<u8>]) -> Vec<u8> {
    let body: Vec<u8> = records.concat();
    let eof = rec(14, &i32s(&[0, 16, 20]));
    let total = 88 + body.len() + eof.len();
    let mut head = Vec::new();
    head.extend(i32s(&[0, 0, 99, 49])); // rclBounds (device pixels)
    head.extend(i32s(&[0, 0, 1000, 500])); // rclFrame (0.01 mm)
    head.extend(0x464D_4520u32.to_le_bytes()); // " EMF"
    head.extend(0x0001_0000u32.to_le_bytes()); // version
    head.extend((total as u32).to_le_bytes()); // nBytes
    head.extend(((records.len() + 2) as u32).to_le_bytes()); // nRecords
    head.extend([4, 0, 0, 0]); // nHandles, reserved
    head.extend(i32s(&[0, 0, 0])); // nDescription, offDescription, nPalEntries
    head.extend(i32s(&[1000, 1000])); // szlDevice
    head.extend(i32s(&[100, 100])); // szlMillimeters
    [rec(1, &head), body, eof].concat()
}

/// BITMAPINFOHEADER (40 bytes) for a `w` x `h` DIB; BI_BITFIELDS (3) adds the R, G, B masks.
fn bmi(w: i32, h: i32, bpp: u16, compression: u32) -> Vec<u8> {
    let mut b = [i32s(&[40, w, h]), [1u16, bpp].iter().flat_map(|v| v.to_le_bytes()).collect(), u32s(&[compression, 0, 0, 0, 0, 0])].concat();
    if compression == 3 {
        b.extend(u32s(&[0x00FF_0000, 0x0000_FF00, 0x0000_00FF]));
    }
    b
}

/// One EMR_ALPHABLEND record (type 114): `dest` = [x, y, cx, cy], blend = [op, flags, SCA, format],
/// the whole `info` x `bits` DIB as source (`src_size` = cxSrc, cySrc at source origin 0, 0).
fn alpha_blend(dest: [i32; 4], blend: [u8; 4], info: &[u8], bits: &[u8], src_size: [i32; 2]) -> Vec<u8> {
    let fixed = 108u32; // record header (8) + the fixed fields; the DIB follows
    let body = [
        i32s(&[0, 0, 99, 49]),                                                            // Bounds
        i32s(&dest),                                                                      // xDest, yDest, cxDest, cyDest
        blend.to_vec(),                                                                   // BLENDFUNCTION
        i32s(&[0, 0]),                                                                    // xSrc, ySrc
        [1.0f32, 0.0, 0.0, 1.0, 0.0, 0.0].iter().flat_map(|v| v.to_le_bytes()).collect(), // XformSrc
        u32s(&[0, 0]),                                                                    // BkColorSrc, UsageSrc (DIB_RGB_COLORS)
        u32s(&[fixed, info.len() as u32, fixed + info.len() as u32, bits.len() as u32]),
        i32s(&src_size), // cxSrc, cySrc
        info.to_vec(),
        bits.to_vec(),
    ]
    .concat();
    assert_eq!(body.len() + 8, fixed as usize + info.len() + bits.len());
    rec(114, &body)
}

type Img = ([f32; 4], Vec<u8>, [u32; 2]);

fn images(items: &[Item]) -> Vec<Img> {
    items
        .iter()
        .filter_map(|i| match i {
            Item::Image { rect, rgba, size } => Some((*rect, rgba.clone(), *size)),
            _ => None,
        })
        .collect()
}

fn near(a: [f32; 4], b: [f32; 4]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 0.02)
}

const SRC_OVER_PER_PIXEL: [u8; 4] = [0, 0, 255, 1];

#[test]
fn premultiplied_32bpp_bitfields_become_straight_rgba_over_the_destination() {
    // 2 x 1, bytes B, G, R, A: opaque red, then blue at alpha 128 premultiplied (B = 128).
    let bits = [0, 0, 255, 255, 128, 0, 0, 128];
    let d = parse_emf(&emf(&[alpha_blend([0, 0, 100, 50], SRC_OVER_PER_PIXEL, &bmi(2, 1, 32, 3), &bits, [2, 1])])).expect("an EMF parses");
    let imgs = images(&d.items);
    assert_eq!(imgs.len(), 1, "one image: {:?}", d.items);
    let (rect, rgba, size) = &imgs[0];
    assert_eq!(*size, [2, 1]);
    assert_eq!(rgba, &vec![255, 0, 0, 255, 0, 0, 255, 128], "unpremultiplied: blue 128/128 -> 255");
    assert!(near(*rect, [0.0, 0.0, 1.0, 1.0]), "image rect {rect:?}");
}

#[test]
fn constant_alpha_scales_per_pixel_alpha_and_transparent_pixels_stay_clear() {
    // 3 x 1 BI_RGB 32 bpp, SCA 128: opaque red; (B 7, G 101, R 50, A 200); fully transparent.
    // a' = round(a * 128 / 255): 255 -> 128, 200 -> 100. c' = round(c * 255 / a): 50 -> 64, 101 -> 129, 7 -> 9.
    let bits = [0, 0, 255, 255, 7, 101, 50, 200, 0, 0, 0, 0];
    let d = parse_emf(&emf(&[alpha_blend([0, 0, 100, 50], [0, 0, 128, 1], &bmi(3, 1, 32, 0), &bits, [3, 1])])).expect("an EMF parses");
    let imgs = images(&d.items);
    assert_eq!(imgs.len(), 1, "one image: {:?}", d.items);
    assert_eq!(imgs[0].1, vec![255, 0, 0, 128, 64, 129, 9, 100, 0, 0, 0, 0]);
}

#[test]
fn without_per_pixel_alpha_every_pixel_takes_the_constant_alpha() {
    // AlphaFormat 0, SCA 128, 2 x 1 BI_RGB 24 bpp (blue, then green; row padded to 8 bytes).
    let bits = [255, 0, 0, 0, 255, 0, 0, 0];
    let d = parse_emf(&emf(&[alpha_blend([0, 0, 100, 50], [0, 0, 128, 0], &bmi(2, 1, 24, 0), &bits, [2, 1])])).expect("an EMF parses");
    let imgs = images(&d.items);
    assert_eq!(imgs.len(), 1, "one image: {:?}", d.items);
    assert_eq!(imgs[0].1, vec![0, 0, 255, 128, 0, 255, 0, 128]);
}

#[test]
fn bottom_up_rows_and_a_smaller_destination() {
    // 1 x 2 bottom-up (positive height): the first stored row (red) is the bottom one. Drawn into
    // device (0,0)-(50,25), the top-left quarter of the frame.
    let bits = [0, 0, 255, 255, 0, 255, 0, 255];
    let d = parse_emf(&emf(&[alpha_blend([0, 0, 50, 25], SRC_OVER_PER_PIXEL, &bmi(1, 2, 32, 3), &bits, [1, 2])])).expect("an EMF parses");
    let imgs = images(&d.items);
    assert_eq!(imgs.len(), 1, "one image: {:?}", d.items);
    let (rect, rgba, size) = &imgs[0];
    assert_eq!(*size, [1, 2]);
    assert_eq!(rgba, &vec![0, 255, 0, 255, 255, 0, 0, 255], "top row green, bottom row red");
    assert!(near(*rect, [0.0, 0.0, 0.5, 0.5]), "image rect {rect:?}");
}

#[test]
fn zero_constant_alpha_and_malformed_records_draw_nothing_and_later_records_still_draw() {
    let bits = [0, 0, 255, 255];
    let info = bmi(1, 1, 32, 3);
    let zero_sca = alpha_blend([0, 0, 100, 50], [0, 0, 0, 1], &info, &bits, [1, 1]);
    // offBitsSrc pointing past the end of the record.
    let mut bad_offset = alpha_blend([0, 0, 100, 50], SRC_OVER_PER_PIXEL, &info, &bits, [1, 1]);
    bad_offset[92..96].copy_from_slice(&10_000u32.to_le_bytes());
    // A record cut short in its fixed fields (Size says 48 bytes).
    let short = rec(114, &i32s(&[0, 0, 99, 49, 0, 0, 100, 50, 0x01FF_0000, 0, 0]));
    // DIB_PAL_COLORS source.
    let mut pal = alpha_blend([0, 0, 100, 50], SRC_OVER_PER_PIXEL, &info, &bits, [1, 1]);
    pal[80..84].copy_from_slice(&1u32.to_le_bytes());
    let rect = rec(43, &i32s(&[10, 10, 50, 30]));
    let d = parse_emf(&emf(&[zero_sca, bad_offset, short, pal, rect])).expect("an EMF parses");
    assert!(images(&d.items).is_empty(), "nothing drawn: {:?}", d.items);
    assert!(d.items.iter().any(|i| matches!(i, Item::Path { .. })), "the rectangle after them still draws");
}
