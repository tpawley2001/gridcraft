//! `.xls` pictures stored as DIB blips ([MS-ODRAW] 2.2.23: recType 0xF01F, instance 0x7A8 with one
//! UID, 0x7A9 with two) open as PNG pictures for every uncompressed and bit-field bit depth; TIFF
//! (0xF029) and CMYK JPEG (0xF02A) blips open with their bytes unchanged. All survive Save As `.xlsx`.

use gridcraft_model::Workbook;

use crate::{read_xlsx, write_xlsx};

use super::xls_chart_tests::{cat, obj, u16s};
use super::xls_picture_tests::{art, blip, book, drawing_group, fbse, fopt, read};

const FORMAT_WARNING_PART: &str = "use a format that isn't imported";

/// A picture shape (FSP, FOPT with `pib`, anchor, client data) claimed by a picture Obj (`ot` 8).
fn picture(pib: u32) -> Vec<u8> {
    let fsp = art(2, 75, 0xF00A, &cat(&[&1025u32.to_le_bytes(), &0x0A00u32.to_le_bytes()]));
    let anchor = art(0, 0, 0xF010, &u16s(&[0, 1, 256, 2, 0, 3, 0, 6, 128]));
    let data = art(0, 0, 0xF011, &[]);
    let sp = art(0xF, 0, 0xF004, &cat(&[&fsp, &fopt(&[(0x4104, pib)], &[]), &anchor, &data]));
    cat(&[&super::xls_chart_tests::rec(0x00EC, &sp), &obj(8)])
}

fn format_warnings(warnings: &[String]) -> usize {
    warnings.iter().filter(|w| w.contains(FORMAT_WARNING_PART)).count()
}

/// Opens a workbook whose BStore holds `blip` and whose sheet has one picture using it.
fn open_one(blip: Vec<u8>) -> (Workbook, Vec<String>) {
    read(&book(&drawing_group(&[fbse(&blip)]), &picture(1)))
}

fn only_image(wb: &Workbook, warnings: &[String]) -> (Vec<u8>, String) {
    let sheet = &wb.sheets[0];
    assert_eq!(sheet.images.len(), 1, "{warnings:?}");
    assert_eq!(format_warnings(warnings), 0, "{warnings:?}");
    ((*sheet.images[0].data).clone(), sheet.images[0].mime.clone())
}

fn skipped(wb: &Workbook, warnings: &[String]) {
    assert!(wb.sheets[0].images.is_empty(), "{warnings:?}");
    assert_eq!(format_warnings(warnings), 1, "{warnings:?}");
}

/// A 40-byte BITMAPINFOHEADER.
fn info_header(width: i32, height: i32, bit_count: u16, compression: u32, clr_used: u32) -> Vec<u8> {
    let mut h = 40u32.to_le_bytes().to_vec();
    h.extend(width.to_le_bytes());
    h.extend(height.to_le_bytes());
    h.extend(1u16.to_le_bytes());
    h.extend(bit_count.to_le_bytes());
    h.extend(compression.to_le_bytes());
    h.extend([0u8; 12]); // biSizeImage, biXPelsPerMeter, biYPelsPerMeter
    h.extend(clr_used.to_le_bytes());
    h.extend(0u32.to_le_bytes()); // biClrImportant
    h
}

fn dib_blip(dib: &[u8]) -> Vec<u8> {
    blip(0xF01F, 0x7A8, 1, dib)
}

/// The size and top-down RGB pixels of a PNG written as 8-bit RGB (colour type 2) with filter 0 on
/// every row and stored deflate blocks.
fn png_pixels(png: &[u8]) -> (u32, u32, Vec<[u8; 3]>) {
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    let (mut pos, mut idat, mut size) = (8usize, Vec::new(), (0u32, 0u32));
    while pos + 8 <= png.len() {
        let len = u32::from_be_bytes(png[pos..pos + 4].try_into().unwrap()) as usize;
        let ty = &png[pos + 4..pos + 8];
        let body = &png[pos + 8..pos + 8 + len];
        if ty == b"IHDR" {
            size = (u32::from_be_bytes(body[..4].try_into().unwrap()), u32::from_be_bytes(body[4..8].try_into().unwrap()));
            assert_eq!(&body[8..10], &[8, 2], "8-bit RGB");
        } else if ty == b"IDAT" {
            idat.extend_from_slice(body);
        }
        pos += 12 + len;
    }
    // zlib header, then stored blocks: BFINAL/BTYPE byte, LEN, NLEN, data.
    let (mut at, mut raw) = (2usize, Vec::new());
    loop {
        let head = idat[at];
        assert_eq!(head & 0b110, 0, "stored blocks only");
        let len = u16::from_le_bytes([idat[at + 1], idat[at + 2]]) as usize;
        raw.extend_from_slice(&idat[at + 5..at + 5 + len]);
        at += 5 + len;
        if head & 1 == 1 {
            break;
        }
    }
    let (w, h) = (size.0 as usize, size.1 as usize);
    assert_eq!(raw.len(), h * (1 + 3 * w));
    let mut px = Vec::new();
    for row in raw.chunks(1 + 3 * w) {
        assert_eq!(row[0], 0, "filter type 0");
        px.extend(row[1..].chunks(3).map(|c| [c[0], c[1], c[2]]));
    }
    (size.0, size.1, px)
}

fn png_of(blip: Vec<u8>) -> (u32, u32, Vec<[u8; 3]>) {
    let (wb, warnings) = open_one(blip);
    let (data, mime) = only_image(&wb, &warnings);
    assert_eq!(mime, "image/png");
    png_pixels(&data)
}

const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const WHITE: [u8; 3] = [255, 255, 255];
const BLACK: [u8; 3] = [0, 0, 0];

#[test]
fn xls_dib_picture_8_bit_indexed_bottom_up() {
    // Palette (B, G, R, 0): 0 red, 1 green, 2 blue. Stride 4 (3 pixels + 1 pad byte).
    let mut dib = info_header(3, 2, 8, 0, 3);
    dib.extend([0, 0, 255, 0, 0, 255, 0, 0, 255, 0, 0, 0]);
    dib.extend([2, 1, 0, 0xEE]); // bottom row first
    dib.extend([0, 0, 1, 0xEE]);
    let (w, h, px) = png_of(dib_blip(&dib));
    assert_eq!((w, h), (3, 2));
    assert_eq!(px, vec![RED, RED, GREEN, BLUE, GREEN, RED]);
}

#[test]
fn xls_dib_picture_1_bit_packs_msb_first_with_default_palette_size() {
    // biClrUsed 0: 2 entries. Width 9: two bytes of bits, stride 4.
    let mut dib = info_header(9, 1, 1, 0, 0);
    dib.extend([0, 0, 0, 0, 255, 255, 255, 0]);
    dib.extend([0xAA, 0x80, 0, 0]);
    let (w, h, px) = png_of(dib_blip(&dib));
    assert_eq!((w, h), (9, 1));
    assert_eq!(px, vec![WHITE, BLACK, WHITE, BLACK, WHITE, BLACK, WHITE, BLACK, WHITE]);
}

#[test]
fn xls_dib_picture_4_bit_top_down() {
    let a = [0x30, 0x20, 0x10];
    let b = [0x00, 0x80, 0xFF];
    let mut dib = info_header(3, -2, 4, 0, 2);
    dib.extend([0x10, 0x20, 0x30, 0, 0xFF, 0x80, 0x00, 0]);
    dib.extend([0x01, 0x10, 0, 0]); // top row: 0 1 1
    dib.extend([0x10, 0x00, 0, 0]); // second row: 1 0 0
    let (w, h, px) = png_of(dib_blip(&dib));
    assert_eq!((w, h), (3, 2));
    assert_eq!(px, vec![a, b, b, b, a, a]);
}

#[test]
fn xls_dib_picture_index_past_the_colour_table_is_skipped() {
    let mut dib = info_header(1, 1, 4, 0, 2);
    dib.extend([0, 0, 0, 0, 255, 255, 255, 0]);
    dib.extend([0x50, 0, 0, 0]);
    let (wb, warnings) = open_one(dib_blip(&dib));
    skipped(&wb, &warnings);
}

#[test]
fn xls_dib_picture_32_bit_rgb_with_two_uids_ignores_the_fourth_byte() {
    let mut dib = info_header(2, 1, 32, 0, 0);
    dib.extend([1, 2, 3, 0xFF, 4, 5, 6, 0x00]);
    let (wb, warnings) = open_one(blip(0xF01F, 0x7A9, 2, &dib));
    let (data, mime) = only_image(&wb, &warnings);
    assert_eq!(mime, "image/png");
    let (w, h, px) = png_pixels(&data);
    assert_eq!((w, h), (2, 1));
    assert_eq!(px, vec![[3, 2, 1], [6, 5, 4]]);
}

#[test]
fn xls_dib_picture_16_bit_bitfields_565_scales_channels() {
    // Masks after the 40-byte header. (v*255 + max/2) / max: 31->255, 16/31->132, 32/63->130,
    // 1/31->8, 63->255, 10/31->82.
    let mut dib = info_header(2, 1, 16, 3, 0);
    dib.extend(cat(&[&0xF800u32.to_le_bytes(), &0x07E0u32.to_le_bytes(), &0x001Fu32.to_le_bytes()]));
    dib.extend(u16s(&[0xFC10, 0x0FEA]));
    let (w, h, px) = png_of(dib_blip(&dib));
    assert_eq!((w, h), (2, 1));
    assert_eq!(px, vec![[255, 130, 132], [8, 255, 82]]);
}

#[test]
fn xls_dib_picture_16_bit_rgb_is_555() {
    let mut dib = info_header(1, 1, 16, 0, 0);
    dib.extend(u16s(&[0x7C10, 0]));
    let (_, _, px) = png_of(dib_blip(&dib));
    assert_eq!(px, vec![[255, 0, 132]]);
}

#[test]
fn xls_dib_picture_core_header_uses_three_byte_palette_entries() {
    // BITMAPCOREHEADER: size 12, u16 width, u16 height, planes, bit count; RGBTRIPLE palette.
    let mut dib = 12u32.to_le_bytes().to_vec();
    dib.extend(u16s(&[2, 1, 1, 1]));
    dib.extend([0x11, 0x22, 0x33, 0x00, 0x00, 0xFF]);
    dib.extend([0x40, 0, 0, 0]);
    let (w, h, px) = png_of(dib_blip(&dib));
    assert_eq!((w, h), (2, 1));
    assert_eq!(px, vec![[0x33, 0x22, 0x11], RED]);
}

#[test]
fn xls_dib_picture_v5_header_with_masks_inside_it() {
    let mut dib = info_header(1, 1, 32, 3, 0);
    dib[..4].copy_from_slice(&124u32.to_le_bytes());
    dib.extend(cat(&[&0x00FF_0000u32.to_le_bytes(), &0x0000_FF00u32.to_le_bytes(), &0x0000_00FFu32.to_le_bytes(), &0xFF00_0000u32.to_le_bytes()]));
    dib.resize(124, 0);
    dib.extend([10, 20, 30, 40]);
    let (_, _, px) = png_of(dib_blip(&dib));
    assert_eq!(px, vec![[30, 20, 10]]);
}

#[test]
fn xls_dib_picture_rle_and_truncated_bitmaps_are_skipped() {
    let mut rle = info_header(2, 1, 8, 1, 2);
    rle.extend([0, 0, 255, 0, 255, 0, 0, 0]);
    rle.extend([2, 0, 0, 1]);
    let (wb, warnings) = open_one(dib_blip(&rle));
    skipped(&wb, &warnings);

    let mut short = info_header(4, 4, 24, 0, 0);
    short.extend([0; 20]);
    let (wb, warnings) = open_one(dib_blip(&short));
    skipped(&wb, &warnings);
}

#[test]
fn xls_tiff_and_cmyk_jpeg_blips_keep_their_bytes() {
    let tiff = cat(&[b"II*\0", &8u32.to_le_bytes(), b"tiff body"]);
    let (wb, warnings) = open_one(blip(0xF029, 0x6E4, 1, &tiff));
    let (data, mime) = only_image(&wb, &warnings);
    assert_eq!((mime.as_str(), data), ("image/tiff", tiff.clone()));

    let jpeg = cat(&[&[0xFF, 0xD8, 0xFF, 0xEE], b"cmyk jpeg", &[0xFF, 0xD9]]);
    let (wb, warnings) = open_one(blip(0xF02A, 0x6E3, 2, &jpeg));
    let (data, mime) = only_image(&wb, &warnings);
    assert_eq!((mime.as_str(), data), ("image/jpeg", jpeg));
}

#[test]
fn xls_dib_and_tiff_pictures_save_to_xlsx() {
    let mut dib = info_header(3, 2, 8, 0, 3);
    dib.extend([0, 0, 255, 0, 0, 255, 0, 0, 255, 0, 0, 0]);
    dib.extend([2, 1, 0, 0, 0, 0, 1, 0]);
    let tiff = cat(&[b"MM\0*", &8u32.to_be_bytes(), b"tiff body"]);
    let blips = drawing_group(&[fbse(&dib_blip(&dib)), fbse(&blip(0xF029, 0x6E5, 2, &tiff))]);
    let (wb, warnings) = read(&book(&blips, &cat(&[&picture(1), &picture(2)])));
    assert_eq!(wb.sheets[0].images.len(), 2, "{warnings:?}");
    let bytes = write_xlsx(&wb).unwrap();
    let (back, _) = read_xlsx(&bytes).unwrap();
    let mut got: Vec<(String, Vec<u8>)> = back.sheets[0].images.iter().map(|i| (i.mime.clone(), (*i.data).clone())).collect();
    got.sort();
    assert_eq!(got.len(), 2);
    assert_eq!(got[0].0, "image/png");
    assert_eq!(png_pixels(&got[0].1).2, vec![RED, RED, GREEN, BLUE, GREEN, RED]);
    assert_eq!(got[1], ("image/tiff".to_string(), tiff));
}
