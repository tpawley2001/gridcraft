//! EMF clip paths ([MS-EMF] 2.3.2.5 EMR_SELECTCLIPPATH): the path built between EMR_BEGINPATH and
//! EMR_ENDPATH becomes a clip shape for every item drawn after it. The interpreter emits
//! `Item::ClipPath` (a list of shapes, all of which must contain a point) before a drawing item
//! whenever the path clip changes; `metafile::rasterize` honours it.
//!
//! Frame (0, 0)-(1000, 500) in 0.01 mm on a 1000 x 1000 pixel, 100 x 100 mm device, so one logical
//! unit = one device pixel and the frame is 100 x 50 pixels: picture-relative x = px / 100, y = px / 50.

use gridcraft_engine::metafile::{ClipShape, Item, parse_emf, rasterize};

fn i32s(v: &[i32]) -> Vec<u8> {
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

/// EMR_CREATEBRUSHINDIRECT (solid red) into slot 1 + EMR_SELECTOBJECT, and EMR_RECTANGLE over the
/// whole frame.
fn red_fill() -> Vec<Vec<u8>> {
    vec![
        rec(39, &[1u32.to_le_bytes(), 0u32.to_le_bytes(), 0x0000_00FFu32.to_le_bytes(), 0u32.to_le_bytes()].concat()),
        rec(37, &1u32.to_le_bytes()),
        rec(43, &i32s(&[0, 0, 100, 50])),
    ]
}

fn full_rect() -> Vec<u8> {
    rec(43, &i32s(&[0, 0, 100, 50]))
}

fn begin_path() -> Vec<u8> {
    rec(59, &[])
}
fn end_path() -> Vec<u8> {
    rec(60, &[])
}
fn close_figure() -> Vec<u8> {
    rec(61, &[])
}
fn move_to(x: i32, y: i32) -> Vec<u8> {
    rec(27, &i32s(&[x, y]))
}
/// EMR_POLYLINETO16 (89) / EMR_POLYBEZIERTO16 (88): bounds, count, 16-bit points.
fn poly16(ty: u32, pts: &[[i16; 2]]) -> Vec<u8> {
    let mut b = i32s(&[0, 0, 100, 50]);
    b.extend((pts.len() as u32).to_le_bytes());
    for p in pts {
        b.extend(p[0].to_le_bytes());
        b.extend(p[1].to_le_bytes());
    }
    rec(ty, &b)
}
fn select_clip_path(mode: u32) -> Vec<u8> {
    rec(67, &mode.to_le_bytes())
}
/// EMR_EXTSELECTCLIPRGN with no region data (RGN_COPY = reset to no clip).
fn reset_rgn() -> Vec<u8> {
    rec(75, &[0u32.to_le_bytes(), 5u32.to_le_bytes()].concat())
}
fn intersect(l: i32, t: i32, r: i32, b: i32) -> Vec<u8> {
    rec(30, &i32s(&[l, t, r, b]))
}

const RGN_AND: u32 = 1;
const RGN_COPY: u32 = 5;

/// Triangle (0,0) (100,0) (0,50) as a path: the upper-left half of the frame.
fn triangle_path() -> Vec<Vec<u8>> {
    vec![begin_path(), move_to(0, 0), poly16(89, &[[100, 0], [0, 50]]), close_figure(), end_path()]
}

/// Right half (50,0)-(100,50) as a polyline path.
fn right_half_path() -> Vec<Vec<u8>> {
    vec![begin_path(), move_to(50, 0), poly16(89, &[[100, 0], [100, 50], [50, 50]]), close_figure(), end_path()]
}

/// The path clip in force for each drawing item (empty = none).
fn path_clips(items: &[Item]) -> Vec<Vec<ClipShape>> {
    let mut cur = Vec::new();
    let mut out = Vec::new();
    for it in items {
        match it {
            Item::ClipPath(c) => cur = c.clone(),
            Item::Clip(_) => {}
            _ => out.push(cur.clone()),
        }
    }
    out
}

fn rect_clips(items: &[Item]) -> Vec<Option<Vec<[f32; 4]>>> {
    let mut cur = None;
    let mut out = Vec::new();
    for it in items {
        match it {
            Item::Clip(c) => cur = c.clone(),
            Item::ClipPath(_) => {}
            _ => out.push(cur.clone()),
        }
    }
    out
}

fn near(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).abs() < 0.02 && (a[1] - b[1]).abs() < 0.02
}

fn parse(records: Vec<Vec<u8>>) -> Vec<Item> {
    parse_emf(&emf(&records)).expect("an EMF parses").items
}

#[test]
fn no_clip_path_records_emit_no_clip_path_items() {
    let items = parse(vec![full_rect()]);
    assert!(!items.iter().any(|i| matches!(i, Item::ClipPath(_))), "{items:?}");
}

#[test]
fn selectclippath_copy_makes_the_path_the_clip() {
    let mut r = triangle_path();
    r.push(select_clip_path(RGN_COPY));
    r.push(full_rect());
    let items = parse(r);
    let pc = path_clips(&items);
    assert_eq!(pc.len(), 1, "{items:?}");
    assert_eq!(pc[0].len(), 1, "one shape: {:?}", pc[0]);
    let shape = &pc[0][0];
    assert_eq!(shape.subpaths.len(), 1);
    let pts = &shape.subpaths[0];
    for want in [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]] {
        assert!(pts.iter().any(|p| near(*p, want)), "{want:?} missing from {pts:?}");
    }
    // The default fill mode is ALTERNATE.
    assert!(shape.even_odd);
    // RGN_COPY with a path leaves no rectangle clip.
    assert_eq!(rect_clips(&items)[0], None);
}

#[test]
fn selectclippath_uses_the_winding_fill_mode_when_set() {
    let mut r = vec![rec(19, &2u32.to_le_bytes())];
    r.extend(triangle_path());
    r.push(select_clip_path(RGN_COPY));
    r.push(full_rect());
    let pc = path_clips(&parse(r));
    assert!(!pc[0][0].even_odd);
}

#[test]
fn selectclippath_and_keeps_the_rect_clip_and_stacks_shapes() {
    let mut r = vec![intersect(10, 10, 90, 40)];
    r.extend(triangle_path());
    r.push(select_clip_path(RGN_AND));
    r.extend(right_half_path());
    r.push(select_clip_path(RGN_AND));
    r.push(full_rect());
    let items = parse(r);
    assert_eq!(path_clips(&items)[0].len(), 2, "{items:?}");
    let rc = rect_clips(&items)[0].clone().expect("the rect clip stays");
    assert_eq!(rc.len(), 1);
    let [x, y, w, h] = rc[0];
    assert!((x - 0.1).abs() < 0.02 && (y - 0.2).abs() < 0.02 && (w - 0.8).abs() < 0.02 && (h - 0.6).abs() < 0.04, "{rc:?}");
}

#[test]
fn restoredc_and_region_reset_drop_the_clip_path() {
    let mut r = vec![rec(33, &[])];
    r.extend(triangle_path());
    r.push(select_clip_path(RGN_COPY));
    r.push(full_rect());
    r.push(rec(34, &(-1i32).to_le_bytes()));
    r.push(full_rect());
    r.extend(triangle_path());
    r.push(select_clip_path(RGN_COPY));
    r.push(full_rect());
    r.push(reset_rgn());
    r.push(full_rect());
    let pc = path_clips(&parse(r));
    assert_eq!(pc.iter().map(Vec::len).collect::<Vec<_>>(), vec![1, 0, 1, 0]);
}

#[test]
fn bezier_clip_paths_are_flattened() {
    // A curve from (0,25) through controls (0,0) (100,0) to (100,25), then back along the bottom.
    let r = vec![
        begin_path(),
        move_to(0, 25),
        poly16(88, &[[0, 0], [100, 0], [100, 25]]),
        poly16(89, &[[100, 50], [0, 50]]),
        close_figure(),
        end_path(),
        select_clip_path(RGN_COPY),
        full_rect(),
    ];
    let pc = path_clips(&parse(r));
    let pts = &pc[0][0].subpaths[0];
    assert!(pts.len() > 8, "the curve is flattened into many points: {pts:?}");
    // The curve's midpoint is at y = 25 - 0.75 * 25 = 6.25 px -> 0.125.
    assert!(pts.iter().any(|p| near(*p, [0.5, 0.125])), "{pts:?}");
}

#[test]
fn empty_path_selection_is_ignored() {
    let r = vec![begin_path(), end_path(), select_clip_path(RGN_COPY), full_rect()];
    let items = parse(r);
    assert!(path_clips(&items)[0].is_empty(), "{items:?}");
}

#[test]
fn rasterize_paints_only_inside_the_clip_path() {
    let mut r = triangle_path();
    r.push(select_clip_path(RGN_COPY));
    r.extend(red_fill());
    let d = parse_emf(&emf(&r)).expect("an EMF parses");
    let px = rasterize(&d, 100, 50).expect("rasterizes");
    let at = |x: usize, y: usize| &px[(y * 100 + x) * 4..(y * 100 + x) * 4 + 4];
    // Inside the triangle (upper-left): red and opaque.
    assert_eq!(at(10, 10)[..3], [255, 0, 0], "{:?}", at(10, 10));
    assert_eq!(at(10, 10)[3], 255);
    // Outside (lower-right): untouched (transparent).
    assert_eq!(at(90, 45)[3], 0, "{:?}", at(90, 45));
    assert_eq!(at(60, 40)[3], 0, "{:?}", at(60, 40));
}

#[test]
fn rasterize_intersects_stacked_shapes() {
    let mut r = triangle_path();
    r.push(select_clip_path(RGN_COPY));
    r.extend(right_half_path());
    r.push(select_clip_path(RGN_AND));
    r.extend(red_fill());
    let d = parse_emf(&emf(&r)).expect("an EMF parses");
    let px = rasterize(&d, 100, 50).expect("rasterizes");
    let alpha = |x: usize, y: usize| px[(y * 100 + x) * 4 + 3];
    // In both the triangle and the right half: (55, 5).
    assert_eq!(alpha(55, 5), 255);
    // Triangle only (10, 10) and right half only (90, 45): clipped away.
    assert_eq!(alpha(10, 10), 0);
    assert_eq!(alpha(90, 45), 0);
}
