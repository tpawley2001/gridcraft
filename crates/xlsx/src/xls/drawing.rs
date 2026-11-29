//! Pictures in `.xls` files ([MS-XLS] 2.4.168 MsoDrawing, 2.4.170 MsoDrawingGroup; [MS-ODRAW]):
//! the workbook globals' MsoDrawingGroup holds an OfficeArtDggContainer whose
//! OfficeArtBStoreContainer lists the pictures (OfficeArtFBSE entries, each embedding its blip);
//! a picture shape on a sheet names its entry by the 1-based `pib` property of its
//! OfficeArtFOPT. PNG, JPEG (RGB and CMYK) and TIFF blips are kept as their encoded bytes, EMF and
//! WMF blips as their (inflated) metafiles, DIB blips as PNG files; other blip types (PICT) are not
//! imported.

use std::sync::Arc;

use gridcraft_model::{Color, GeometryPath, PathCommand};

use super::{Budget, MAX_PICTURE_BYTES, inflate, png};
use crate::ReadReport;

/// OfficeArt record types ([MS-ODRAW] 2.1.1, 2.2).
const DGG_CONTAINER: u16 = 0xF000;
const BSTORE_CONTAINER: u16 = 0xF001;
const FBSE: u16 = 0xF007;
const BLIP_EMF: u16 = 0xF01A;
const BLIP_WMF: u16 = 0xF01B;
const BLIP_JPEG: u16 = 0xF01D;
const BLIP_PNG: u16 = 0xF01E;
const BLIP_DIB: u16 = 0xF01F;
const BLIP_TIFF: u16 = 0xF029;
const BLIP_CMYK_JPEG: u16 = 0xF02A;
pub(super) const FSP: u16 = 0xF00A;
pub(super) const FOPT: u16 = 0xF00B;
pub(super) const TERTIARY_FOPT: u16 = 0xF122;

/// Property ids ([MS-ODRAW] 2.3): the BStore index, the shape's name and description, the group
/// shape boolean properties, the fill and line colours, the fill and line style boolean
/// properties and the line's arrowheads.
const PROP_PIB: u16 = 0x0104;
/// Blip properties ([MS-ODRAW] 2.3.23): cropFromTop, cropFromBottom, cropFromLeft and
/// cropFromRight, each a signed 16.16 fixed-point fraction of the picture cut off that edge.
const PROP_CROP_FROM_TOP: u16 = 0x0100;
const PROP_CROP_FROM_RIGHT: u16 = 0x0103;
const PROP_NAME: u16 = 0x0380;
const PROP_DESCRIPTION: u16 = 0x0381;
const PROP_GROUP_BOOLEANS: u16 = 0x03BF;
const PROP_FILL_COLOR: u16 = 0x0181;
const PROP_FILL_BOOLEANS: u16 = 0x01BF;
const PROP_LINE_COLOR: u16 = 0x01C0;
const PROP_LINE_START_ARROWHEAD: u16 = 0x01D0;
const PROP_LINE_END_ARROWHEAD: u16 = 0x01D1;
const PROP_LINE_BOOLEANS: u16 = 0x01FF;
/// Geometry properties ([MS-ODRAW] 2.3.6): the coordinate box (geoLeft, geoTop, geoRight and
/// geoBottom, consecutive ids), the vertices and the segments.
const PROP_GEO_LEFT: u16 = 0x0140;
const PROP_GEO_BOTTOM: u16 = 0x0143;
const PROP_VERTICES: u16 = 0x0145;
const PROP_SEGMENT_INFO: u16 = 0x0146;
/// Geometry text properties ([MS-ODRAW] 2.3.22): WordArt's text, size and font.
const PROP_GTEXT_UNICODE: u16 = 0x00C0;
const PROP_GTEXT_SIZE: u16 = 0x00C3;
const PROP_GTEXT_FONT: u16 = 0x00C5;
/// The default geometry box's right and bottom ([MS-ODRAW] 2.3.6.3, 2.3.6.4).
const GEO_EXTENT: i32 = 21_600;
/// GroupShapeBooleanProperties: `fHidden` and `fUsefHidden`.
const HIDDEN: u32 = 0x0000_0002;
const USE_HIDDEN: u32 = 0x0002_0000;
/// FillStyleBooleanProperties: `fFilled` and `fUsefFilled`.
const FILLED: u32 = 0x0000_0010;
const USE_FILLED: u32 = 0x0010_0000;
/// LineStyleBooleanProperties: `fLine` and `fUsefLine`.
const LINE: u32 = 0x0000_0008;
const USE_LINE: u32 = 0x0008_0000;
/// OfficeArtCOLORREF ([MS-ODRAW] 2.2.22): the `fSchemeIndex` flag, whose red byte is then the
/// BIFF8 colour index.
const COLOR_SCHEME_INDEX: u32 = 0x0000_0008;

/// BStore entries read at most.
const MAX_ENTRIES: usize = 65_536;
/// Characters kept of a shape's name or description at most.
const MAX_CHARS: usize = 32_768;

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    let s = b.get(at..at.checked_add(2)?)?;
    Some(u16::from_le_bytes([*s.first()?, *s.get(1)?]))
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from(u16_at(b, at)?) | (u32::from(u16_at(b, at.checked_add(2)?)?) << 16))
}

/// An OfficeArt record header at `pos`: `(recVer, recInstance, recType, body)`; `None` when the
/// header or the body doesn't fit in `data`.
fn header(data: &[u8], pos: usize) -> Option<(u16, u16, u16, &[u8])> {
    let ver_inst = u16_at(data, pos)?;
    let ty = u16_at(data, pos.checked_add(2)?)?;
    let len = usize::try_from(u32_at(data, pos.checked_add(4)?)?).ok()?;
    let start = pos.checked_add(8)?;
    let body = data.get(start..start.checked_add(len)?)?;
    Some((ver_inst & 0x000F, ver_inst >> 4, ty, body))
}

/// One BStore entry.
#[derive(Clone)]
pub(super) enum Blip {
    Picture {
        data: Arc<Vec<u8>>,
        mime: &'static str,
    },
    /// A blip type that isn't imported, or an entry whose blip isn't embedded.
    Other,
}

/// The workbook's picture store.
#[derive(Default)]
pub(super) struct BStore {
    entries: Vec<Blip>,
    /// The store couldn't be read (a warning said so): its pictures are skipped silently.
    pub damaged: bool,
}

impl BStore {
    /// The entry a `pib` names (1-based).
    pub(super) fn get(&self, pib: u32) -> Option<&Blip> {
        self.entries.get(usize::try_from(pib).ok()?.checked_sub(1)?)
    }
}

/// Reads the BStore from the bytes of the globals' MsoDrawingGroup records. A damaged container
/// gives an empty store and one warning.
pub(super) fn bstore(data: &[u8], budget: &mut Budget, report: &mut ReadReport) -> BStore {
    if data.is_empty() {
        return BStore::default();
    }
    match read_bstore(data, budget, report) {
        Some(entries) => BStore { entries, damaged: false },
        None => {
            report.warn("The pictures of this .xls file are damaged and were not imported.");
            BStore { entries: vec![], damaged: true }
        }
    }
}

fn read_bstore(data: &[u8], budget: &mut Budget, report: &mut ReadReport) -> Option<Vec<Blip>> {
    let (_, _, ty, dgg) = header(data, 0)?;
    if ty != DGG_CONTAINER {
        return None;
    }
    let mut pos = 0usize;
    while pos < dgg.len() {
        let (_, _, ty, body) = header(dgg, pos)?;
        if ty == BSTORE_CONTAINER {
            return entries(body, budget, report);
        }
        pos = pos.checked_add(8)?.checked_add(body.len())?;
    }
    Some(vec![])
}

fn entries(store: &[u8], budget: &mut Budget, report: &mut ReadReport) -> Option<Vec<Blip>> {
    let mut out = vec![];
    let mut pos = 0usize;
    while pos < store.len() && out.len() < MAX_ENTRIES {
        let (_, inst, ty, body) = header(store, pos)?;
        let blip = match ty {
            // OfficeArtFBSE: btWin32, btMacOS, rgbUid (16), tag (2), size, cRef, foDelay (4
            // each), unused1, cbName, unused2, unused3, nameData, then the embedded blip.
            FBSE => {
                let name_len = usize::from(*body.get(33)?);
                let at = 36usize.checked_add(name_len)?;
                if at >= body.len() { Blip::Other } else { blip(body, at, budget.picture_room())? }
            }
            _ => blip_record(inst, ty, body, budget.picture_room()),
        };
        if let Blip::Picture { data, .. } = &blip
            && !budget.picture(data.len())
        {
            report.warn(format!("Only the first {} MB of pictures were imported.", MAX_PICTURE_BYTES / (1024 * 1024)));
            out.push(Blip::Other);
        } else {
            out.push(blip);
        }
        pos = pos.checked_add(8)?.checked_add(body.len())?;
    }
    Some(out)
}

/// The blip record at `pos` in an FBSE body.
fn blip(data: &[u8], pos: usize, room: usize) -> Option<Blip> {
    let (_, inst, ty, body) = header(data, pos)?;
    Some(blip_record(inst, ty, body, room))
}

/// A blip record body: `rgbUid1`, `rgbUid2` for the two-UID instances, `tag`, then the file. A
/// metafile is not inflated past `room` bytes (what is left of the picture allowance).
fn blip_record(inst: u16, ty: u16, body: &[u8], room: usize) -> Blip {
    let (mime, uids) = match (ty, inst) {
        (BLIP_EMF, 0x3D4) | (BLIP_WMF, 0x216) => return metafile(ty, body, 1, room).unwrap_or(Blip::Other),
        (BLIP_EMF, 0x3D5) | (BLIP_WMF, 0x217) => return metafile(ty, body, 2, room).unwrap_or(Blip::Other),
        (BLIP_JPEG, 0x46A | 0x6E2) => ("image/jpeg", 1),
        (BLIP_JPEG, 0x46B | 0x6E3) => ("image/jpeg", 2),
        (BLIP_PNG, 0x6E0) => ("image/png", 1),
        (BLIP_PNG, 0x6E1) => ("image/png", 2),
        (BLIP_DIB, 0x7A8) => return dib(body, 1, room).unwrap_or(Blip::Other),
        (BLIP_DIB, 0x7A9) => return dib(body, 2, room).unwrap_or(Blip::Other),
        (BLIP_TIFF, 0x6E4) => ("image/tiff", 1),
        (BLIP_TIFF, 0x6E5) => ("image/tiff", 2),
        (BLIP_CMYK_JPEG, 0x6E2) => ("image/jpeg", 1),
        (BLIP_CMYK_JPEG, 0x6E3) => ("image/jpeg", 2),
        _ => return Blip::Other,
    };
    match body.get(16 * uids + 1..) {
        Some(file) if !file.is_empty() => Blip::Picture { data: Arc::new(file.to_vec()), mime },
        _ => Blip::Other,
    }
}

/// A DIB blip body: `uids` UIDs, the tag, then a device-independent bitmap
/// without a file header, converted to a PNG of at most `room` bytes. `None` when the bitmap
/// can't be converted or the PNG would be longer.
fn dib(body: &[u8], uids: usize, room: usize) -> Option<Blip> {
    let file = body.get(16usize.checked_mul(uids)?.checked_add(1)?..)?;
    let png = png::bitmap_to_png_within(file, room)?;
    Some(Blip::Picture { data: Arc::new(png), mime: "image/png" })
}

/// An EMF or WMF blip body ([MS-ODRAW] 2.2.24, 2.2.25): `uids` UIDs, the 34-byte
/// OfficeArtMetafileHeader (cbSize, rcBounds, ptSize, cbSave, compression, filter), then cbSave
/// bytes of metafile, zlib-compressed when compression is 0 and stored as is when it is 0xFE. A
/// WMF gets a placeable header in front, as a `.wmf` file has. `None` when the data is truncated,
/// doesn't inflate to cbSize bytes, or would pass `room` bytes.
fn metafile(ty: u16, body: &[u8], uids: usize, room: usize) -> Option<Blip> {
    let head = 16usize.checked_mul(uids)?;
    let field = |i: usize| u32_at(body, head.checked_add(i)?);
    let signed = |i: usize| field(i).map(|v| i32::from_le_bytes(v.to_le_bytes()));
    let size = usize::try_from(field(0)?).ok()?;
    let bounds = [signed(4)?, signed(8)?, signed(12)?, signed(16)?];
    let cx = signed(20)?;
    let saved = usize::try_from(field(28)?).ok()?;
    let compression = *body.get(head.checked_add(32)?)?;
    let start = head.checked_add(34)?;
    let stored = body.get(start..start.checked_add(saved)?)?;
    let extra = if ty == BLIP_WMF { PLACEABLE_LEN } else { 0 };
    let file = match compression {
        0x00 if size.checked_add(extra)? <= room => inflate::zlib(stored, size)?,
        0xFE if stored.len().checked_add(extra)? <= room => stored.to_vec(),
        _ => return None,
    };
    if file.is_empty() {
        return None;
    }
    if ty == BLIP_WMF {
        let mut data = placeable_header(bounds, cx).to_vec();
        data.extend_from_slice(&file);
        Some(Blip::Picture { data: Arc::new(data), mime: "image/x-wmf" })
    } else {
        Some(Blip::Picture { data: Arc::new(file), mime: "image/x-emf" })
    }
}

const PLACEABLE_LEN: usize = 22;

/// The 22-byte placeable header a `.wmf` file starts with: key, hmf, bounding box (`bounds`
/// clamped to 16 bits), logical units per inch (the box's width over `cx` EMUs; 1440 when that
/// can't be worked out), reserved, and the XOR of the ten words before the checksum.
fn placeable_header(bounds: [i32; 4], cx: i32) -> [u8; PLACEABLE_LEN] {
    const EMU_PER_INCH: i64 = 914_400;
    let width = i64::from(bounds[2]) - i64::from(bounds[0]);
    let inch = if cx > 0 && width > 0 {
        let cx = i64::from(cx);
        // Rounded to the nearest unit; width and cx are 32-bit, so this can't overflow.
        let units = (width * EMU_PER_INCH * 2 + cx) / (cx * 2);
        u16::try_from(units).ok().filter(|&u| u != 0).unwrap_or(1440)
    } else {
        1440
    };
    let clamp = |v: i32| i16::try_from(v.clamp(i32::from(i16::MIN), i32::from(i16::MAX))).unwrap_or(0);
    let mut words = [0u16; 10];
    words[0] = 0xCDD7;
    words[1] = 0x9AC6;
    for (w, &b) in words.iter_mut().skip(3).zip(bounds.iter()) {
        *w = u16::from_le_bytes(clamp(b).to_le_bytes());
    }
    words[7] = inch;
    let checksum = words.iter().fold(0u16, |acc, w| acc ^ w);
    let mut out = [0u8; PLACEABLE_LEN];
    for (chunk, w) in out.as_chunks_mut::<2>().0.iter_mut().zip(words.iter().chain([checksum].iter())) {
        *chunk = w.to_le_bytes();
    }
    out
}

/// What a shape's property tables say about it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct ShapeProps {
    pub pib: Option<u32>,
    pub name: Option<String>,
    pub alt: Option<String>,
    pub hidden: bool,
    /// The OfficeArtFSP instance: the shape type ([MS-ODRAW] 2.2.40, msospt*).
    pub shape_type: u16,
    /// Horizontal and vertical flips from OfficeArtFSP ([MS-ODRAW] 2.2.40).
    pub flip_h: bool,
    pub flip_v: bool,
    /// fillColor and lineColor as OfficeArtCOLORREFs, whatever their flags say.
    pub fill_color: Option<u32>,
    pub line_color: Option<u32>,
    /// FillStyleBooleanProperties: `fUsefFilled` set and `fFilled` clear.
    pub no_fill: bool,
    /// LineStyleBooleanProperties: `fUsefLine` set and `fLine` clear.
    pub no_line: bool,
    /// lineStartArrowhead and lineEndArrowhead are not `none` (0).
    pub arrow: bool,
    /// The Obj record's FtCmo `fPrint` is clear ("Print object" off): left out of print and PDF.
    pub no_print: bool,
    /// The Obj record holds an FtPictFmla: the picture is the preview of an embedded or linked
    /// OLE object.
    pub ole: bool,
    /// The geometry and WordArt properties (boxed: most shapes have none).
    pub art: Box<ArtProps>,
    /// A picture's crop as fractions cut off (left, top, right, bottom), as `Image::crop`.
    pub crop: [f32; 4],
}

/// A shape's geometry and geometry-text properties ([MS-ODRAW] 2.3.6, 2.3.22).
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct ArtProps {
    /// geoLeft, geoTop, geoRight and geoBottom, when given.
    pub geo: [Option<i32>; 4],
    /// pVertices: the geometry's points, as written (relative to nothing yet).
    pub vertices: Option<Vec<(i64, i64)>>,
    /// pSegmentInfo: the MSOPATHINFO entries (2-byte form).
    pub segments: Option<Vec<u16>>,
    /// gtextUNICODE, gtextSize (points) and gtextFont: a WordArt's text and its font.
    pub gtext: Option<String>,
    pub gtext_size: Option<f32>,
    pub gtext_font: Option<String>,
}

impl ArtProps {
    /// A freeform's outline from its geometry properties: one path per moveTo, in the box
    /// geoLeft..geoRight x geoTop..geoBottom. `None` without vertices, or when the segments ask
    /// for more points than there are.
    pub(super) fn freeform_paths(&self) -> Option<Vec<GeometryPath>> {
        let points = self.vertices.as_deref().filter(|p| !p.is_empty())?;
        let [left, top, right, bottom] = self.geo;
        let (left, top) = (i64::from(left.unwrap_or(0)), i64::from(top.unwrap_or(0)));
        let (w, h) = (i64::from(right.unwrap_or(GEO_EXTENT)) - left, i64::from(bottom.unwrap_or(GEO_EXTENT)) - top);
        let mut next = points.iter().map(|&(x, y)| (x - left, y - top));
        let new_path = |at: (i64, i64)| GeometryPath {
            w,
            h,
            fill: true,
            stroke: true,
            shade: Default::default(),
            commands: vec![PathCommand::MoveTo(at.0, at.1)],
        };
        let Some(segments) = self.segments.as_deref() else {
            // No segments: one open polyline through every point.
            let mut path = new_path(next.next()?);
            path.commands.extend(next.map(|(x, y)| PathCommand::LineTo(x, y)));
            return Some(vec![path]);
        };
        let mut paths: Vec<GeometryPath> = Vec::new();
        for &seg in segments {
            let count = seg & 0x1FFF;
            match seg >> 13 {
                // lineTo `count` times; a line before any moveTo starts a path where it ends.
                0 => {
                    for _ in 0..count {
                        let (x, y) = next.next()?;
                        match paths.last_mut() {
                            Some(p) => p.commands.push(PathCommand::LineTo(x, y)),
                            None => paths.push(new_path((x, y))),
                        }
                    }
                }
                // curveTo: `count` cubic Béziers of three points each.
                1 => {
                    for _ in 0..count {
                        let c = [next.next()?, next.next()?, next.next()?];
                        match paths.last_mut() {
                            Some(p) => p.commands.push(PathCommand::CubicBezTo(c)),
                            None => paths.push(new_path(c[2])),
                        }
                    }
                }
                2 => paths.push(new_path(next.next()?)),
                3 => {
                    if let Some(p) = paths.last_mut() {
                        p.commands.push(PathCommand::Close);
                    }
                }
                4 => break,
                // An escape (editing hints, noFill, noLine) or a client escape: its points are
                // skipped, nothing is drawn.
                kind @ (5 | 6) => {
                    for _ in 0..(seg & 0xFF) {
                        next.next()?;
                    }
                    if let (5, Some(p)) = (kind, paths.last_mut()) {
                        match (seg >> 8) & 0x1F {
                            0x0A => p.fill = false,
                            0x0B => p.stroke = false,
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
        (!paths.is_empty()).then_some(paths)
    }
}

/// An OfficeArtCOLORREF as a model colour: bytes red, green, blue, flags. With `fSchemeIndex` the
/// red byte is the BIFF8 colour index (icv) into the workbook's colour table; system colours
/// (icv 64 and up) and any other flag are automatic.
pub(super) fn art_color(op: Option<u32>, table: &[u32; 64]) -> Color {
    let Some(op) = op else { return Color::Auto };
    let (red, green, blue, flags) = (op & 0xFF, (op >> 8) & 0xFF, (op >> 16) & 0xFF, (op >> 24) & 0xFF);
    if flags == 0 {
        return Color::Rgb((red << 16) | (green << 8) | blue);
    }
    if flags & COLOR_SCHEME_INDEX != 0 {
        // icv 8..=63 is the palette; 64 and up are system colours.
        return match usize::try_from(red) {
            Ok(icv) if (8..64).contains(&icv) => table.get(icv).map_or(Color::Auto, |c| Color::Rgb(*c)),
            _ => Color::Auto,
        };
    }
    Color::Auto
}

/// Reads an OfficeArtFOPT (or tertiary FOPT) body with `count` properties into `props`: a table
/// of 6-byte properties (`opid` with `fBid` and `fComplex` bits, `op`), then the complex
/// properties' data in table order.
pub(super) fn fopt(count: u16, body: &[u8], props: &mut ShapeProps) {
    let table = usize::from(count).saturating_mul(6);
    let mut complex = table;
    // Cleared once a complex property's size can't be trusted: the data after it isn't read.
    let mut complex_ok = true;
    for i in 0..usize::from(count) {
        let at = i * 6;
        let (Some(opid), Some(op)) = (u16_at(body, at), u32_at(body, at.saturating_add(2))) else { break };
        let id = opid & 0x3FFF;
        let is_complex = opid & 0x8000 != 0;
        let mut extra = if is_complex { usize::try_from(op).unwrap_or(usize::MAX) } else { 0 };
        if is_complex && matches!(id, PROP_VERTICES | PROP_SEGMENT_INFO) {
            match complex_ok.then(|| array_len(body.get(complex..).unwrap_or_default(), op)).flatten() {
                Some(len) => extra = len,
                None => complex_ok = false,
            }
        }
        let data = if complex_ok { body.get(complex..complex.saturating_add(extra)).unwrap_or_default() } else { &[] };
        match id {
            PROP_PIB if !is_complex => props.pib = Some(op),
            PROP_CROP_FROM_TOP..=PROP_CROP_FROM_RIGHT if !is_complex => {
                // Top, bottom, left, right in the file; left, top, right, bottom in the model.
                let slot = [1, 3, 0, 2].get(usize::from(id - PROP_CROP_FROM_TOP)).copied().unwrap_or(0);
                let v = f64::from(i32::from_le_bytes(op.to_le_bytes())) / 65_536.0;
                if let Some(c) = props.crop.get_mut(slot) {
                    *c = v.clamp(-10.0, 1.0) as f32;
                }
            }
            PROP_NAME if is_complex => props.name = utf16(data),
            PROP_DESCRIPTION if is_complex => props.alt = utf16(data),
            PROP_GROUP_BOOLEANS if op & USE_HIDDEN != 0 => props.hidden = op & HIDDEN != 0,
            PROP_FILL_COLOR if !is_complex => props.fill_color = Some(op),
            PROP_LINE_COLOR if !is_complex => props.line_color = Some(op),
            PROP_FILL_BOOLEANS if !is_complex => props.no_fill = op & USE_FILLED != 0 && op & FILLED == 0,
            PROP_LINE_BOOLEANS if !is_complex => props.no_line = op & USE_LINE != 0 && op & LINE == 0,
            PROP_LINE_START_ARROWHEAD | PROP_LINE_END_ARROWHEAD if !is_complex => props.arrow |= op != 0,
            PROP_GEO_LEFT..=PROP_GEO_BOTTOM if !is_complex => {
                if let Some(slot) = props.art.geo.get_mut(usize::from(id - PROP_GEO_LEFT)) {
                    *slot = Some(i32::from_le_bytes(op.to_le_bytes()));
                }
            }
            PROP_VERTICES if is_complex && complex_ok => props.art.vertices = vertices(data),
            PROP_SEGMENT_INFO if is_complex && complex_ok => props.art.segments = segments(data),
            PROP_GTEXT_UNICODE if is_complex && complex_ok => props.art.gtext = utf16(data).map(|t| t.replace("\r\n", "\n").replace('\r', "\n")),
            PROP_GTEXT_SIZE if !is_complex => props.art.gtext_size = Some(op as f32 / 65_536.0).filter(|s| *s > 0.0),
            PROP_GTEXT_FONT if is_complex && complex_ok => props.art.gtext_font = utf16(data),
            _ => {}
        }
        complex = complex.saturating_add(extra);
    }
}

/// The size of an IMsoArray property's data ([MS-ODRAW] 2.2.51): its 6-byte header (`nElems`,
/// `nElemsAlloc`, `cbElem`) and `nElems` elements. Files written by Excel leave the header out of
/// the property's `op`, so `op` is taken with or without it; any other `op`, or an array running
/// past `data`, is `None`.
fn array_len(data: &[u8], op: u32) -> Option<usize> {
    let n = usize::from(u16_at(data, 0)?);
    let elems = n.checked_mul(elem_size(u16_at(data, 4)?))?;
    let op = usize::try_from(op).ok()?;
    let len = if op == elems.checked_add(6)? {
        op
    } else if op == elems {
        op.checked_add(6)?
    } else {
        return None;
    };
    (len <= data.len()).then_some(len)
}

/// An IMsoArray's element size: `cbElem`, where 0xFFF0 is 4 bytes.
fn elem_size(cb_elem: u16) -> usize {
    if cb_elem == 0xFFF0 { 4 } else { usize::from(cb_elem) }
}

/// The elements of an IMsoArray (`data` begins with its header and holds all of it).
fn elements(data: &[u8]) -> Option<(usize, impl Iterator<Item = &[u8]>)> {
    let n = usize::from(u16_at(data, 0)?);
    let size = elem_size(u16_at(data, 4)?);
    if size == 0 {
        return None;
    }
    let body = data.get(6..6usize.checked_add(n.checked_mul(size)?)?)?;
    Some((size, body.chunks_exact(size)))
}

/// pVertices: points of two signed 16-bit (4-byte elements) or 32-bit (8-byte) coordinates.
fn vertices(data: &[u8]) -> Option<Vec<(i64, i64)>> {
    let (size, elems) = elements(data)?;
    elems
        .map(|e| match size {
            4 => Some((i64::from(u16_at(e, 0)? as i16), i64::from(u16_at(e, 2)? as i16))),
            8 => Some((i64::from(u32_at(e, 0)? as i32), i64::from(u32_at(e, 4)? as i32))),
            _ => None,
        })
        .collect()
}

/// pSegmentInfo: MSOPATHINFO entries of 2 bytes, or 4 bytes whose low 16 bits are read the same.
fn segments(data: &[u8]) -> Option<Vec<u16>> {
    let (size, elems) = elements(data)?;
    if size != 2 && size != 4 {
        return None;
    }
    elems.map(|e| u16_at(e, 0)).collect()
}

/// A null-terminated (or not) UTF-16LE string; `None` when empty.
fn utf16(data: &[u8]) -> Option<String> {
    let units: Vec<u16> = data.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).take_while(|&u| u != 0).take(MAX_CHARS).collect();
    let s = String::from_utf16_lossy(&units);
    (!s.is_empty()).then_some(s)
}
