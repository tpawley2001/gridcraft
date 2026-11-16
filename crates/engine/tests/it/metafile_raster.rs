//! `metafile::rasterize` paints a parsed metafile drawing into an RGBA bitmap for the screen:
//! the frame (0..1, 0..1) covers the whole bitmap, nothing drawn = transparent.

use gridcraft_engine::metafile::{Drawing, Item, rasterize};

const W: u32 = 200;
const H: u32 = 100;

fn px(buf: &[u8], x: u32, y: u32) -> [u8; 4] {
    let i = ((y * W + x) * 4) as usize;
    [buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]
}

fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<[f32; 2]> {
    vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
}

fn filled(subpaths: Vec<Vec<[f32; 2]>>, rgb: [u8; 3], even_odd: bool) -> Item {
    Item::Path { subpaths, closed: true, fill: Some(rgb), stroke: None, even_odd }
}

fn paint(items: Vec<Item>) -> Vec<u8> {
    let buf = rasterize(&Drawing { items }, W, H).expect("rasterizes");
    assert_eq!(buf.len(), (W * H * 4) as usize, "RGBA8, width x height");
    buf
}

#[test]
fn filled_rectangle_paints_its_pixels_and_leaves_the_rest_transparent() {
    // (0.1, 0.2)-(0.5, 0.6) of 200 x 100 = pixels x 20..100, y 20..60.
    let b = paint(vec![filled(vec![rect(0.1, 0.2, 0.5, 0.6)], [255, 0, 0], false)]);
    assert_eq!(px(&b, 60, 40), [255, 0, 0, 255]);
    assert_eq!(px(&b, 22, 22), [255, 0, 0, 255]);
    assert_eq!(px(&b, 10, 5)[3], 0, "outside: transparent");
    assert_eq!(px(&b, 150, 40)[3], 0, "outside: transparent");
    assert_eq!(px(&b, 60, 80)[3], 0, "outside: transparent");
}

#[test]
fn even_odd_leaves_the_inner_ring_open_and_nonzero_fills_it() {
    let rings = || vec![rect(0.1, 0.1, 0.9, 0.9), rect(0.3, 0.3, 0.7, 0.7)];
    let b = paint(vec![filled(rings(), [0, 0, 255], true)]);
    assert_eq!(px(&b, 100, 50)[3], 0, "even-odd: the inner square is a hole");
    assert_eq!(px(&b, 40, 20), [0, 0, 255, 255], "between the rings is filled");
    // Both rings wind the same way, so nonzero fills the middle too.
    let b = paint(vec![filled(rings(), [0, 0, 255], false)]);
    assert_eq!(px(&b, 100, 50), [0, 0, 255, 255], "nonzero: same-direction rings fill the middle");
}

#[test]
fn stroke_draws_an_open_line_at_least_one_pixel_wide() {
    // A horizontal line across the middle, width 0.01 of the frame width = 2 px.
    let line =
        Item::Path { subpaths: vec![vec![[0.0, 0.5], [1.0, 0.5]]], closed: false, fill: None, stroke: Some(([0, 0, 0], 0.01)), even_odd: false };
    let b = paint(vec![line]);
    let hit = (48..=51).any(|y| px(&b, 100, y) == [0, 0, 0, 255]);
    assert!(hit, "the line covers a pixel on row ~50 at x = 100");
    assert_eq!(px(&b, 100, 20)[3], 0, "away from the line: transparent");
    // A hairline (width 0) still shows as at least one pixel.
    let hair =
        Item::Path { subpaths: vec![vec![[0.0, 0.5], [1.0, 0.5]]], closed: false, fill: None, stroke: Some(([0, 0, 0], 0.0)), even_odd: false };
    let b = paint(vec![hair]);
    assert!((48..=51).any(|y| px(&b, 100, y)[3] == 255), "hairline drawn");
}

#[test]
fn image_is_stretched_over_its_rect() {
    // 2 x 1 bitmap (blue, green) over the whole frame: left half blue, right half green.
    let img = Item::Image { rect: [0.0, 0.0, 1.0, 1.0], rgba: vec![0, 0, 255, 255, 0, 255, 0, 255], size: [2, 1] };
    let b = paint(vec![img]);
    assert_eq!(px(&b, 50, 50), [0, 0, 255, 255]);
    assert_eq!(px(&b, 150, 50), [0, 255, 0, 255]);
    // An image over the right half only leaves the left half transparent.
    let img = Item::Image { rect: [0.5, 0.0, 0.5, 1.0], rgba: vec![255, 255, 0, 255], size: [1, 1] };
    let b = paint(vec![img]);
    assert_eq!(px(&b, 50, 50)[3], 0);
    assert_eq!(px(&b, 150, 50), [255, 255, 0, 255]);
}

#[test]
fn later_items_paint_over_earlier_ones() {
    let b = paint(vec![filled(vec![rect(0.0, 0.0, 1.0, 1.0)], [255, 0, 0], false), filled(vec![rect(0.5, 0.0, 1.0, 1.0)], [0, 255, 0], false)]);
    assert_eq!(px(&b, 50, 50), [255, 0, 0, 255]);
    assert_eq!(px(&b, 150, 50), [0, 255, 0, 255]);
}

#[test]
fn text_items_are_left_to_the_caller() {
    let t = Item::Text {
        origin: [0.1, 0.5],
        size: 0.3,
        angle: 0.0,
        text: "Hello".into(),
        face: "Arial".into(),
        bold: false,
        italic: false,
        color: [0, 0, 0],
    };
    let b = paint(vec![t]);
    assert!(b.chunks(4).all(|p| p[3] == 0), "rasterize paints no text");
}

#[test]
fn empty_or_oversized_bitmaps_are_refused() {
    let d = Drawing { items: vec![] };
    assert!(rasterize(&d, 0, 10).is_none());
    assert!(rasterize(&d, 10, 0).is_none());
    assert!(rasterize(&d, 4097, 4097).is_none(), "more than 16,777,216 pixels");
    assert!(rasterize(&d, 4096, 4096).is_some(), "exactly 16,777,216 pixels is allowed");
}
