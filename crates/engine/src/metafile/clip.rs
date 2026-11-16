//! Rectangle regions and clip paths for the device context ([MS-EMF] §2.3.2).
//!
//! The clip is a rectangle region (`Dc::clip`, emitted as `Item::Clip`) plus a list of path
//! shapes (`Dc::clip_paths`, emitted as `Item::ClipPath`) that must all contain a point.
//! `EMR_SELECTCLIPPATH` (§2.3.2.5) with `RGN_COPY` replaces the whole clip with the path; with
//! `RGN_AND` it adds the path to the list. `RGN_OR`, `RGN_XOR` and `RGN_DIFF` are approximated:
//! the path's bounding box is combined into the rectangle region as a rectangle of that mode, and
//! the shape list is unchanged. `EMR_EXTSELECTCLIPRGN` with `RGN_COPY` drops the clip paths.
use super::{ClipShape, IDENTITY, Interp, PathBuf, i32_at, u32_at};

type Rect = [f32; 4];
const MAX_RECTS: usize = 4096;
const PICTURE: Rect = [0.0, 0.0, 1.0, 1.0];

fn overlap([x, y, w, h]: Rect, [a, b, c, d]: Rect) -> Option<Rect> {
    let (l, t, r, b) = (x.max(a), y.max(b), (x + w).min(a + c), (y + h).min(b + d));
    (r > l && b > t).then_some([l, t, r - l, b - t])
}

/// Splits `a` around the intersection, leaving at most four disjoint pieces.
fn subtract(a: Rect, b: Rect) -> Vec<Rect> {
    let Some([l, t, w, h]) = overlap(a, b) else { return vec![a] };
    let [x, y, aw, ah] = a;
    [[x, y, aw, t - y], [x, t + h, aw, y + ah - t - h], [x, t, l - x, h], [l + w, t, x + aw - l - w, h]]
        .into_iter()
        .filter(|r| r[2] > 0.0 && r[3] > 0.0)
        .collect()
}

/// Once a result exceeds the complexity limit, retain only its bounding box. Keep extending
/// that box rather than resuming splitting: hostile regions cannot grow an unbounded list.
#[derive(Default)]
struct Region {
    rects: Vec<Rect>,
    bounds: Option<Rect>,
    collapsed: bool,
}
impl Region {
    fn push(&mut self, r: Rect) {
        if r[2] <= 0.0 || r[3] <= 0.0 {
            return;
        }
        let bounds = match self.bounds {
            None => r,
            Some([x, y, w, h]) => {
                let (l, t) = (x.min(r[0]), y.min(r[1]));
                [l, t, (x + w).max(r[0] + r[2]) - l, (y + h).max(r[1] + r[3]) - t]
            }
        };
        self.bounds = Some(bounds);
        if self.collapsed || self.rects.len() == MAX_RECTS {
            self.collapsed = true;
            self.rects.clear();
            self.rects.push(bounds);
        } else {
            self.rects.push(r);
        }
    }
    fn finish(mut self) -> Vec<Rect> {
        self.rects.sort_by(|a, b| a.iter().zip(b).map(|(a, b)| a.total_cmp(b)).find(|c| !c.is_eq()).unwrap_or(std::cmp::Ordering::Equal));
        self.rects
    }
}

fn difference(a: &[Rect], b: &[Rect]) -> Vec<Rect> {
    let mut result = Region::default();
    for &r in a {
        let mut pieces = vec![r];
        for &cut in b {
            let mut next = Region::default();
            for p in pieces {
                for part in subtract(p, cut) {
                    next.push(part);
                }
            }
            pieces = next.finish();
        }
        for p in pieces {
            result.push(p);
        }
    }
    result.finish()
}

impl Region {
    fn insert(&mut self, r: Rect) {
        if self.collapsed {
            self.push(r);
            return;
        }
        let pieces = difference(&[r], &self.rects);
        // A bounded difference may have replaced many pieces with their bounding box.
        // If that box crosses existing pieces, collapse the whole union to keep it disjoint.
        if pieces.iter().any(|&p| self.rects.iter().any(|&a| overlap(p, a).is_some())) {
            self.collapsed = true;
            self.push(r);
        } else {
            for p in pieces {
                self.push(p);
            }
        }
    }
}

fn union(a: &[Rect], b: &[Rect]) -> Vec<Rect> {
    let mut result = Region::default();
    for &r in a {
        result.push(r);
    }
    for &r in b {
        result.insert(r);
    }
    result.finish()
}

fn combine(a: Option<Vec<Rect>>, b: Vec<Rect>, mode: u32) -> Option<Vec<Rect>> {
    match mode {
        5 => Some(b),
        1 => match a {
            None => Some(b),
            Some(a) => {
                let mut result = Region::default();
                for r in a {
                    for &s in &b {
                        if let Some(r) = overlap(r, s) {
                            result.push(r);
                        }
                    }
                }
                Some(result.finish())
            }
        },
        2 => a.map(|a| union(&a, &b)),
        4 => Some(difference(a.as_deref().unwrap_or(&[PICTURE]), &b)),
        3 => {
            let a = a.as_deref().unwrap_or(&[PICTURE]);
            Some(union(&difference(a, &b), &difference(&b, a)))
        }
        _ => a,
    }
}

impl Interp {
    pub(super) fn emit_clip(&mut self) {
        if self.dc.clip != self.emitted_clip {
            self.emitted_clip.clone_from(&self.dc.clip);
            self.push_item(super::Item::Clip(self.dc.clip.clone()));
        }
        if self.dc.clip_paths != self.emitted_clip_paths {
            self.emitted_clip_paths.clone_from(&self.dc.clip_paths);
            self.items.push(super::Item::ClipPath(self.dc.clip_paths.clone()));
        }
    }

    /// EMR_SELECTCLIPPATH: `path` (already picture-relative) combined into the clip by `mode`.
    /// A path without points, or an unknown mode, changes nothing.
    pub(super) fn select_clip_path(&mut self, path: PathBuf, mode: u32) {
        let subpaths: Vec<Vec<[f32; 2]>> = path
            .figures
            .into_iter()
            .map(|(f, _)| f.into_iter().filter(|p| p[0].is_finite() && p[1].is_finite()).collect::<Vec<_>>())
            .filter(|f| !f.is_empty())
            .collect();
        let Some(bounds) = bounding_box(&subpaths) else { return };
        let shape = ClipShape { subpaths, even_odd: self.dc.even_odd };
        match mode {
            5 => {
                self.dc.clip = None;
                self.dc.clip_paths = vec![shape];
            }
            1 => self.dc.clip_paths.push(shape),
            2..=4 => {
                let rects = if bounds[2] > 0.0 && bounds[3] > 0.0 { vec![bounds] } else { Vec::new() };
                self.dc.clip = combine(self.dc.clip.take(), rects, mode);
            }
            _ => {}
        }
    }

    fn mapped_clip_rect(&self, [l, t, r, b]: [f64; 4], device: bool) -> Option<Rect> {
        let transform = if device { IDENTITY } else { self.dc.transform() };
        let corners = [[l, t], [r, t], [r, b], [l, b]].map(|p| self.rel(&transform, p));
        if !corners.iter().flatten().all(|v| v.is_finite()) {
            return None;
        }
        let (mut left, mut top, mut right, mut bottom) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for [x, y] in corners {
            left = left.min(x);
            top = top.min(y);
            right = right.max(x);
            bottom = bottom.max(y);
        }
        let rect = [left, top, right - left, bottom - top];
        rect.iter().all(|v| v.is_finite()).then_some(rect)
    }

    pub(super) fn clip_rect(&mut self, rect: [f64; 4], intersect: bool) -> Option<()> {
        let r = self.mapped_clip_rect(rect, false)?;
        let rects = if r[2] > 0.0 && r[3] > 0.0 { vec![r] } else { Vec::new() };
        self.dc.clip = combine(self.dc.clip.take(), rects, if intersect { 1 } else { 4 });
        Some(())
    }

    pub(super) fn select_clip_region(&mut self, record: &[u8]) -> Option<()> {
        let size = u32_at(record, 8)? as usize;
        let mode = u32_at(record, 12)?;
        if !(1..=5).contains(&mode) {
            return None;
        }
        if size == 0 {
            if mode == 5 {
                self.dc.clip = None;
                self.dc.clip_paths.clear();
            }
            return Some(());
        }
        let data = record.get(16..16usize.checked_add(size)?)?;
        if u32_at(data, 0)? != 32 || u32_at(data, 4)? != 1 {
            return None;
        }
        let count = u32_at(data, 8)? as usize;
        let bytes = count.checked_mul(16)?;
        if u32_at(data, 12)? as usize != bytes || 32usize.checked_add(bytes)? != data.len() {
            return None;
        }
        let mut region = Region::default();
        for i in 0..count {
            let at = 32 + i * 16;
            let rect = [0, 4, 8, 12].map(|j| i32_at(data, at + j).map(f64::from));
            let [Some(l), Some(t), Some(r), Some(b)] = rect else { return None };
            let r = self.mapped_clip_rect([l, t, r, b], true)?;
            if r[2] > 0.0 && r[3] > 0.0 {
                // Normalize overlaps as well as reversed coordinates in input regions.
                region.insert(r);
            }
        }
        if mode == 5 {
            self.dc.clip_paths.clear();
        }
        self.dc.clip = combine(self.dc.clip.take(), region.finish(), mode);
        Some(())
    }
}

/// The bounding box [x, y, w, h] of every point; `None` without points.
pub(super) fn bounding_box(subpaths: &[Vec<[f32; 2]>]) -> Option<Rect> {
    let mut pts = subpaths.iter().flatten();
    let first = pts.next()?;
    let (mut l, mut t, mut r, mut b) = (first[0], first[1], first[0], first[1]);
    for p in pts {
        l = l.min(p[0]);
        t = t.min(p[1]);
        r = r.max(p[0]);
        b = b.max(p[1]);
    }
    let rect = [l, t, r - l, b - t];
    rect.iter().all(|v| v.is_finite()).then_some(rect)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(rects: &[Rect]) -> f32 {
        rects.iter().map(|r| r[2] * r[3]).sum()
    }

    #[test]
    fn region_boolean_operations_are_disjoint() {
        let a = vec![[0.0, 0.0, 2.0, 2.0]];
        let b = vec![[1.0, 1.0, 2.0, 2.0]];
        for (mode, expected) in [(1, 1.0), (2, 7.0), (3, 6.0), (4, 3.0), (5, 4.0)] {
            let result = combine(Some(a.clone()), b.clone(), mode).unwrap();
            assert_eq!(area(&result), expected);
            for (i, &r) in result.iter().enumerate() {
                assert!(result.iter().skip(i + 1).all(|&s| overlap(r, s).is_none()));
            }
        }
        assert_eq!(combine(None, b, 2), None);
    }

    #[test]
    fn complex_regions_collapse_to_bounding_box() {
        let mut r = Region::default();
        for i in 0..MAX_RECTS + 10 {
            r.push([i as f32 * 2.0, 0.0, 1.0, 1.0]);
        }
        assert_eq!(r.finish(), vec![[0.0, 0.0, ((MAX_RECTS + 9) * 2 + 1) as f32, 1.0]]);
    }

    #[test]
    fn logical_clips_bound_all_transformed_corners_and_emit_only_before_drawing() {
        let mut it = Interp::new([0.0, 0.0, 100.0, 100.0]);
        it.dc.world = [1.0, 1.0, -1.0, 1.0, 0.0, 0.0];
        it.clip_rect([20.0, 10.0, 0.0, 0.0], true).unwrap();
        assert!(it.items.is_empty());
        it.emit_clip();
        assert_eq!(it.dc.clip, Some(vec![[-0.1, 0.0, 0.3, 0.3]]));
        it.emit_clip();
        assert_eq!(it.items.len(), 1);
    }

    #[test]
    fn malformed_regions_leave_clip_unchanged() {
        let mut it = Interp::new([0.0, 0.0, 100.0, 100.0]);
        it.clip_rect([0.0, 0.0, 50.0, 50.0], true).unwrap();
        let before = it.dc.clip.clone();
        let mut record = vec![0u8; 64];
        record[8..12].copy_from_slice(&48u32.to_le_bytes());
        record[12..16].copy_from_slice(&5u32.to_le_bytes());
        record[16..20].copy_from_slice(&32u32.to_le_bytes());
        record[20..24].copy_from_slice(&1u32.to_le_bytes());
        record[24..28].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(it.select_clip_region(&record).is_none());
        assert_eq!(it.dc.clip, before);
    }
}
