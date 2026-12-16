//! Platform-independent media snapshots and a monotonic playback clock.
#[cfg(windows)]
pub mod windows;

use crate::state::Song;
use std::time::{Duration, Instant};

pub const POLL_INTERVAL: Duration = Duration::from_millis(500);
pub const STALE_AFTER: Duration = Duration::from_secs(3);
const TICKS_PER_SECOND: f64 = 10_000_000.0;
const FILETIME_YEAR_2000: i64 = 125_911_584_000_000_000;

#[derive(Debug, Clone, PartialEq)]
pub struct MediaSnapshot {
    pub session_id: String,
    pub song: Song,
    pub position: f64,
    pub playing: bool,
    pub sampled_at: Instant,
}

impl MediaSnapshot {
    /// Same recording identity as the legacy title/artist pair, plus player identity.
    pub fn same_track(&self, other: &Self) -> bool {
        self.session_id == other.session_id
            && self.song.title == other.song.title
            && self.song.artist == other.song.artist
    }

    /// Extrapolate only from the last observation, bounded to avoid stale progress.
    pub fn position_at(&self, now: Instant) -> f64 {
        let elapsed = now
            .saturating_duration_since(self.sampled_at)
            .min(STALE_AFTER)
            .as_secs_f64();
        clamp_position(
            self.position + if self.playing { elapsed } else { 0.0 },
            self.song.duration,
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MediaEvent {
    Session(MediaSnapshot),
    NoSession,
    Unavailable(String),
}

pub fn clamp_position(position: f64, duration: f64) -> f64 {
    let position = if position.is_finite() {
        position.max(0.0)
    } else {
        0.0
    };
    if duration.is_finite() && duration > 0.0 {
        position.min(duration + 5.0)
    } else {
        position
    }
}

/// WinRT times are 100-nanosecond ticks; use wide subtraction to avoid overflow.
pub fn duration_seconds(start: i64, end: i64) -> f64 {
    ((i128::from(end) - i128::from(start)) as f64 / TICKS_PER_SECOND).max(0.0)
}

/// Correct an old Windows timeline sample only during active playback.
pub fn corrected_position(
    position_ticks: i64,
    last_updated_ticks: i64,
    now_ticks: i64,
    duration: f64,
    playing: bool,
) -> f64 {
    let mut pos = position_ticks as f64 / TICKS_PER_SECOND;
    let age = (i128::from(now_ticks) - i128::from(last_updated_ticks)) as f64 / TICKS_PER_SECOND;
    if playing
        && last_updated_ticks >= FILETIME_YEAR_2000
        && age > 0.0
        && age < (duration + 60.0).max(3600.0)
    {
        pos += age;
    }
    clamp_position(pos, duration)
}
