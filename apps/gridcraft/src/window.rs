//! Main-window geometry stored alongside the existing desktop preferences.
//!
//! STUB committed with the acceptance tests: fill in the bodies and wire it into main.rs (see the task spec).

use egui::{Pos2, Vec2, ViewportBuilder, ViewportInfo};
use serde_json::Value as Json;

#[allow(dead_code)] // stub: remove once main.rs uses it
#[derive(Clone, Copy, Default)]
pub struct WindowState {
    size: Option<Vec2>,
    position: Option<Pos2>,
    maximized: bool,
}

#[allow(dead_code, clippy::todo, unused_variables)] // stub: remove once main.rs uses it
impl WindowState {
    pub fn from_prefs(prefs: &Json) -> Self {
        todo!()
    }

    pub fn update(&mut self, info: &ViewportInfo, zoom_factor: f32) {
        todo!()
    }

    pub fn apply(&self, viewport: ViewportBuilder) -> ViewportBuilder {
        todo!()
    }

    pub fn store(&self, prefs: &mut Json) {
        todo!()
    }
}

#[cfg(test)]
mod tests;
