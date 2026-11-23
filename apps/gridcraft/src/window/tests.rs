//! Main-window geometry kept in prefs.json (ported from storytold/gridcraft#1730 by TheRenegadeDev).

#![allow(clippy::unwrap_used)]
use super::*;
use egui::{Rect, pos2, vec2};
use serde_json::json;

fn normal() -> ViewportInfo {
    ViewportInfo {
        inner_rect: Some(Rect::from_min_size(pos2(-1200.0, 180.0), vec2(1100.0, 700.0))),
        outer_rect: Some(Rect::from_min_size(pos2(-1208.0, 150.0), vec2(1116.0, 738.0))),
        maximized: Some(false),
        ..Default::default()
    }
}

#[test]
fn geometry_survives_the_preferences_round_trip() {
    let mut state = WindowState::default();
    state.update(&normal(), 1.0);
    let mut prefs = serde_json::to_value(gridcraft_engine::Prefs::default()).unwrap();
    state.store(&mut prefs);
    let saved = serde_json::to_vec(&prefs).unwrap();
    let loaded: Json = serde_json::from_slice(&saved).unwrap();
    assert!(serde_json::from_value::<gridcraft_engine::Prefs>(loaded.clone()).is_ok());
    let viewport = WindowState::from_prefs(&loaded).apply(ViewportBuilder::default());
    assert_eq!(viewport.inner_size, Some(vec2(1100.0, 700.0)));
    assert_eq!(viewport.position, Some(pos2(-1208.0, 150.0)));
}

#[test]
fn maximized_and_minimized_windows_keep_the_normal_bounds() {
    let mut state = WindowState::default();
    state.update(&normal(), 1.0);
    state.update(
        &ViewportInfo { inner_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1920.0, 1080.0))), maximized: Some(true), ..Default::default() },
        1.0,
    );
    state.update(&ViewportInfo { inner_rect: Some(Rect::ZERO), minimized: Some(true), maximized: Some(false), ..Default::default() }, 1.0);
    let mut prefs = json!({});
    state.store(&mut prefs);
    let viewport = WindowState::from_prefs(&prefs).apply(ViewportBuilder::default());
    assert_eq!(viewport.inner_size, Some(vec2(1100.0, 700.0)));
    assert_eq!(viewport.position, Some(pos2(-1208.0, 150.0)));
    assert_eq!(viewport.maximized, Some(true));
}

#[test]
fn malformed_geometry_keeps_the_default_window() {
    let prefs = json!({"window": {"size": [-1, 0], "position": [1e99, 0], "maximized": "yes"}});
    let viewport = WindowState::from_prefs(&prefs).apply(ViewportBuilder::default().with_inner_size([1440.0, 900.0]));
    assert_eq!(viewport.inner_size, Some(vec2(1440.0, 900.0)));
    assert_eq!(viewport.position, None);
}

#[test]
fn interface_scale_does_not_shrink_saved_native_bounds() {
    let mut info = normal();
    info.inner_rect = info.inner_rect.map(|r| Rect::from_min_max(r.min * 0.5, r.max * 0.5));
    info.outer_rect = info.outer_rect.map(|r| Rect::from_min_max(r.min * 0.5, r.max * 0.5));
    let mut state = WindowState::default();
    state.update(&info, 2.0);
    let mut prefs = json!({});
    state.store(&mut prefs);
    let viewport = WindowState::from_prefs(&prefs).apply(ViewportBuilder::default());
    assert_eq!(viewport.inner_size, Some(vec2(1100.0, 700.0)));
    assert_eq!(viewport.position, Some(pos2(-1208.0, 150.0)));
}
