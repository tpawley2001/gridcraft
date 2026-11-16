//! EMF bitmaps drawn with non-copy raster operations: the mask idioms real metafiles use for
//! transparent pictures (SRCAND + SRCPAINT, SRCAND + SRCINVERT, SRCPAINT + SRCAND at one
//! destination) become one image with transparent pixels instead of being skipped.
//!
//! Every EMF has the frame (0, 0)-(1000, 500) in 0.01 mm on a 1000 x 1000 pixel, 100 x 100 mm
//! device, so the frame is 100 x 50 pixels; each bitmap is 2 x 1 pixels stretched over all of it.

use gridcraft_engine::metafile::{Item, parse_emf};

const SRCCOPY: u32 = 0x00CC_0020;
const SRCAND: u32 = 0x0088_00C6;
const SRCPAINT: u32 = 0x00EE_0086;
const SRCINVERT: u32 = 0x0066_0046;
const DSTCOPY: u32 = 0x00AA_0029;

const BLACK: [u8; 3] = [0, 0, 0];
const WHITE: [u8; 3] = [255, 255, 255];
const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];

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

/// EMR_STRETCHDIBITS: a 2 x 1 BI_RGB 24-bpp DIB with pixels `px` (RGB) drawn with `rop` at
/// logical (`x`, 0), `w` x 50 logical units (= pixels).
fn stretch(rop: u32, px: [[u8; 3]; 2], x: i32, w: i32) -> Vec<u8> {
    let bmi = [i32s(&[40, 2, 1]), [1u16, 24].iter().flat_map(|v| v.to_le_bytes()).collect(), i32s(&[0, 8, 0, 0, 0, 0])].concat();
    let bits = vec![px[0][2], px[0][1], px[0][0], px[1][2], px[1][1], px[1][0], 0, 0];
    let fixed = 80u32;
    let body = [
        i32s(&[0, 0, 99, 49]),
        i32s(&[x, 0, 0, 0, 2, 1]),
        u32s(&[fixed, bmi.len() as u32, fixed + bmi.len() as u32, bits.len() as u32, 0, rop]),
        i32s(&[w, 50]),
        bmi,
        bits,
    ]
    .concat();
    rec(81, &body)
}

/// EMR_BITBLT without a source bitmap over the whole frame.
fn blt_no_bitmap(rop: u32) -> Vec<u8> {
    let mut b = [i32s(&[0, 0, 99, 49, 0, 0, 100, 50]), u32s(&[rop]), i32s(&[0, 0])].concat();
    b.extend([1.0f32, 0.0, 0.0, 1.0, 0.0, 0.0].iter().flat_map(|v| v.to_le_bytes()));
    b.extend(u32s(&[0, 0, 0, 0, 0, 0]));
    rec(76, &b)
}

type ImageView = ([f32; 4], Vec<u8>, [u32; 2]);

fn images(records: &[Vec<u8>]) -> Vec<ImageView> {
    let d = parse_emf(&emf(records)).expect("an EMF parses");
    d.items
        .iter()
        .filter_map(|i| match i {
            Item::Image { rect, rgba, size } => Some((*rect, rgba.clone(), *size)),
            _ => None,
        })
        .collect()
}

fn near(a: [f32; 4], b: [f32; 4]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-3)
}

/// Checks a 2 x 1 image pixel by pixel: `Some(rgb)` = opaque with that colour, `None` = transparent.
fn assert_pixels(img: &ImageView, want: [Option<[u8; 3]>; 2], what: &str) {
    let (_, rgba, size) = img;
    assert_eq!(*size, [2, 1], "{what}: size");
    for (i, w) in want.iter().enumerate() {
        let p = &rgba[i * 4..i * 4 + 4];
        match w {
            Some(rgb) => assert_eq!(p, &[rgb[0], rgb[1], rgb[2], 255], "{what}: pixel {i} opaque"),
            None => assert_eq!(p[3], 0, "{what}: pixel {i} transparent, got {p:?}"),
        }
    }
}

#[test]
fn srcand_mask_then_srcpaint_image_is_one_image_transparent_outside_the_mask() {
    // Mask: black = shape. Image: red inside the shape, black outside.
    let imgs = images(&[stretch(SRCAND, [BLACK, WHITE], 0, 100), stretch(SRCPAINT, [RED, BLACK], 0, 100)]);
    assert_eq!(imgs.len(), 1, "the mask and the image make one picture");
    assert!(near(imgs[0].0, [0.0, 0.0, 1.0, 1.0]), "rect {:?}", imgs[0].0);
    assert_pixels(&imgs[0], [Some(RED), None], "SRCAND + SRCPAINT");
}

#[test]
fn srcand_mask_then_srcinvert_image_is_one_image_transparent_outside_the_mask() {
    let imgs = images(&[stretch(SRCAND, [BLACK, WHITE], 0, 100), stretch(SRCINVERT, [GREEN, BLACK], 0, 100)]);
    assert_eq!(imgs.len(), 1);
    assert_pixels(&imgs[0], [Some(GREEN), None], "SRCAND + SRCINVERT");
}

#[test]
fn srcpaint_mask_then_srcand_image_followed_by_dstcopy_is_one_image() {
    // Mask: white = shape. Image: white outside the shape, blue inside. Then a no-op DSTCOPY blit.
    let imgs = images(&[stretch(SRCPAINT, [BLACK, WHITE], 0, 100), stretch(SRCAND, [WHITE, BLUE], 0, 100), blt_no_bitmap(DSTCOPY)]);
    assert_eq!(imgs.len(), 1);
    assert_pixels(&imgs[0], [None, Some(BLUE)], "SRCPAINT + SRCAND");
}

#[test]
fn a_lone_srcand_bitmap_keeps_its_dark_pixels_and_drops_white() {
    // d & white = d (transparent); d & red is black on black, red on white -> red over the white page.
    let imgs = images(&[stretch(SRCAND, [WHITE, RED], 0, 100)]);
    assert_eq!(imgs.len(), 1, "SRCAND alone is drawn, not skipped");
    assert_pixels(&imgs[0], [None, Some(RED)], "lone SRCAND");
}

#[test]
fn blits_at_different_rects_are_separate_images() {
    let imgs = images(&[stretch(SRCAND, [BLACK, WHITE], 0, 50), stretch(SRCPAINT, [RED, BLACK], 50, 50)]);
    assert_eq!(imgs.len(), 2, "different destinations are not combined");
    assert!(near(imgs[0].0, [0.0, 0.0, 0.5, 1.0]), "rect {:?}", imgs[0].0);
    assert!(near(imgs[1].0, [0.5, 0.0, 0.5, 1.0]), "rect {:?}", imgs[1].0);
    // SRCAND alone: d & black = black always (opaque black); d & white = d (transparent).
    assert_pixels(&imgs[0], [Some(BLACK), None], "lone SRCAND mask");
    // SRCPAINT alone: d | red differs over black/white -> white over the page; d | black = d.
    assert_pixels(&imgs[1], [Some(WHITE), None], "lone SRCPAINT image");
}

#[test]
fn a_plain_srccopy_bitmap_stays_fully_opaque() {
    let imgs = images(&[stretch(SRCCOPY, [RED, WHITE], 0, 100)]);
    assert_eq!(imgs.len(), 1);
    assert_pixels(&imgs[0], [Some(RED), Some(WHITE)], "SRCCOPY");
}
