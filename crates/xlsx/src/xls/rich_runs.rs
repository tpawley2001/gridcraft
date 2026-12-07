//! Rich-text runs of a BIFF8 string ([MS-XLS] 2.5.132 FormatRun, 2.5.129 FontIndex): each
//! entry starts a piece of the text, counted in UTF-16 units, drawn in one Font record. They
//! become the model's runs, which measure UTF-8 bytes.

use gridcraft_model::{MAX_RUNS_PER_CELL, Run, RunFont, split_runs};

/// The Font record a FontIndex names: below 4 zero-based, above 4 one-based; 4 is never valid.
fn font_at(ifnt: u16, fonts: &[RunFont]) -> Option<&RunFont> {
    let i = match ifnt {
        0..=3 => usize::from(ifnt),
        4 => return None,
        _ => usize::from(ifnt) - 1,
    };
    fonts.get(i)
}

/// The runs of a cell whose file text is `full` and whose kept text is `kept` (`full`, or its
/// start when it was cut to fit a cell). Text before the first entry keeps the cell's font. An
/// entry at the very end of the text is ignored; `None` (flat text) when no entry is left, or
/// the entries are not strictly increasing, start past the text or inside a character, or name
/// a font that isn't there.
pub(super) fn cell_runs(full: &str, kept: &str, raw: &[(u16, u16)], fonts: &[RunFont]) -> Option<Vec<Run>> {
    let units: usize = full.encode_utf16().count();
    let entries: Vec<(usize, &RunFont)> = raw
        .iter()
        .filter(|(ich, _)| usize::from(*ich) != units)
        .map(|&(ich, ifnt)| Some((usize::from(ich), font_at(ifnt, fonts)?)))
        .collect::<Option<_>>()?;
    if entries.is_empty() || entries.len() > MAX_RUNS_PER_CELL {
        return None;
    }
    if entries.windows(2).any(|w| w.first().map(|a| a.0) >= w.get(1).map(|b| b.0)) || entries.iter().any(|(ich, _)| *ich > units) {
        return None;
    }
    // Byte offset of each entry's first character.
    let mut starts = Vec::with_capacity(entries.len());
    let mut next = entries.iter().peekable();
    let mut unit = 0usize;
    for (byte, ch) in full.char_indices() {
        while let Some(&&(ich, font)) = next.peek() {
            if ich > unit {
                break;
            }
            if ich < unit {
                // Inside a surrogate pair.
                return None;
            }
            starts.push((byte, font));
            next.next();
        }
        unit += ch.len_utf16();
    }
    if next.next().is_some() {
        return None;
    }
    let cut = kept.len();
    let mut out = Vec::with_capacity(starts.len() + 1);
    let mut push = |from: usize, to: usize, font: &RunFont| -> Option<()> {
        let to = to.min(cut);
        if to > from {
            out.push(Run { len: u32::try_from(to - from).ok()?, font: font.clone() });
        }
        Some(())
    };
    let default = RunFont::default();
    push(0, starts.first().map_or(0, |s| s.0), &default)?;
    for (i, &(from, font)) in starts.iter().enumerate() {
        let to = starts.get(i + 1).map_or(full.len(), |s| s.0);
        push(from, to, font)?;
    }
    (out.len() > 1 || out.first().is_some_and(|r| !r.font.is_empty())).then_some(())?;
    split_runs(kept, &out)?;
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fonts() -> Vec<RunFont> {
        (0..6).map(|i| RunFont { size: Some(f64::from(i) + 8.0), ..RunFont::default() }).collect()
    }

    #[test]
    fn a_cut_text_keeps_the_runs_over_what_is_left() {
        let r = cell_runs("abcdef", "abcd", &[(2, 0), (5, 5)], &fonts()).unwrap();
        assert_eq!(r.iter().map(|r| r.len).collect::<Vec<_>>(), vec![2, 2]);
    }

    #[test]
    fn an_entry_inside_a_surrogate_pair_drops_the_runs() {
        assert!(cell_runs("a😀b", "a😀b", &[(2, 5)], &fonts()).is_none());
    }
}
