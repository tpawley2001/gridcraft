//! Paints a parsed metafile [`Drawing`] into an RGBA bitmap for on-screen display.

use super::Drawing;

/// Paints `d` into a `width` x `height` RGBA8 bitmap (unpremultiplied, rows top-down,
/// transparent where nothing is drawn). The picture's frame (0..1, 0..1) maps onto the whole
/// bitmap. `None` when a side is 0 or width * height > 16_777_216.
pub fn rasterize(d: &Drawing, width: u32, height: u32) -> Option<Vec<u8>> {
    // Stub: not implemented yet.
    let _ = (d, width, height);
    None
}
