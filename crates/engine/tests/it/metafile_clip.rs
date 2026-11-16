//! EMF and WMF clipping records ([MS-EMF] 2.3.2, [MS-WMF] 2.3.5) clip the items drawn after them:
//! the interpreter emits `Item::Clip` (a union of picture-relative [x, y, w, h] rectangles, or
//! `None` for no clip) before a drawing item whenever the clip changes.
//!
//! EMF: frame (0, 0)-(1000, 500) in 0.01 mm on a 1000 x 1000 pixel, 100 x 100 mm device, so with
//! the default mapping one logical unit = one device pixel and the frame is 100 x 50 pixels.
//! WMF: window origin (0, 0), extent 1000 x 500 logical units.

use gridcraft_engine::metafile::{Item, parse_emf, parse_wmf};

// ---------- EMF builders ----------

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

/// EMR_RECTANGLE over the whole frame (default white brush, black pen).
fn full_rect() -> Vec<u8> {
    rec(43, &i32s(&[0, 0, 100, 50]))
}

fn intersect(l: i32, t: i32, r: i32, b: i32) -> Vec<u8> {
    rec(30, &i32s(&[l, t, r, b]))
}

fn exclude(l: i32, t: i32, r: i32, b: i32) -> Vec<u8> {
    rec(29, &i32s(&[l, t, r, b]))
}

/// EMR_EXTSELECTCLIPRGN with `mode` and rectangles in device pixels (empty = no region data).
fn select_rgn(mode: u32, rects: &[[i32; 4]]) -> Vec<u8> {
    if rects.is_empty() {
        return rec(75, &[0u32.to_le_bytes(), mode.to_le_bytes()].concat());
    }
    let n = rects.len() as u32;
    let (mut l, mut t, mut r, mut b) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for q in rects {
        l = l.min(q[0]);
        t = t.min(q[1]);
        r = r.max(q[2]);
        b = b.max(q[3]);
    }
    let mut data = Vec::new();
    data.extend(32u32.to_le_bytes());
    data.extend(1u32.to_le_bytes());
    data.extend(n.to_le_bytes());
    data.extend((16 * n).to_le_bytes());
    data.extend(i32s(&[l, t, r, b]));
    for q in rects {
        data.extend(i32s(q));
    }
    rec(75, &[&(data.len() as u32).to_le_bytes()[..], &mode.to_le_bytes(), &data].concat())
}

const RGN_AND: u32 = 1;
const RGN_COPY: u32 = 5;

// ---------- inspection ----------

/// The clip in force for each drawing item, in order: `None` = unclipped.
fn clips(items: &[Item]) -> Vec<Option<Vec<[f32; 4]>>> {
    let mut cur: Option<Vec<[f32; 4]>> = None;
    let mut out = Vec::new();
    for it in items {
        match it {
            Item::Clip(c) => cur = c.clone(),
            _ => out.push(cur.clone()),
        }
    }
    out
}

/// Is the picture-relative point `p` inside the clip? (`None` = everything is inside.)
fn inside(clip: &Option<Vec<[f32; 4]>>, p: [f32; 2]) -> bool {
    match clip {
        None => true,
        Some(rects) => rects.iter().any(|r| p[0] >= r[0] && p[0] <= r[0] + r[2] && p[1] >= r[1] && p[1] <= r[1] + r[3]),
    }
}

fn assert_in(clip: &Option<Vec<[f32; 4]>>, pts: &[[f32; 2]]) {
    for p in pts {
        assert!(inside(clip, *p), "{p:?} should be inside the clip {clip:?}");
    }
}

fn assert_out(clip: &Option<Vec<[f32; 4]>>, pts: &[[f32; 2]]) {
    for p in pts {
        assert!(!inside(clip, *p), "{p:?} should be clipped away by {clip:?}");
    }
}

/// Unclipped: `None`, or a region holding every corner region and the centre of the picture.
fn assert_unclipped(clip: &Option<Vec<[f32; 4]>>) {
    assert_in(clip, &[[0.02, 0.02], [0.98, 0.02], [0.02, 0.98], [0.98, 0.98], [0.5, 0.5]]);
}

// ---------- EMF ----------

#[test]
fn emf_without_clip_records_emits_no_clip_items() {
    let d = parse_emf(&emf(&[full_rect()])).expect("an EMF parses");
    assert!(!d.items.iter().any(|i| matches!(i, Item::Clip(_))), "{:?}", d.items);
}

#[test]
fn emf_intersectcliprect_clips_later_drawing_to_the_rectangle() {
    // Pixels (10,10)-(50,30) of the 100 x 50 frame = (0.1, 0.2)-(0.5, 0.6).
    let d = parse_emf(&emf(&[intersect(10, 10, 50, 30), full_rect()])).expect("an EMF parses");
    let c = clips(&d.items);
    assert_eq!(c.len(), 1, "{:?}", d.items);
    assert_in(&c[0], &[[0.3, 0.4], [0.12, 0.22], [0.48, 0.58]]);
    assert_out(&c[0], &[[0.05, 0.1], [0.7, 0.4], [0.3, 0.8], [0.3, 0.1]]);
}

#[test]
fn emf_two_intersects_leave_their_overlap() {
    // (10,10)-(50,30) ∩ (30,0)-(100,50) = (30,10)-(50,30) = (0.3, 0.2)-(0.5, 0.6).
    let d = parse_emf(&emf(&[intersect(10, 10, 50, 30), intersect(30, 0, 100, 50), full_rect()])).expect("an EMF parses");
    let c = clips(&d.items);
    assert_in(&c[0], &[[0.4, 0.4]]);
    assert_out(&c[0], &[[0.2, 0.4], [0.6, 0.4], [0.4, 0.1]]);
}

#[test]
fn emf_excludecliprect_cuts_a_hole() {
    let d = parse_emf(&emf(&[exclude(10, 10, 50, 30), full_rect()])).expect("an EMF parses");
    let c = clips(&d.items);
    assert_out(&c[0], &[[0.3, 0.4]]);
    assert_in(&c[0], &[[0.05, 0.1], [0.7, 0.4], [0.3, 0.8], [0.95, 0.95]]);
}

#[test]
fn emf_restoredc_brings_back_the_saved_clip() {
    // SAVEDC; clip; draw; RESTOREDC(-1); draw: the second rectangle is unclipped again.
    let d = parse_emf(&emf(&[rec(33, &[]), intersect(10, 10, 50, 30), full_rect(), rec(34, &i32s(&[-1])), full_rect()])).expect("an EMF parses");
    let c = clips(&d.items);
    assert_eq!(c.len(), 2, "{:?}", d.items);
    assert_out(&c[0], &[[0.7, 0.4]]);
    assert_unclipped(&c[1]);
}

#[test]
fn emf_extselectcliprgn_copy_sets_a_multi_rectangle_region_and_empty_copy_resets_it() {
    // Device pixels (0,0)-(20,50) and (80,0)-(100,50): two bands at x 0..0.2 and 0.8..1.
    let d = parse_emf(&emf(&[select_rgn(RGN_COPY, &[[0, 0, 20, 50], [80, 0, 100, 50]]), full_rect(), select_rgn(RGN_COPY, &[]), full_rect()]))
        .expect("an EMF parses");
    let c = clips(&d.items);
    assert_eq!(c.len(), 2, "{:?}", d.items);
    assert_in(&c[0], &[[0.1, 0.5], [0.9, 0.5]]);
    assert_out(&c[0], &[[0.5, 0.5], [0.3, 0.2]]);
    assert_unclipped(&c[1]);
}

#[test]
fn emf_extselectcliprgn_and_intersects_with_the_current_clip() {
    let d = parse_emf(&emf(&[intersect(10, 10, 50, 30), select_rgn(RGN_AND, &[[30, 0, 100, 50]]), full_rect()])).expect("an EMF parses");
    let c = clips(&d.items);
    assert_in(&c[0], &[[0.4, 0.4]]);
    assert_out(&c[0], &[[0.2, 0.4], [0.6, 0.4]]);
}

#[test]
fn emf_logical_clip_rects_follow_the_mapping_but_regions_are_device_pixels() {
    // MM_ANISOTROPIC, window 200 x 200 logical onto the 100 x 50 pixel viewport.
    let mapping = [rec(17, &i32s(&[8])), rec(9, &i32s(&[200, 200])), rec(11, &i32s(&[100, 50]))];
    // Logical (0,0)-(100,100) -> pixels (0,0)-(50,25) -> (0,0)-(0.5,0.5).
    let mut recs: Vec<Vec<u8>> = mapping.to_vec();
    recs.push(intersect(0, 0, 100, 100));
    recs.push(rec(43, &i32s(&[0, 0, 200, 200])));
    let d = parse_emf(&emf(&recs)).expect("an EMF parses");
    let c = clips(&d.items);
    assert_in(&c[0], &[[0.25, 0.25], [0.45, 0.45]]);
    assert_out(&c[0], &[[0.75, 0.25], [0.25, 0.75]]);
    // A region in device pixels (0,0)-(20,50) ignores the window: x 0..0.2, y 0..1.
    let mut recs: Vec<Vec<u8>> = mapping.to_vec();
    recs.push(select_rgn(RGN_COPY, &[[0, 0, 20, 50]]));
    recs.push(rec(43, &i32s(&[0, 0, 200, 200])));
    let d = parse_emf(&emf(&recs)).expect("an EMF parses");
    let c = clips(&d.items);
    assert_in(&c[0], &[[0.15, 0.8], [0.05, 0.1]]);
    assert_out(&c[0], &[[0.3, 0.5]]);
}

// ---------- WMF ----------

fn i16s(v: &[i16]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn wrec(func: u16, params: &[u8]) -> Vec<u8> {
    [&(((6 + params.len()) / 2) as u32).to_le_bytes()[..], &func.to_le_bytes(), params].concat()
}

fn wmf(records: &[Vec<u8>]) -> Vec<u8> {
    let mut all = vec![wrec(0x020B, &i16s(&[0, 0])), wrec(0x020C, &i16s(&[500, 1000]))];
    all.extend_from_slice(records);
    let body: Vec<u8> = all.concat();
    let eof = wrec(0x0000, &[]);
    let words = (18 + body.len() + eof.len()) / 2;
    let mut head = Vec::new();
    head.extend(1u16.to_le_bytes());
    head.extend(9u16.to_le_bytes());
    head.extend(0x0300u16.to_le_bytes());
    head.extend((words as u32).to_le_bytes());
    head.extend(8u16.to_le_bytes());
    head.extend(64u32.to_le_bytes());
    head.extend(0u16.to_le_bytes());
    [head, body, eof].concat()
}

fn wmf_full_rect() -> Vec<u8> {
    wrec(0x041B, &i16s(&[500, 1000, 0, 0]))
}

#[test]
fn wmf_intersectcliprect_maps_through_the_window() {
    // Params are Bottom, Right, Top, Left: logical (100,100)-(500,300) = (0.1, 0.2)-(0.5, 0.6).
    let d = parse_wmf(&wmf(&[wrec(0x0416, &i16s(&[300, 500, 100, 100])), wmf_full_rect()])).expect("a WMF parses");
    let c = clips(&d.items);
    assert_eq!(c.len(), 1, "{:?}", d.items);
    assert_in(&c[0], &[[0.3, 0.4]]);
    assert_out(&c[0], &[[0.05, 0.1], [0.7, 0.4], [0.3, 0.8]]);
}

#[test]
fn wmf_excludecliprect_and_restoredc() {
    // SaveDC; ExcludeClipRect (100,100)-(500,300); draw; RestoreDC(-1); draw.
    let d = parse_wmf(&wmf(&[
        wrec(0x001E, &[]),
        wrec(0x0415, &i16s(&[300, 500, 100, 100])),
        wmf_full_rect(),
        wrec(0x0127, &i16s(&[-1])),
        wmf_full_rect(),
    ]))
    .expect("a WMF parses");
    let c = clips(&d.items);
    assert_eq!(c.len(), 2, "{:?}", d.items);
    assert_out(&c[0], &[[0.3, 0.4]]);
    assert_in(&c[0], &[[0.05, 0.1], [0.7, 0.4]]);
    assert_unclipped(&c[1]);
}
