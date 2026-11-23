//! Main-window geometry stored alongside the existing desktop preferences.
//!
//! `prefs.json` gets a `"window"` entry, `{"size": [w, h], "position": [x, y], "maximized": bool}`, in
//! native points. The bounds are the window's normal (not maximized) ones, so a window closed
//! maximized reopens maximized and restores down to where it was. Malformed values are ignored.

use egui::{Pos2, Vec2, ViewportBuilder, ViewportInfo, pos2, vec2};
use serde_json::Value as Json;

/// Largest width or height accepted for a saved window, in native points.
const MAX_SIDE: f32 = 16384.0;

#[derive(Clone, Copy, Default)]
pub struct WindowState {
    size: Option<Vec2>,
    position: Option<Pos2>,
    maximized: bool,
}

/// Two finite numbers from a JSON `[a, b]` array.
fn pair(v: Option<&Json>) -> Option<(f32, f32)> {
    let [a, b] = v?.as_array()?.as_slice() else { return None };
    let (a, b) = (a.as_f64()? as f32, b.as_f64()? as f32);
    (a.is_finite() && b.is_finite()).then_some((a, b))
}

fn valid_size(s: Vec2) -> bool {
    s.is_finite() && s.x > 0.0 && s.y > 0.0 && s.x <= MAX_SIDE && s.y <= MAX_SIDE
}

impl WindowState {
    pub fn from_prefs(prefs: &Json) -> Self {
        let Some(w) = prefs.get("window") else { return Self::default() };
        Self {
            size: pair(w.get("size")).map(|(x, y)| vec2(x, y)).filter(|s| valid_size(*s)),
            position: pair(w.get("position")).map(|(x, y)| pos2(x, y)),
            maximized: w.get("maximized").and_then(Json::as_bool).unwrap_or(false),
        }
    }

    /// Follows the root window. `info` is in UI points; `zoom_factor` turns them into native points.
    pub fn update(&mut self, info: &ViewportInfo, zoom_factor: f32) {
        if info.minimized == Some(true) || info.fullscreen == Some(true) || !zoom_factor.is_finite() || zoom_factor <= 0.0 {
            return;
        }
        self.maximized = info.maximized.unwrap_or(self.maximized);
        if self.maximized {
            return;
        }
        if let Some(size) = info.inner_rect.map(|r| r.size() * zoom_factor).filter(|s| valid_size(*s)) {
            self.size = Some(size);
        }
        if let Some(pos) = info.outer_rect.map(|r| r.min * zoom_factor).filter(|p| p.is_finite()) {
            self.position = Some(pos);
        }
    }

    pub fn apply(&self, mut viewport: ViewportBuilder) -> ViewportBuilder {
        if let Some(size) = self.size {
            viewport = viewport.with_inner_size(size);
        }
        if let Some(pos) = self.position {
            viewport = viewport.with_position(pos);
        }
        viewport.with_maximized(self.maximized)
    }

    pub fn store(&self, prefs: &mut Json) {
        if let Some(obj) = prefs.as_object_mut() {
            obj.insert(
                "window".into(),
                serde_json::json!({
                    "size": self.size.map(|s| [s.x, s.y]),
                    "position": self.position.map(|p| [p.x, p.y]),
                    "maximized": self.maximized,
                }),
            );
        }
    }
}

#[cfg(test)]
mod tests;
