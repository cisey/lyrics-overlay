//! Pure media clock and live-line index calculations.

/// Extrapolate a media position from a monotonic elapsed time.
pub fn song_clock(position: f64, elapsed: f64, playing: bool) -> f64 {
    position + if playing { elapsed.max(0.0) } else { 0.0 }
}

/// Return the last line at or before the playback position, plus scroll offset.
/// Times must be sorted. -1 represents a position before the first line.
///
///     use lyrics_overlay_core::playback::clamped_index;
///     assert_eq!(clamped_index(&[10.0, 20.0, 30.0], 25.0, 0), 1);
pub fn clamped_index(times: &[f64], position: f64, scroll: isize) -> isize {
    if times.is_empty() || position.is_nan() {
        return -1;
    }
    let current = times.partition_point(|t| *t <= position) as isize - 1;
    current
        .saturating_add(scroll)
        .clamp(-1, times.len() as isize - 1)
}
