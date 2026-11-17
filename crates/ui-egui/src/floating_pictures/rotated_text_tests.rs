//! Rotated metafile text runs on screen: which runs are kept, and where and at what angle each
//! one is drawn (`run_placement`).

use super::*;

fn text(t: &str, angle: f32) -> Item {
    Item::Text { origin: [0.5, 0.5], size: 0.1, angle, text: t.to_string(), face: String::new(), bold: false, italic: false, color: [0, 0, 0] }
}

fn run(angle: f32) -> TextRun {
    TextRun { origin: [0.5, 0.5], size: 0.1, angle, text: "Ab".to_string(), color: [0, 0, 0], clip: None }
}

fn frame() -> egui::Rect {
    egui::Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(200.0, 100.0))
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn rotated_runs_are_kept_with_their_angle_and_blank_runs_are_dropped() {
    let runs = text_runs(vec![text("flat", 0.0), text("tilted", 45.0), text("   ", 90.0), text("up", -90.0)]);
    let got: Vec<(&str, f32)> = runs.iter().map(|r| (r.text.as_str(), r.angle)).collect();
    assert_eq!(got, vec![("flat", 0.0), ("tilted", 45.0), ("up", -90.0)]);
}

/// Frame (10, 20) 200 x 100, origin (0.5, 0.5), size 0.1: baseline origin B = (110, 70), size
/// 10 px; the galley's top-left sits 0.9 em (9 px) from B along the run's "up" direction, and
/// egui's rotation is the negated counter-clockwise angle.
#[test]
fn run_placement_rotates_about_the_baseline_origin() {
    let cases: [(f32, [f32; 2], f32); 4] = [
        (0.0, [110.0, 61.0], 0.0),
        (90.0, [101.0, 70.0], -std::f32::consts::FRAC_PI_2),
        (180.0, [110.0, 79.0], -std::f32::consts::PI),
        (-90.0, [119.0, 70.0], std::f32::consts::FRAC_PI_2),
    ];
    for (angle, pos, rot) in cases {
        let Some((p, size, r)) = run_placement(frame(), &run(angle)) else {
            panic!("angle {angle}: no placement");
        };
        assert!(close(p.x, pos[0]) && close(p.y, pos[1]), "angle {angle}: top-left {p:?}, want {pos:?}");
        assert!(close(size, 10.0), "angle {angle}: size {size}");
        assert!(close(r, rot), "angle {angle}: rotation {r}, want {rot}");
    }
}

#[test]
fn run_placement_refuses_what_cannot_be_drawn() {
    assert_eq!(run_placement(frame(), &run(f32::NAN)), None, "NaN angle");
    let mut tiny = run(0.0);
    tiny.size = 0.001; // 0.1 px: below the 1 px floor paint_run already applies
    assert_eq!(run_placement(frame(), &tiny), None, "too small");
    let mut lost = run(0.0);
    lost.origin = [f32::INFINITY, 0.5];
    assert_eq!(run_placement(frame(), &lost), None, "non-finite origin");
}
