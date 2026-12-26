use eframe::egui::{self, Rect, Vec2, pos2, vec2};
use std::time::Duration;
use winit::{dpi::PhysicalPosition, window::Window};

/// Keep the original logical coordinates readable by older widget releases.
/// The extra scale disambiguates monitors with different pixel densities.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Position {
    pub points: [f32; 2],
    pub scale: Option<f32>,
}

impl Position {
    fn checked(points: [f32; 2], scale: Option<f32>) -> Option<Self> {
        let factor = scale.unwrap_or(1.);
        // Reject the minimized-window sentinel even in scaled coordinates.
        if !(0.25..=16.).contains(&factor)
            || points.iter().any(|v| !v.is_finite() || v.abs() >= 32000.)
            || points.map(|v| (v * factor).round()) == [-32000.; 2]
        {
            return None;
        }
        Some(Self { points, scale })
    }

    pub fn from_json(json: &serde_json::Value) -> Option<Self> {
        let points = serde_json::from_value(json["position"].clone()).ok()?;
        let scale = json["position_scale"].as_f64().map(|n| n as f32);
        Self::checked(points, scale)
    }

    pub fn capture(input: &egui::InputState) -> Option<Self> {
        let view = input.viewport();
        let rect = view.outer_rect?;
        if view.minimized == Some(true) || !rect.is_positive() || !rect.is_finite() {
            return None;
        }
        let scale = view.native_pixels_per_point?;
        let pixels = (rect.min * input.pixels_per_point()).round();
        Self::checked([pixels.x / scale, pixels.y / scale], Some(scale))
    }

    // For older files without a scale, try the scale of the candidate screen.
    fn target(self, screen: Rect, scale: f32, size: Vec2) -> Option<egui::Pos2> {
        let origin = (pos2(self.points[0], self.points[1]) * self.scale.unwrap_or(scale)).round();
        let size = size * scale;
        let visible = screen.intersect(Rect::from_min_size(origin, size));
        (visible.width() >= size.x.min(64.) && visible.height() >= size.y.min(32.))
            .then_some(origin)
    }

    pub fn restore(self, window: &Window, size: Vec2) {
        // An unplugged screen should leave the desktop's default placement intact.
        for monitor in window.available_monitors() {
            let p = monitor.position();
            let s = monitor.size();
            let bounds = Rect::from_min_size(
                pos2(p.x as f32, p.y as f32),
                vec2(s.width as f32, s.height as f32),
            );
            if let Some(pos) = self.target(bounds, monitor.scale_factor() as f32, size) {
                window.set_outer_position(PhysicalPosition::new(pos.x, pos.y));
                break;
            }
        }
    }
}

pub fn save_delay(cpu: Option<f64>) -> Duration {
    let load = cpu.filter(|v| v.is_finite()).unwrap_or(40.).clamp(0., 100.);
    Duration::from_millis(300 + (4. * load).round() as u64)
}

// Keep a toolbar reachable when a larger layout opens at a screen edge.
// Only run on layout changes, so deliberate multi-monitor moves are untouched.
fn adjusted_axis(start: i32, extent: u32, at: i32, old: u32, new: u32) -> i32 {
    let end = i64::from(start) + i64::from(extent);
    let limit = (end - i64::from(new)).max(i64::from(start));
    if (i64::from(at) + i64::from(old) - end).abs() <= 2 {
        limit as i32
    } else {
        i64::from(at).clamp(i64::from(start), limit) as i32
    }
}

pub fn fit_layout(window: &Window, size: Vec2) {
    let (Some(monitor), Ok(pos)) = (window.current_monitor(), window.outer_position()) else {
        return;
    };
    let origin = monitor.position();
    let bounds = monitor.size();
    let old = window.outer_size();
    let scale = window.scale_factor() as f32;
    let target = PhysicalPosition::new(
        adjusted_axis(
            origin.x,
            bounds.width,
            pos.x,
            old.width,
            (size.x * scale).round() as u32,
        ),
        adjusted_axis(
            origin.y,
            bounds.height,
            pos.y,
            old.height,
            (size.y * scale).round() as u32,
        ),
    );
    if target != pos {
        window.set_outer_position(target);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keep_controls_visible_at_screen_edges_when_opening_the_editor() {
        assert_eq!(adjusted_axis(0, 3840, 3360, 480, 1080), 2760);
        assert_eq!(adjusted_axis(-3840, 3840, -1080, 1080, 480), -480);
        assert_eq!(adjusted_axis(0, 2160, 1800, 200, 618), 1542);
        assert_eq!(adjusted_axis(0, 2160, 500, 200, 618), 500);
    }
    #[test]
    fn minimized_and_unknown_positions_do_not_replace_the_last_sample() {
        let mut input = egui::InputState::default();
        let id = input.raw.viewport_id;
        assert_eq!(Position::capture(&input), None);
        let view = input.raw.viewports.get_mut(&id).unwrap();
        view.native_pixels_per_point = Some(1.);
        view.outer_rect = Some(Rect::from_min_size(pos2(40., -500.), vec2(640., 80.)));
        assert_eq!(Position::capture(&input).unwrap().points, [40., -500.]);
        input.raw.viewports.get_mut(&id).unwrap().minimized = Some(true);
        assert_eq!(Position::capture(&input), None);
    }

    #[test]
    fn negative_position_and_mixed_dpi() {
        let pos = Position::checked([-1500., 50.], Some(2.)).unwrap();
        let screen = Rect::from_min_size(pos2(-3840., 0.), vec2(3840., 2160.));
        let size = vec2(960., 280.);
        assert_eq!(pos.target(screen, 1.25, size), Some(pos2(-3000., 100.)));
        let primary = screen.translate(vec2(3840., 0.));
        assert_eq!(pos.target(primary, 1., size), None);
    }

    #[test]
    fn old_position_and_invalid_samples() {
        let pos = Position::from_json(&serde_json::json!({"position":[-800., 40.]})).unwrap();
        let screen = Rect::from_min_size(pos2(-1920., 0.), vec2(1920., 1080.));
        assert_eq!(
            pos.target(screen, 1.5, vec2(400., 80.)),
            Some(pos2(-1200., 60.))
        );
        assert!(Position::checked([-16000.; 2], Some(2.)).is_none());
        assert!(Position::checked([f32::NAN, 0.], None).is_none());
        assert!(Position::checked([0.; 2], Some(0.)).is_none());
    }

    #[test]
    fn bounded_delay_under_load() {
        assert_eq!(save_delay(Some(-1.)).as_millis(), 300);
        assert_eq!(save_delay(Some(150.)).as_millis(), 700);
        assert_eq!(save_delay(Some(f64::NAN)), save_delay(None));
        assert!(save_delay(Some(20.)) < save_delay(Some(80.)));
    }
}
