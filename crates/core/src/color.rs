//! Shared legacy indexed colours used by XLSX and number-format rendering.

/// The 64-entry legacy indexed colour palette, stored as `RRGGBB`.
pub const INDEXED: [u32; 64] = [
    0x000000, 0xFFFFFF, 0xFF0000, 0x00FF00, 0x0000FF, 0xFFFF00, 0xFF00FF, 0x00FFFF, 0x000000, 0xFFFFFF, 0xFF0000, 0x00FF00, 0x0000FF, 0xFFFF00,
    0xFF00FF, 0x00FFFF, 0x800000, 0x008000, 0x000080, 0x808000, 0x800080, 0x008080, 0xC0C0C0, 0x808080, 0x9999FF, 0x993366, 0xFFFFCC, 0xCCFFFF,
    0x660066, 0xFF8080, 0x0066CC, 0xCCCCFF, 0x000080, 0xFF00FF, 0xFFFF00, 0x00FFFF, 0x800080, 0x800000, 0x008080, 0x0000FF, 0x00CCFF, 0xCCFFFF,
    0xCCFFCC, 0xFFFF99, 0x99CCFF, 0xFF99CC, 0xCC99FF, 0xFFCC99, 0x3366FF, 0x33CCCC, 0x99CC00, 0xFFCC00, 0xFF9900, 0xFF6600, 0x666699, 0x969696,
    0x003366, 0x339966, 0x003300, 0x333300, 0x993300, 0x993366, 0x333399, 0x333333,
];

/// Resolve an Excel number-format color index (`Color1` through `Color56`).
pub fn indexed_color(index: u8) -> Option<[u8; 3]> {
    if !(1..=56).contains(&index) {
        return None;
    }
    let slot = index.checked_add(7)?;
    let rgb = *INDEXED.get(slot as usize)?;
    Some([(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8])
}

/// The Excel ColorIndex (1..=56) nearest to `rgb` (squared RGB distance; the lowest index on a tie).
pub fn nearest_indexed(rgb: [u8; 3]) -> u8 {
    let dist = |c: [u8; 3]| -> u32 { (0..3).map(|k| (i32::from(c[k]) - i32::from(rgb[k])).unsigned_abs().pow(2)).sum() };
    (1..=56u8).filter_map(|i| indexed_color(i).map(|c| (dist(c), i))).min().map_or(1, |(_, i)| i)
}

#[cfg(test)]
mod nearest_tests {
    use super::*;

    #[test]
    fn a_colour_snaps_to_the_nearest_palette_entry_lowest_index_first() {
        assert_eq!(nearest_indexed([255, 0, 0]), 3);
        assert_eq!(nearest_indexed([0, 0, 255]), 5);
        // Off-palette colours land on a near entry, never outside 1..=56.
        let near = nearest_indexed([250, 10, 5]);
        assert_eq!(indexed_color(near), Some([255, 0, 0]));
    }
}
