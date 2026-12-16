//! Monitor selection and snapping in physical desktop pixels, independent of GUI.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    fn valid(self) -> bool {
        [self.x, self.y, self.width, self.height]
            .iter()
            .all(|v| v.is_finite())
            && self.width > 0.0
            && self.height > 0.0
            && (self.x + self.width).is_finite()
            && (self.y + self.height).is_finite()
    }
    fn right(self) -> f64 {
        self.x + self.width
    }
    fn bottom(self) -> f64 {
        self.y + self.height
    }
    fn overlap(self, other: Self) -> f64 {
        (self.right().min(other.right()) - self.x.max(other.x)).max(0.0)
            * (self.bottom().min(other.bottom()) - self.y.max(other.y)).max(0.0)
    }
    fn distance(self, other: Self) -> f64 {
        let x = self.x + self.width / 2.0;
        let y = self.y + self.height / 2.0;
        (x - x.clamp(other.x, other.right())).hypot(y - y.clamp(other.y, other.bottom()))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    pub x: f64,
    pub y: f64,
}

/// Choose the display with most intersection; for a fully off-screen window,
/// choose the nearest display. Rescue an inaccessible window even with snap disabled.
/// Snap only if a window fits along that axis and lies within the threshold.
pub fn place(window: Rect, monitors: &[Rect], threshold: f64, snap: bool) -> Option<Placement> {
    if !window.valid() {
        return None;
    }
    let monitor = monitors
        .iter()
        .copied()
        .filter(|r| r.valid())
        .max_by(|a, b| {
            window
                .overlap(*a)
                .total_cmp(&window.overlap(*b))
                .then_with(|| window.distance(*b).total_cmp(&window.distance(*a)))
        })?;
    let mut x = window.x;
    let mut y = window.y;
    // A visible strip is needed to recover a window after disconnecting a monitor.
    let overlap_w = (window.right().min(monitor.right()) - window.x.max(monitor.x)).max(0.0);
    let overlap_h = (window.bottom().min(monitor.bottom()) - window.y.max(monitor.y)).max(0.0);
    let recover = overlap_w < 32.0_f64.min(window.width).min(monitor.width)
        || overlap_h < 32.0_f64.min(window.height).min(monitor.height)
        || window.y < monitor.y - 32.0;
    if recover {
        x = x.clamp(monitor.x, (monitor.right() - window.width).max(monitor.x));
        y = y.clamp(monitor.y, (monitor.bottom() - window.height).max(monitor.y));
    } else if snap && threshold.is_finite() && threshold >= 0.0 {
        if window.width <= monitor.width {
            let left = (window.x - monitor.x).abs();
            let right = (window.right() - monitor.right()).abs();
            if left <= threshold && left <= right {
                x = monitor.x;
            } else if right <= threshold {
                x = monitor.right() - window.width;
            }
        }
        if window.height <= monitor.height {
            let top = (window.y - monitor.y).abs();
            let bottom = (window.bottom() - monitor.bottom()).abs();
            if top <= threshold && top <= bottom {
                y = monitor.y;
            } else if bottom <= threshold {
                y = monitor.bottom() - window.height;
            }
        }
    }
    ((x - window.x).abs() > 0.5 || (y - window.y).abs() > 0.5).then_some(Placement { x, y })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn r(x: f64, y: f64, width: f64, height: f64) -> Rect {
        Rect {
            x,
            y,
            width,
            height,
        }
    }
    #[test]
    fn snaps_to_negative_secondary_monitor() {
        let screens = [
            r(0.0, 0.0, 1920.0, 1080.0),
            r(-1280.0, -200.0, 1280.0, 1024.0),
        ];
        assert_eq!(
            place(r(-1270.0, -192.0, 480.0, 340.0), &screens, 16.0, true),
            Some(Placement {
                x: -1280.0,
                y: -200.0
            })
        );
        assert_eq!(
            place(r(-1270.0, -192.0, 480.0, 340.0), &screens, 16.0, false),
            None
        );
    }
    #[test]
    fn right_bottom_and_rescue() {
        let screen = [r(0.0, 0.0, 1920.0, 1080.0)];
        assert_eq!(
            place(r(1430.0, 735.0, 480.0, 340.0), &screen, 16.0, true),
            Some(Placement {
                x: 1440.0,
                y: 740.0
            })
        );
        assert_eq!(
            place(r(-1600.0, 100.0, 480.0, 340.0), &screen, 16.0, false),
            Some(Placement { x: 0.0, y: 100.0 })
        );
        assert_eq!(
            place(r(500.0, 400.0, 480.0, 340.0), &screen, 16.0, true),
            None
        );
        assert_eq!(place(r(0.0, 0.0, 480.0, 340.0), &[], 16.0, true), None);
    }
    #[test]
    fn invalid_and_oversized_windows() {
        let screens = [r(0.0, 0.0, 800.0, 600.0)];
        assert_eq!(
            place(r(f64::NAN, 0.0, 480.0, 340.0), &screens, 16.0, true),
            None
        );
        assert_eq!(
            place(r(10.0, 10.0, 1000.0, 340.0), &screens, 16.0, true),
            Some(Placement { x: 10.0, y: 0.0 })
        );
    }
}
