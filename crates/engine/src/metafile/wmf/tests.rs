//! Unit tests of the WMF player. Unless a test says otherwise the window is origin (0, 0),
//! extent 1000 x 500 logical units.

use super::super::Item;
use super::*;

fn i16s(v: &[i16]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}
fn rec(func: u16, params: &[u8]) -> Vec<u8> {
    [&(((6 + params.len()) / 2) as u32).to_le_bytes()[..], &func.to_le_bytes(), params].concat()
}
fn wmf(records: &[Vec<u8>]) -> Vec<u8> {
    let mut head = i16s(&[1, 9, 0x0300]);
    head.extend(0u32.to_le_bytes());
    head.extend(i16s(&[4]));
    head.extend(0u32.to_le_bytes());
    head.extend(i16s(&[0]));
    [head, records.concat(), rec(0, &[])].concat()
}
fn window() -> Vec<Vec<u8>> {
    vec![rec(0x020B, &i16s(&[0, 0])), rec(0x020C, &i16s(&[500, 1000]))]
}
fn brush(style: u16, rgb: [u8; 3]) -> Vec<u8> {
    rec(0x02FC, &[&style.to_le_bytes()[..], &[rgb[0], rgb[1], rgb[2], 0], &[0, 0]].concat())
}
fn null_pen() -> Vec<u8> {
    rec(0x02FA, &[&i16s(&[5, 0, 0])[..], &[0, 0, 0, 0]].concat())
}
fn select(i: u16) -> Vec<u8> {
    rec(0x012D, &i.to_le_bytes())
}
/// Solid red brush (0), null pen (1), both selected.
fn red() -> Vec<Vec<u8>> {
    vec![brush(0, [255, 0, 0]), select(0), null_pen(), select(1)]
}
fn font(height: i16, charset: u8) -> Vec<u8> {
    let mut p = i16s(&[height, 0, 0, 0, 400]);
    p.extend([0, 0, 0, charset, 0, 0, 0, 0]);
    let mut name = b"Arial".to_vec();
    name.resize(32, 0);
    p.extend(name);
    rec(0x02FB, &p)
}
fn transparent_baseline() -> Vec<Vec<u8>> {
    vec![rec(0x0102, &1u16.to_le_bytes()), rec(0x012E, &24u16.to_le_bytes())]
}
fn draw(records: Vec<Vec<u8>>) -> Vec<Item> {
    parse_wmf(&wmf(&records)).unwrap().items
}
type PathView = (Vec<Vec<[f32; 2]>>, Option<[u8; 3]>, Option<([u8; 3], f32)>, bool);
fn paths(items: &[Item]) -> Vec<PathView> {
    items
        .iter()
        .filter_map(|i| match i {
            Item::Path { subpaths, fill, stroke, even_odd, .. } => Some((subpaths.clone(), *fill, *stroke, *even_odd)),
            _ => None,
        })
        .collect()
}
fn texts(items: &[Item]) -> Vec<([f32; 2], f32, String)> {
    items
        .iter()
        .filter_map(|i| match i {
            Item::Text { origin, size, text, .. } => Some((*origin, *size, text.clone())),
            _ => None,
        })
        .collect()
}
fn bbox(sub: &[Vec<[f32; 2]>]) -> [f32; 4] {
    sub.iter().flatten().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])])
}
fn near(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 0.01)
}

#[test]
fn polypolygon_figures_and_winding_mode() {
    let mut r = window();
    r.extend(red());
    r.push(rec(0x0106, &2u16.to_le_bytes())); // WINDING
    let mut p = i16s(&[2, 3, 4]);
    p.extend(i16s(&[0, 0, 100, 0, 100, 100]));
    p.extend(i16s(&[500, 250, 1000, 250, 1000, 500, 500, 500]));
    r.push(rec(0x0538, &p));
    let got = paths(&draw(r));
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].0.len(), 2);
    assert_eq!(got[0].0[0].len(), 3);
    assert!(!got[0].3, "WINDING fills nonzero");
    assert!(near(&bbox(&got[0].0[1..]), &[0.5, 0.5, 1.0, 1.0]), "{:?}", bbox(&got[0].0[1..]));
}

#[test]
fn polypolygon_counts_past_the_record_draw_nothing() {
    let mut r = window();
    r.extend(red());
    r.push(rec(0x0538, &i16s(&[1, 400, 0, 0, 10, 10])));
    r.push(rec(0x0538, &i16s(&[-1])));
    assert!(paths(&draw(r)).is_empty());
}

#[test]
fn restoredc_minus_one_restores_the_window_and_brush() {
    let mut r = window();
    r.extend(red());
    r.push(rec(0x001E, &[]));
    r.push(rec(0x020B, &i16s(&[100, 100])));
    r.push(rec(0x020C, &i16s(&[50, 50])));
    r.push(brush(0, [0, 0, 255]));
    r.push(select(2));
    r.push(rec(0x0127, &i16s(&[-1])));
    r.push(rec(0x041B, &i16s(&[500, 1000, 250, 500])));
    let got = paths(&draw(r));
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].1, Some([255, 0, 0]));
    assert!(near(&bbox(&got[0].0), &[0.5, 0.5, 1.0, 1.0]), "{:?}", bbox(&got[0].0));
}

#[test]
fn bare_dibbitblt_patcopy_fills_with_the_brush() {
    let mut r = window();
    r.extend(red());
    // RasterOperation PATCOPY, YSrc, XSrc, Reserved, Height, Width, YDest, XDest (12 words).
    let p = [&0x00F0_0021u32.to_le_bytes()[..], &i16s(&[0, 0, 0, 250, 500, 250, 500])].concat();
    let record = rec(0x0940, &p);
    assert_eq!(record.len(), 24);
    r.push(record);
    // An unknown raster operation without a bitmap draws nothing.
    r.push(rec(0x0940, &[&0x0055_0009u32.to_le_bytes()[..], &i16s(&[0, 0, 0, 250, 500, 0, 0])].concat()));
    let got = paths(&draw(r));
    assert_eq!(got.len(), 1);
    assert_eq!((got[0].1, got[0].2), (Some([255, 0, 0]), None));
    assert!(near(&bbox(&got[0].0), &[0.5, 0.5, 1.0, 1.0]), "{:?}", bbox(&got[0].0));
}

#[test]
fn bare_dibstretchblt_whiteness_fills_white() {
    let mut r = window();
    let p = [&0x00FF_0062u32.to_le_bytes()[..], &i16s(&[0, 0, 0, 0, 0, 500, 1000, 0, 0])].concat();
    r.push(rec(0x0B41, &p));
    let got = paths(&draw(r));
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].1, Some([255, 255, 255]));
    assert!(near(&bbox(&got[0].0), &[0.0, 0.0, 1.0, 1.0]));
}

#[test]
fn textout_draws_ansi_text_and_ascii_in_other_charsets() {
    let mut r = window();
    r.push(font(-50, 0));
    r.push(select(0));
    r.extend(transparent_baseline());
    r.push(rec(0x0521, &[&i16s(&[4])[..], b"A\x80\x01b", &i16s(&[100, 250])].concat()));
    r.push(font(-50, 128)); // SHIFTJIS: ASCII bytes still draw
    r.push(select(1));
    r.push(rec(0x0521, &[&i16s(&[2])[..], b"zz", &i16s(&[100, 250])].concat()));
    let items = draw(r);
    let t = texts(&items);
    assert_eq!(t.len(), 2, "{t:?}");
    assert_eq!(t[1].2, "zz");
    assert_eq!(t[0].2, "A\u{20AC}b", "Windows-1252, control characters dropped");
    assert!(near(&t[0].0, &[0.25, 0.2]), "{:?}", t[0].0);
    assert!((t[0].1 - 0.1).abs() < 0.001);
    assert!(paths(&items).is_empty(), "transparent background");
}

#[test]
fn exttextout_without_rectangle_or_dx() {
    let mut r = window();
    r.extend(transparent_baseline());
    r.push(rec(0x0A32, &[&i16s(&[50, 10, 3, 0])[..], b"abc\0"].concat()));
    let t = texts(&draw(r));
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].2, "abc");
    assert!(near(&t[0].0, &[0.01, 0.1]), "{:?}", t[0].0);
    assert!((t[0].1 - 12.0 / 500.0).abs() < 0.001, "default font: 12 logical units");
}

#[test]
fn exttextout_dx_sets_the_advance_for_right_alignment() {
    let mut r = window();
    r.push(rec(0x0102, &1u16.to_le_bytes()));
    r.push(rec(0x012E, &(24u16 | 2).to_le_bytes())); // TA_BASELINE | TA_RIGHT
    let mut p = i16s(&[250, 500, 2, 0]);
    p.extend(b"ab");
    p.extend(i16s(&[100, 100]));
    r.push(rec(0x0A32, &p));
    let t = texts(&draw(r));
    assert_eq!(t.len(), 1);
    assert!(near(&t[0].0, &[0.3, 0.5]), "the run ends at x 500 after 200 units: {:?}", t[0].0);
}

#[test]
fn exttextout_opaque_rectangle_fills_the_background() {
    let mut r = window();
    r.push(rec(0x0201, &[0, 255, 0, 0])); // SETBKCOLOR green
    r.extend(transparent_baseline());
    let mut p = i16s(&[250, 500, 1, 2]); // ETO_OPAQUE
    p.extend(i16s(&[0, 0, 500, 250]));
    p.extend(b"x\0");
    r.push(rec(0x0A32, &p));
    let items = draw(r);
    let fills = paths(&items);
    assert_eq!(fills.len(), 1);
    assert_eq!(fills[0].1, Some([0, 255, 0]));
    assert!(near(&bbox(&fills[0].0), &[0.0, 0.0, 0.5, 0.5]));
    assert_eq!(texts(&items).len(), 1);
}

#[test]
fn truncated_record_ends_the_picture() {
    let mut r = window();
    r.extend(red());
    r.push(rec(0x041B, &i16s(&[250, 500, 0, 0])));
    let mut bytes = wmf(&r);
    bytes.truncate(bytes.len() - 6);
    // A RecordSize under 3 words ends it too; nothing after it draws.
    bytes.extend(rec(0x041B, &i16s(&[500, 1000, 0, 0])).iter().enumerate().map(|(i, b)| if i == 0 { 2 } else { *b }));
    bytes.extend(rec(0x041B, &i16s(&[500, 1000, 0, 0])));
    assert_eq!(paths(&parse_wmf(&bytes).unwrap().items).len(), 1);
    let mut cut = wmf(&r);
    cut.truncate(cut.len() - 6);
    cut.extend(&rec(0x041B, &i16s(&[500, 1000, 0, 0]))[..10]);
    assert_eq!(paths(&parse_wmf(&cut).unwrap().items).len(), 1);
}

#[test]
fn bare_wmf_without_a_window_is_framed_by_its_drawing() {
    let mut r = red();
    r.push(rec(0x041B, &i16s(&[300, 400, 100, 200]))); // (200, 100) - (400, 300)
    r.push(rec(0x041B, &i16s(&[200, 300, 100, 200]))); // the top-left quarter
    let got = paths(&draw(r));
    assert_eq!(got.len(), 2);
    assert!(near(&bbox(&got[0].0), &[0.0, 0.0, 1.0, 1.0]), "{:?}", bbox(&got[0].0));
    assert!(near(&bbox(&got[1].0), &[0.0, 0.0, 0.5, 0.5]), "{:?}", bbox(&got[1].0));
}

#[test]
fn hostile_headers_and_records_do_not_crash() {
    assert!(parse_wmf(&[0xD7, 0xCD, 0xC6, 0x9A]).is_none());
    assert!(!is_wmf(&[1, 0, 9, 0]));
    let mut r = window();
    r.push(rec(0x020C, &i16s(&[0, 0]))); // a zero extent is ignored
    r.push(rec(0x0F43, &[0xFF; 30]));
    r.push(rec(0x0B41, &[0x20, 0, 0xCC, 0, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0x7F]));
    r.push(rec(0x0A32, &i16s(&[0, 0, i16::MAX, 6])));
    r.push(rec(0x0521, &i16s(&[-5])));
    r.push(rec(0x02FB, &i16s(&[1])));
    for _ in 0..10 {
        r.push(rec(0x0127, &i16s(&[i16::MIN])));
    }
    r.push(rec(0x041B, &i16s(&[500, 1000, 0, 0])));
    let got = paths(&draw(r));
    assert_eq!(got.len(), 1);
    assert!(near(&bbox(&got[0].0), &[0.0, 0.0, 1.0, 1.0]));
}

/// One META_EXTTEXTOUT (no rectangle, no Dx) of `bytes` at (10, 50) in a font of `charset`.
fn text_in_charset(charset: u8, bytes: &[u8]) -> Vec<String> {
    let mut r = window();
    r.push(font(-48, charset));
    r.push(select(0));
    r.extend(transparent_baseline());
    let mut s = bytes.to_vec();
    if s.len() % 2 == 1 {
        s.push(0);
    }
    r.push(rec(0x0A32, &[&i16s(&[50, 10, bytes.len() as i16, 0])[..], &s].concat()));
    texts(&draw(r)).into_iter().map(|t| t.2).collect()
}

#[test]
fn exttextout_ascii_caption_in_a_shiftjis_font_draws() {
    assert_eq!(text_in_charset(128, b"This is wmf file test...."), vec!["This is wmf file test....".to_string()]);
}

#[test]
fn double_byte_charsets_keep_ascii_and_drop_double_byte_characters() {
    // GB2312, CHINESEBIG5, HANGUL: a lead byte 0x81..=0xFE and the byte after it are one character, dropped.
    assert_eq!(text_in_charset(134, b"A\xB0\xA1B"), vec!["AB".to_string()]);
    assert_eq!(text_in_charset(136, b"\xA4\x40x1"), vec!["x1".to_string()]);
    assert_eq!(text_in_charset(129, b"k\xB0\xA1\xB0\xA2z"), vec!["kz".to_string()]);
    // A trail byte below 0x80 still belongs to its lead byte; a lone lead byte at the end is dropped.
    assert_eq!(text_in_charset(128, b"a\x82\x41b\x83"), vec!["ab".to_string()]);
}

#[test]
fn single_byte_charsets_decode_in_their_code_page() {
    // RUSSIAN = Windows-1251, GREEK = 1253, EASTEUROPE = 1250, ANSI unchanged (1252).
    assert_eq!(text_in_charset(204, b"\xCF\xF0\xE8"), vec!["\u{41F}\u{440}\u{438}".to_string()]);
    assert_eq!(text_in_charset(161, b"\xC1\xE2"), vec!["\u{391}\u{3B2}".to_string()]);
    assert_eq!(text_in_charset(238, b"\x8A"), vec!["\u{160}".to_string()]);
    assert_eq!(text_in_charset(0, b"\x8A"), vec!["\u{160}".to_string()]);
    assert_eq!(text_in_charset(0, b"\xE8"), vec!["\u{E8}".to_string()]);
}

#[test]
fn charsets_without_a_table_keep_ascii_only() {
    // HEBREW (177) and THAI (222) have no table here: high bytes are dropped, ASCII stays.
    assert_eq!(text_in_charset(177, b"a\xE0b"), vec!["ab".to_string()]);
    assert_eq!(text_in_charset(222, b"\xA1\xA2ok"), vec!["ok".to_string()]);
}

/// META_STRETCHDIB of a 2 x 1 24-bpp DIB (RGB pixels `px`) over the whole window with `rop`.
fn stretch_dib(rop: u32, px: [[u8; 3]; 2]) -> Vec<u8> {
    let mut p = rop.to_le_bytes().to_vec();
    p.extend(i16s(&[0, 1, 2, 0, 0, 500, 1000, 0, 0]));
    p.extend([40u32.to_le_bytes(), 2u32.to_le_bytes(), 1u32.to_le_bytes()].concat());
    p.extend(i16s(&[1, 24]));
    p.extend([0u8; 24]);
    p.extend([px[0][2], px[0][1], px[0][0], px[1][2], px[1][1], px[1][0], 0, 0]);
    rec(0x0F43, &p)
}

#[test]
fn stretchdib_mask_pair_is_one_image_with_transparency_drawn_before_later_shapes() {
    let mut r = window();
    r.push(stretch_dib(0x0088_00C6, [[0, 0, 0], [255, 255, 255]]));
    r.push(stretch_dib(0x00EE_0086, [[0, 0, 255], [0, 0, 0]]));
    r.extend(red());
    r.push(rec(0x041B, &i16s(&[100, 100, 0, 0])));
    let items = draw(r);
    assert_eq!(items.len(), 2, "{items:?}");
    let Some(Item::Image { rect, rgba, size }) = items.first() else { panic!("{items:?}") };
    assert_eq!(*size, [2, 1]);
    assert!(near(rect, &[0.0, 0.0, 1.0, 1.0]), "{rect:?}");
    assert_eq!(&rgba[..4], &[0, 0, 255, 255], "blue inside the mask");
    assert_eq!(rgba[7], 0, "transparent outside the mask");
    assert!(matches!(items.get(1), Some(Item::Path { .. })), "the rectangle stays after the image");
    // A raster operation without a per-channel rule (MERGECOPY uses the brush) is not drawn.
    let mut r = window();
    r.push(stretch_dib(0x00C0_00CA, [[0, 0, 0], [255, 255, 255]]));
    assert!(draw(r).is_empty());
}
