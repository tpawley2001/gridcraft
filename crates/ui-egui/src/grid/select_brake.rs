//! Pacing of a cell-selection drag that auto-scrolls down past the last row of the data, as
//! Excel does: full speed up to 10 rows before the data edge, then 2 rows and 1 row at a time, a
//! rest on the last data row, a slow push past it, and full speed again.
//!
//! Pure and time-injected: the caller passes the row at the bottom of the grid and the time, and
//! gets back the furthest row the scroll may bring to the bottom now. Only the scroll is paced;
//! the selection still follows the pointer.

/// The rows (relative to the data edge) the drag stops on, and how long (seconds) it stays on
/// each before moving to the next. After the last one the drag runs at full speed again.
const STEPS: [(i64, f64); 10] = [(-10, 0.08), (-8, 0.15), (-6, 0.22), (-4, 0.29), (-2, 0.23), (-1, 0.23), (0, 0.56), (1, 0.22), (2, 0.22), (4, 0.22)];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    /// Full speed up to the first step.
    Cruise,
    /// On step `i` since `since`.
    Step { i: usize, since: f64 },
    /// Past the last step (or nothing to brake for): no limit.
    Done,
}

/// The brake of one drag.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SelectBrake {
    /// The last row of the data (0-based), or `None` when the drag isn't paced.
    edge: Option<u32>,
    /// What `edge` was found for: the anchor and the selected columns.
    key: Option<(u32, u32, u32)>,
    stage: Stage,
}

impl Default for SelectBrake {
    fn default() -> Self {
        Self { edge: None, key: None, stage: Stage::Cruise }
    }
}

impl SelectBrake {
    /// Whether the edge must be (re)found for `key` (anchor row, first and last column): it is
    /// fixed once the drag starts braking.
    pub(crate) fn needs_edge(&self, key: (u32, u32, u32)) -> bool {
        self.stage == Stage::Cruise && self.key != Some(key)
    }

    /// Sets the data edge found for `key`.
    pub(crate) fn set_edge(&mut self, key: (u32, u32, u32), edge: Option<u32>) {
        self.key = Some(key);
        self.edge = edge;
    }

    /// The furthest row the scroll may bring to the bottom of the grid at time `now` (seconds),
    /// with `bottom` the row there now; `None` for no limit.
    pub(crate) fn limit(&mut self, bottom: u32, now: f64) -> Option<u32> {
        let edge = self.edge?;
        let row = |i: usize| STEPS.get(i).map(|&(d, _)| (i64::from(edge) + d).clamp(0, i64::from(u32::MAX)) as u32);
        if self.stage == Stage::Cruise {
            let first = row(0)?;
            if bottom < first {
                return Some(first);
            }
            // Already at (or past) the first step: brake from the next step not yet passed.
            self.stage = match (0..STEPS.len()).find(|&i| row(i).is_some_and(|r| r >= bottom)) {
                Some(i) => Stage::Step { i, since: now },
                None => Stage::Done,
            };
        }
        while let Stage::Step { i, since } = self.stage {
            let dwell = STEPS.get(i).map_or(0.0, |&(_, t)| t);
            // The clock of a step starts once the drag has reached it.
            if row(i).is_some_and(|r| bottom < r) {
                self.stage = Stage::Step { i, since: now };
                return row(i);
            }
            if now - since < dwell {
                return row(i);
            }
            self.stage = if i + 1 < STEPS.len() { Stage::Step { i: i + 1, since: now } } else { Stage::Done };
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs the brake at 60 frames a second with the bottom row following the limit each frame,
    /// and returns the bottom row of every frame until it passes `until` (or `frames` run out).
    fn run(edge: Option<u32>, start: u32, until: u32, frames: usize) -> Vec<u32> {
        let mut b = SelectBrake::default();
        b.set_edge((0, 0, 0), edge);
        let mut bottom = start;
        let mut seen = vec![];
        for f in 0..frames {
            let now = f as f64 / 60.0;
            let step = bottom.saturating_add(1);
            bottom = b.limit(bottom, now).map_or(step, |l| step.min(l.max(bottom)));
            seen.push(bottom);
            if bottom > until {
                break;
            }
        }
        seen
    }

    fn frames_on(seen: &[u32], row: u32) -> usize {
        seen.iter().filter(|&&r| r == row).count()
    }

    #[test]
    fn it_rests_longest_on_the_edge_and_carries_on_past_it() {
        let seen = run(Some(299), 0, 320, 2000);
        assert!(seen.last().is_some_and(|&r| r > 320), "it carries on: {seen:?}");
        let rest = frames_on(&seen, 299);
        for row in [289, 291, 297, 298, 300, 301, 303] {
            assert!(frames_on(&seen, row) < rest, "row {row} is held shorter than the edge");
        }
        assert!(frames_on(&seen, 280) <= 1, "full speed before the brake");
        assert!(frames_on(&seen, 310) <= 1, "full speed after the push past");
    }

    #[test]
    fn rows_skipped_by_the_ease_are_never_stopped_on() {
        let seen = run(Some(299), 0, 320, 2000);
        for row in [290, 292, 294, 296, 302] {
            assert!(frames_on(&seen, row) <= 1, "row {row} is passed: {seen:?}");
        }
    }

    #[test]
    fn without_an_edge_nothing_is_paced() {
        let seen = run(None, 0, 400, 2000);
        assert!((0..400).all(|r| frames_on(&seen, r) <= 1));
    }

    #[test]
    fn a_drag_starting_past_the_edge_is_not_held_back() {
        let seen = run(Some(299), 350, 400, 2000);
        assert!((350..400).all(|r| frames_on(&seen, r) <= 1));
    }

    #[test]
    fn an_edge_at_the_sheet_end_does_not_overflow() {
        let mut b = SelectBrake::default();
        b.set_edge((0, 0, 0), Some(u32::MAX));
        assert!(b.limit(0, 0.0).is_some_and(|l| l < u32::MAX));
        for f in 0..1000 {
            let _ = b.limit(u32::MAX, f as f64 / 60.0);
        }
    }

    #[test]
    fn the_edge_is_fixed_once_braking() {
        let mut b = SelectBrake::default();
        b.set_edge((0, 0, 0), Some(299));
        assert!(!b.needs_edge((0, 0, 0)));
        assert!(b.needs_edge((0, 0, 2)), "a wider selection looks again while cruising");
        let _ = b.limit(289, 0.0);
        assert!(matches!(b.stage, Stage::Step { .. }), "the brake holds");
        assert!(!b.needs_edge((0, 0, 2)), "not once the brake holds");
    }
}
