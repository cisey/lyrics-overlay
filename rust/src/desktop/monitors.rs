//! Convert eframe logical points to physical desktop pixels for display selection.
use eframe::egui::{self, ViewportCommand};
use lyrics_overlay_core::geometry::{place, Rect};
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct MonitorTracker {
    last_rect: Option<Rect>,
    changed_at: Option<Instant>,
    last_scan: Option<Instant>,
    screens: Vec<Rect>,
}

impl MonitorTracker {
    pub fn update(&mut self, ctx: &egui::Context, snap: bool) {
        let Some(rect) = ctx.input(|i| i.viewport().outer_rect) else {
            return;
        };
        let scale = f64::from(ctx.pixels_per_point());
        if !scale.is_finite() || scale <= 0.0 {
            return;
        }
        let physical = Rect {
            x: f64::from(rect.min.x) * scale,
            y: f64::from(rect.min.y) * scale,
            width: f64::from(rect.width()) * scale,
            height: f64::from(rect.height()) * scale,
        };
        let now = Instant::now();
        let moved = self.last_rect != Some(physical);
        if moved {
            self.last_rect = Some(physical);
            self.changed_at = Some(now);
        }
        let due = self
            .last_scan
            .is_none_or(|t| now.duration_since(t) >= Duration::from_secs(5));
        let settled = self
            .changed_at
            .is_some_and(|t| now.duration_since(t) >= Duration::from_millis(250));
        if ctx.input(|i| i.pointer.any_down()) || (!settled && !due) {
            return;
        }
        if self.changed_at.is_some() && !settled {
            return;
        }
        if due || settled {
            self.last_scan = Some(now);
            // Failed enumeration leaves placement unchanged rather than guessing coordinates.
            self.screens = display_info::DisplayInfo::all()
                .map(|displays| {
                    displays
                        .iter()
                        .map(|d| Rect {
                            x: f64::from(d.x),
                            y: f64::from(d.y),
                            width: f64::from(d.width),
                            height: f64::from(d.height),
                        })
                        .collect()
                })
                .unwrap_or_default();
        }
        self.changed_at = None;
        if let Some(target) = place(physical, &self.screens, 16.0 * scale, snap && settled) {
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(egui::pos2(
                (target.x / scale) as f32,
                (target.y / scale) as f32,
            )));
        }
    }
}
