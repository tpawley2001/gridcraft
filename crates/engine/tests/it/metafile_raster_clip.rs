//! `metafile::rasterize` honours `Item::Clip`: drawing after a clip only paints pixels whose
//! centre lies in the union of its picture-relative [x, y, w, h] rectangles; `None` lifts the
//! clip, `Some(vec![])` hides everything.

use gridcraft_engine::metafile::{Drawing, Item, rasterize};

const W: u32 = 200;
const H: u32 = 100;
const RED: [u8; 4] = [255, 0, 0, 255];

fn px(buf: &[u8], x: u32, y: u32) -> [u8; 4] {
    let i = ((y * W + x) * 4) as usize;
    [buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]
}

fn fill_all(rgb: [u8; 3]) -> Item {
    Item::Path { subpaths: vec![vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]], closed: true, fill: Some(rgb), stroke: None, even_odd: false }
}

fn clip(rects: &[[f32; 4]]) -> Item {
    Item::Clip(Some(rects.to_vec()))
}

fn paint(items: Vec<Item>) -> Vec<u8> {
    let buf = rasterize(&Drawing { items }, W, H).expect("rasterizes");
    assert_eq!(buf.len(), (W * H * 4) as usize);
    buf
}

fn all_transparent(b: &[u8]) -> bool {
    b.iter().skip(3).step_by(4).all(|a| *a == 0)
}

#[test]
fn fill_is_limited_to_the_clip_rect() {
    let b = paint(vec![clip(&[[0.0, 0.0, 0.5, 1.0]]), fill_all([255, 0, 0])]);
    assert_eq!(px(&b, 50, 50), RED, "inside the clip");
    assert_eq!(px(&b, 150, 50)[3], 0, "outside the clip: transparent");
}

#[test]
fn clip_none_lifts_the_clip() {
    let b = paint(vec![clip(&[[0.0, 0.0, 0.5, 1.0]]), fill_all([255, 0, 0]), Item::Clip(None), fill_all([0, 0, 255])]);
    assert_eq!(px(&b, 150, 50), [0, 0, 255, 255], "after Clip(None) the whole picture is drawn");
    assert_eq!(px(&b, 50, 50), [0, 0, 255, 255]);
}

#[test]
fn empty_clip_hides_everything() {
    let b = paint(vec![Item::Clip(Some(vec![])), fill_all([255, 0, 0])]);
    assert!(all_transparent(&b), "Some(vec![]) clips everything away");
}

#[test]
fn clip_is_the_union_of_its_rects() {
    let b = paint(vec![clip(&[[0.0, 0.0, 0.25, 1.0], [0.75, 0.0, 0.25, 1.0]]), fill_all([255, 0, 0])]);
    assert_eq!(px(&b, 25, 50), RED);
    assert_eq!(px(&b, 100, 50)[3], 0, "between the rects: transparent");
    assert_eq!(px(&b, 175, 50), RED);
}

#[test]
fn image_is_clipped() {
    let img = Item::Image { rect: [0.0, 0.0, 1.0, 1.0], rgba: vec![0, 255, 0, 255], size: [1, 1] };
    let b = paint(vec![clip(&[[0.0, 0.0, 1.0, 0.5]]), img]);
    assert_eq!(px(&b, 100, 25), [0, 255, 0, 255]);
    assert_eq!(px(&b, 100, 75)[3], 0, "bottom half clipped");
}

#[test]
fn stroke_is_clipped() {
    let line =
        Item::Path { subpaths: vec![vec![[0.0, 0.5], [1.0, 0.5]]], closed: false, fill: None, stroke: Some(([0, 0, 0], 0.01)), even_odd: false };
    let b = paint(vec![clip(&[[0.0, 0.0, 0.5, 1.0]]), line]);
    assert!((48..=51).any(|y| px(&b, 50, y)[3] == 255), "the line shows inside the clip");
    assert!((48..=51).all(|y| px(&b, 150, y)[3] == 0), "and not outside it");
}

#[test]
fn pixel_centre_decides_the_clip_edge() {
    // x = 0.1 of 200 px = 20.0: pixel 19 (centre 19.5) is inside, pixel 20 (centre 20.5) is not.
    let b = paint(vec![clip(&[[0.0, 0.0, 0.1, 1.0]]), fill_all([255, 0, 0])]);
    assert_eq!(px(&b, 19, 50), RED);
    assert_eq!(px(&b, 20, 50)[3], 0);
}

#[test]
fn clip_rect_past_the_frame_counts_only_its_visible_part() {
    // [-0.5, -0.5, 1, 1] covers x 0..100, y 0..50 of the bitmap.
    let b = paint(vec![clip(&[[-0.5, -0.5, 1.0, 1.0]]), fill_all([255, 0, 0])]);
    assert_eq!(px(&b, 50, 25), RED);
    assert_eq!(px(&b, 150, 75)[3], 0);
    assert_eq!(px(&b, 50, 75)[3], 0);
}

#[test]
fn non_finite_clip_rect_contains_nothing() {
    let b = paint(vec![clip(&[[f32::NAN, 0.0, 1.0, 1.0]]), fill_all([255, 0, 0])]);
    assert!(all_transparent(&b));
    let b = paint(vec![clip(&[[0.0, 0.0, f32::INFINITY, 1.0]]), fill_all([255, 0, 0])]);
    assert!(all_transparent(&b));
}

#[test]
fn clip_alone_paints_nothing() {
    let text = Item::Text {
        origin: [0.1, 0.5],
        size: 0.2,
        angle: 0.0,
        text: "A".into(),
        face: "Arial".into(),
        bold: false,
        italic: false,
        color: [0, 0, 0],
    };
    let b = paint(vec![clip(&[[0.0, 0.0, 1.0, 1.0]]), text]);
    assert!(all_transparent(&b), "text runs are drawn by the caller, not the rasterizer");
}
