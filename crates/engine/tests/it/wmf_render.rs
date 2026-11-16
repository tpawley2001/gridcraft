//! WMF pictures ([MS-WMF]) are interpreted for print like EMF ones: shapes become paths in
//! picture-relative coordinates (0..1 across the window or placeable bounding box), bitmaps
//! become RGBA images, text runs become `Item::Text`.
//!
//! Unless a test says otherwise the window is origin (0, 0), extent 1000 x 500 logical units.

use gridcraft_engine::metafile::{Item, is_wmf, parse_wmf};

fn i16s(v: &[i16]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

/// One record: RecordSize (u32, in 16-bit words, header included), RecordFunction (u16), params.
fn rec(func: u16, params: &[u8]) -> Vec<u8> {
    assert!(params.len().is_multiple_of(2));
    [&(((6 + params.len()) / 2) as u32).to_le_bytes()[..], &func.to_le_bytes(), params].concat()
}

/// META_HEADER + records + META_EOF.
fn wmf(records: &[Vec<u8>]) -> Vec<u8> {
    let body: Vec<u8> = records.concat();
    let eof = rec(0x0000, &[]);
    let words = (18 + body.len() + eof.len()) / 2;
    let mut head = Vec::new();
    head.extend(1u16.to_le_bytes()); // Type: memory
    head.extend(9u16.to_le_bytes()); // HeaderSize (words)
    head.extend(0x0300u16.to_le_bytes()); // Version
    head.extend((words as u32).to_le_bytes()); // Size (words)
    head.extend(8u16.to_le_bytes()); // NumberOfObjects
    head.extend(64u32.to_le_bytes()); // MaxRecord
    head.extend(0u16.to_le_bytes()); // NumberOfMembers
    [head, body, eof].concat()
}

/// A 22-byte placeable header (bounding box in logical units) in front of `wmf(records)`.
fn placeable(bbox: [i16; 4], records: &[Vec<u8>]) -> Vec<u8> {
    let mut h = Vec::new();
    h.extend(0x9AC6_CDD7u32.to_le_bytes());
    h.extend(0u16.to_le_bytes()); // HWmf
    h.extend(i16s(&bbox)); // Left, Top, Right, Bottom
    h.extend(1440u16.to_le_bytes()); // Inch
    h.extend(0u32.to_le_bytes()); // Reserved
    let sum = h.chunks(2).fold(0u16, |a, w| a ^ u16::from_le_bytes([w[0], w[1]]));
    h.extend(sum.to_le_bytes());
    [h, wmf(records)].concat()
}

fn window(ext_x: i16, ext_y: i16) -> Vec<Vec<u8>> {
    // SETWINDOWORG / SETWINDOWEXT store Y before X.
    vec![rec(0x020B, &i16s(&[0, 0])), rec(0x020C, &i16s(&[ext_y, ext_x]))]
}

/// CREATEBRUSHINDIRECT: style 0 solid / 1 null, COLORREF bytes R, G, B, 0.
fn brush(style: u16, rgb: [u8; 3]) -> Vec<u8> {
    rec(0x02FC, &[&style.to_le_bytes()[..], &[rgb[0], rgb[1], rgb[2], 0], &0u16.to_le_bytes()].concat())
}

/// CREATEPENINDIRECT: style (5 = PS_NULL), width, COLORREF.
fn pen(style: u16, width: i16, rgb: [u8; 3]) -> Vec<u8> {
    rec(0x02FA, &[&style.to_le_bytes()[..], &i16s(&[width, 0]), &[rgb[0], rgb[1], rgb[2], 0]].concat())
}

fn select(i: u16) -> Vec<u8> {
    rec(0x012D, &i.to_le_bytes())
}

fn rectangle(left: i16, top: i16, right: i16, bottom: i16) -> Vec<u8> {
    rec(0x041B, &i16s(&[bottom, right, top, left]))
}

/// Solid red brush at index 0, null pen at index 1, both selected.
fn red_no_pen() -> Vec<Vec<u8>> {
    vec![brush(0, [255, 0, 0]), select(0), pen(5, 0, [0, 0, 0]), select(1)]
}

type PathView = (Vec<Vec<[f32; 2]>>, Option<[u8; 3]>, Option<([u8; 3], f32)>, bool);

fn paths(d: &[Item]) -> Vec<PathView> {
    d.iter()
        .filter_map(|i| match i {
            Item::Path { subpaths, fill, stroke, even_odd, .. } => Some((subpaths.clone(), *fill, *stroke, *even_odd)),
            _ => None,
        })
        .collect()
}

fn bbox(sub: &[Vec<[f32; 2]>]) -> [f32; 4] {
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in sub.iter().flatten() {
        x0 = x0.min(p[0]);
        y0 = y0.min(p[1]);
        x1 = x1.max(p[0]);
        y1 = y1.max(p[1]);
    }
    [x0, y0, x1, y1]
}

fn near(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 0.02)
}

fn draw(records: Vec<Vec<u8>>) -> Vec<Item> {
    parse_wmf(&wmf(&records)).expect("parses").items
}

#[test]
fn recognises_wmf_and_rejects_other_bytes() {
    let bare = wmf(&window(1000, 500));
    assert!(is_wmf(&bare));
    assert!(is_wmf(&placeable([0, 0, 1000, 500], &[])));
    assert!(!is_wmf(b"\x89PNG\r\n\x1a\nnot a metafile, just bytes"));
    assert!(!is_wmf(&[]));
    assert!(parse_wmf(b"\x89PNG\r\n\x1a\nnot a metafile, just bytes").is_none());
    assert!(parse_wmf(&[]).is_none());
}

#[test]
fn rectangle_maps_through_the_window() {
    let mut r = window(1000, 500);
    r.extend(red_no_pen());
    r.push(rectangle(0, 0, 500, 250));
    let p = paths(&draw(r));
    assert_eq!(p.len(), 1, "{p:?}");
    assert!(near(&bbox(&p[0].0), &[0.0, 0.0, 0.5, 0.5]), "{:?}", bbox(&p[0].0));
    assert_eq!(p[0].1, Some([255, 0, 0]));
    assert_eq!(p[0].2, None, "a null pen draws no outline");
}

#[test]
fn placeable_bounding_box_frames_a_picture_without_a_window() {
    let mut r = red_no_pen();
    // POLYGON: count, then x, y pairs (x first).
    r.push(rec(0x0324, &i16s(&[3, 1000, 500, 3000, 500, 3000, 1500])));
    let d = parse_wmf(&placeable([1000, 500, 3000, 1500], &r)).expect("parses");
    let p = paths(&d.items);
    assert_eq!(p.len(), 1);
    assert!(near(&bbox(&p[0].0), &[0.0, 0.0, 1.0, 1.0]), "{:?}", bbox(&p[0].0));
}

#[test]
fn negative_window_extent_flips_the_axis() {
    // Origin (0, 500), extent (1000, -500): y = 500 is the top edge, y = 0 the bottom.
    let mut r = vec![rec(0x020B, &i16s(&[500, 0])), rec(0x020C, &i16s(&[-500, 1000]))];
    r.extend(red_no_pen());
    r.push(rectangle(0, 500, 1000, 250));
    let p = paths(&draw(r));
    assert!(near(&bbox(&p[0].0), &[0.0, 0.0, 1.0, 0.5]), "{:?}", bbox(&p[0].0));
}

#[test]
fn new_objects_take_the_lowest_free_index() {
    let mut r = window(1000, 500);
    r.push(brush(0, [255, 0, 0])); // 0
    r.push(brush(0, [0, 255, 0])); // 1
    r.push(pen(5, 0, [0, 0, 0])); // 2
    r.push(select(2));
    r.push(rec(0x01F0, &0u16.to_le_bytes())); // DELETEOBJECT 0
    r.push(brush(0, [0, 0, 255])); // reuses 0
    r.push(select(0));
    r.push(rectangle(0, 0, 100, 100));
    r.push(select(1));
    r.push(rectangle(200, 0, 300, 100));
    let fills: Vec<_> = paths(&draw(r)).into_iter().map(|p| p.1).collect();
    assert_eq!(fills, vec![Some([0, 0, 255]), Some([0, 255, 0])]);
}

#[test]
fn restoredc_restores_the_window() {
    let mut r = window(1000, 500);
    r.extend(red_no_pen());
    r.push(rec(0x001E, &[])); // SAVEDC
    r.push(rec(0x020C, &i16s(&[1000, 2000])));
    r.push(rec(0x0127, &i16s(&[-1]))); // RESTOREDC -1
    r.push(rectangle(0, 0, 500, 250));
    let p = paths(&draw(r));
    assert!(near(&bbox(&p[0].0), &[0.0, 0.0, 0.5, 0.5]), "{:?}", bbox(&p[0].0));
}

#[test]
fn polypolygon_keeps_subpaths_and_alternate_fill() {
    let mut r = window(1000, 500);
    r.extend(red_no_pen());
    let mut params = i16s(&[2, 4, 4]);
    params.extend(i16s(&[0, 0, 500, 0, 500, 500, 0, 500]));
    params.extend(i16s(&[100, 100, 200, 100, 200, 200, 100, 200]));
    r.push(rec(0x0538, &params));
    let p = paths(&draw(r));
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].0.len(), 2, "two subpaths");
    assert!(p[0].3, "ALTERNATE is the default fill mode -> even-odd");
    assert!(near(&bbox(&p[0].0), &[0.0, 0.0, 0.5, 1.0]), "{:?}", bbox(&p[0].0));
}

/// CREATEFONTINDIRECT: height, escapement (tenths of a degree), weight, italic, face (ANSI).
fn font(height: i16, escapement: i16, weight: i16, italic: u8, face: &str) -> Vec<u8> {
    let mut p = i16s(&[height, 0, escapement, escapement, weight]);
    p.extend([italic, 0, 0, 0, 0, 0, 0, 0]);
    let mut name = face.as_bytes().to_vec();
    name.resize(32, 0);
    p.extend(name);
    rec(0x02FB, &p)
}

type TextView = ([f32; 2], f32, f32, String, String, bool, bool, [u8; 3]);

fn texts(d: &[Item]) -> Vec<TextView> {
    d.iter()
        .filter_map(|i| match i {
            Item::Text { origin, size, angle, text, face, bold, italic, color } => {
                Some((*origin, *size, *angle, text.clone(), face.clone(), *bold, *italic, *color))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn exttextout_draws_a_run_at_the_baseline() {
    let mut r = window(1000, 500);
    r.push(font(-100, 0, 700, 0, "Arial"));
    r.push(select(0));
    r.push(rec(0x0209, &[0, 0, 255, 0])); // SETTEXTCOLOR blue
    r.push(rec(0x012E, &24u16.to_le_bytes())); // TA_BASELINE
    // EXTTEXTOUT: Y, X, length, options 0 (no rectangle), string (even length), no Dx.
    r.push(rec(0x0A32, &[&i16s(&[200, 100, 2, 0])[..], b"Hi"].concat()));
    let t = texts(&draw(r));
    assert_eq!(t.len(), 1, "{t:?}");
    let (origin, size, angle, text, face, bold, italic, color) = &t[0];
    assert!(near(origin, &[0.1, 0.4]), "{origin:?}");
    assert!((size - 0.2).abs() < 0.005, "em 100 of a 500-unit-high window: {size}");
    assert!(angle.abs() < 0.01);
    assert_eq!((text.as_str(), face.as_str(), *bold, *italic, *color), ("Hi", "Arial", true, false, [0, 0, 255]));
}

#[test]
fn exttextout_with_rectangle_and_dx_reads_the_string_after_the_rectangle() {
    let mut r = window(1000, 500);
    r.push(font(-50, 0, 400, 1, "Times New Roman"));
    r.push(select(0));
    r.push(rec(0x012E, &24u16.to_le_bytes()));
    // options ETO_CLIPPED (4): an 8-byte rectangle comes before the string; odd length 3 pads to 4; Dx = 3 advances.
    let mut p = i16s(&[100, 0, 3, 4]);
    p.extend(i16s(&[0, 0, 1000, 500]));
    p.extend(b"abc\0");
    p.extend(i16s(&[20, 20, 20]));
    r.push(rec(0x0A32, &p));
    let t = texts(&draw(r));
    assert_eq!(t.len(), 1, "{t:?}");
    assert_eq!(t[0].3, "abc");
    assert!(t[0].6, "italic");
    assert!(near(&t[0].0, &[0.0, 0.2]), "{:?}", t[0].0);
}

#[test]
fn textout_draws_its_string() {
    let mut r = window(1000, 500);
    r.push(font(-100, 0, 400, 0, "Arial"));
    r.push(select(0));
    r.push(rec(0x012E, &24u16.to_le_bytes()));
    // TEXTOUT: length, string (padded), Y, X.
    r.push(rec(0x0521, &[&i16s(&[5])[..], b"Total\0", &i16s(&[250, 500])].concat()));
    let t = texts(&draw(r));
    assert_eq!(t.len(), 1, "{t:?}");
    assert_eq!(t[0].3, "Total");
    assert!(near(&t[0].0, &[0.5, 0.5]), "{:?}", t[0].0);
}

#[test]
fn dibstretchblt_draws_a_bitmap() {
    let mut r = window(1000, 500);
    // BITMAPINFOHEADER: 2 x 1, 24 bpp, bottom-up; one row: blue, green (BGR), padded to 8 bytes.
    let mut dib = Vec::new();
    dib.extend(40u32.to_le_bytes());
    dib.extend(2i32.to_le_bytes());
    dib.extend(1i32.to_le_bytes());
    dib.extend(1u16.to_le_bytes());
    dib.extend(24u16.to_le_bytes());
    dib.extend([0u8; 24]);
    dib.extend([255, 0, 0, 0, 255, 0, 0, 0]);
    // RasterOperation SRCCOPY, SrcHeight, SrcWidth, YSrc, XSrc, DestHeight, DestWidth, YDest, XDest, DIB.
    let p = [&0x00CC_0020u32.to_le_bytes()[..], &i16s(&[1, 2, 0, 0, 250, 500, 0, 0]), &dib].concat();
    r.push(rec(0x0B41, &p));
    let items = draw(r);
    let img: Vec<_> = items
        .iter()
        .filter_map(|i| match i {
            Item::Image { rect, rgba, size } => Some((*rect, rgba.clone(), *size)),
            _ => None,
        })
        .collect();
    assert_eq!(img.len(), 1);
    assert!(near(&img[0].0, &[0.0, 0.0, 0.5, 0.5]), "{:?}", img[0].0);
    assert_eq!(img[0].2, [2, 1]);
    assert_eq!(img[0].1, vec![0, 0, 255, 255, 0, 255, 0, 255]);
}

#[test]
fn a_truncated_record_ends_the_picture_and_keeps_what_was_drawn() {
    let mut r = window(1000, 500);
    r.extend(red_no_pen());
    r.push(rectangle(0, 0, 500, 250));
    let mut bytes = wmf(&r);
    let eof_at = bytes.len() - 6;
    bytes.truncate(eof_at);
    bytes.extend(rec(0x041B, &i16s(&[1, 2, 3, 4]))[..8].to_vec()); // record cut short
    let d = parse_wmf(&bytes).expect("header is fine");
    assert_eq!(paths(&d.items).len(), 1);
}
