use lyrics_overlay_core::{
    controller::Controller,
    lyrics::Line,
    media::{corrected_position, duration_seconds, MediaEvent, MediaSnapshot},
    state::{Action, Song},
};
use std::time::{Duration, Instant};

fn snapshot(title: &str, position: f64, playing: bool, now: Instant) -> MediaSnapshot {
    MediaSnapshot {
        session_id: "player".into(),
        song: Song {
            title: title.into(),
            artist: "Artist".into(),
            duration: 200.0,
        },
        position,
        playing,
        sampled_at: now,
    }
}

#[test]
fn timeline_correction_and_limits() {
    let stamp = 133_000_000_000_000_000;
    assert_eq!(duration_seconds(0, 2_000_000_000), 200.0);
    assert_eq!(duration_seconds(100, 0), 0.0);
    assert_eq!(
        corrected_position(100_000_000, stamp, stamp + 20_000_000, 200.0, true),
        12.0
    );
    assert_eq!(
        corrected_position(100_000_000, stamp, stamp + 20_000_000, 200.0, false),
        10.0
    );
    assert_eq!(corrected_position(100_000_000, 0, stamp, 200.0, true), 10.0);
    assert_eq!(
        corrected_position(3_000_000_000, stamp, stamp, 200.0, false),
        205.0
    );
}

#[test]
fn media_updates_pause_seek_switch_and_disconnect() {
    let now = Instant::now();
    let mut c = Controller::default();
    let first = c.observe(MediaEvent::Session(snapshot("One", 10.0, true, now)));
    let Action::Search(request) = first else {
        panic!("expected search");
    };
    assert_eq!(c.position(now + Duration::from_secs(1)), 11.0);
    assert_eq!(c.position(now + Duration::from_secs(100)), 13.0);
    assert_eq!(
        c.observe(MediaEvent::Session(snapshot("One", 50.0, false, now))),
        Action::None
    );
    assert_eq!(c.position(now + Duration::from_secs(1)), 50.0);
    assert!(matches!(
        c.observe(MediaEvent::Session(snapshot("Two", 0.0, true, now))),
        Action::Search(_)
    ));
    assert_eq!(c.search.complete(&request, &[], "stale"), Action::None);
    c.observe(MediaEvent::NoSession);
    assert!(c.search.song.is_none());
    assert!(c.search.lines.is_empty());
    assert!(c.media.is_none());
}

#[test]
fn manual_and_click_sync() {
    let now = Instant::now();
    let mut c = Controller::default();
    assert!(matches!(c.manual("Manual Song".into()), Action::Search(_)));
    assert_eq!(c.observe(MediaEvent::NoSession), Action::None);
    assert_eq!(c.search.manual.as_deref(), Some("Manual Song"));
    c.observe(MediaEvent::Session(snapshot("Song", 10.0, false, now)));
    c.search.lines = vec![
        Line {
            time: 5.0,
            text: "A".into(),
        },
        Line {
            time: 12.0,
            text: "B".into(),
        },
    ];
    assert_eq!(c.active_line(now), 0);
    c.sync_line(1, now);
    assert!((c.search.offset - 2.3).abs() < 1e-9);
    assert_eq!(c.active_line(now), 1);
    assert_eq!(c.settings.saved_offset("Song", "Artist"), 2.3);
}

fn result(name: &str, duration: f64, verified: bool) -> lyrics_overlay_core::candidates::Candidate {
    lyrics_overlay_core::candidates::Candidate {
        source: "Fixture".into(),
        name: name.into(),
        artist: "Artist".into(),
        duration,
        sim: 0.95,
        verified,
        synced: [1.0, 2.0, 3.0]
            .into_iter()
            .map(|time| Line {
                time,
                text: name.into(),
            })
            .collect(),
        plain_lines: vec![],
    }
}

#[test]
fn manual_result_and_offset_never_contaminate_automatic_cache() {
    let now = Instant::now();
    let mut c = Controller::default();
    let a = snapshot("A", 0.0, true, now);
    c.observe(MediaEvent::Session(a.clone()));
    let Action::Search(req) = c.manual("B".into()) else {
        panic!("manual search")
    };
    let action = c.search.complete(&req, &[result("B", 200.0, true)], "");
    assert_eq!(c.search.lines[0].text, "B");
    assert!(!c.remember(&action));
    c.set_offset(2.5);
    assert_eq!(c.settings.saved_offset("A", "Artist"), 0.0);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cache.json");
    c.cache.save(&path).unwrap();
    let mut restarted = Controller {
        cache: lyrics_overlay_core::cache::Cache::load(&path).unwrap(),
        ..Default::default()
    };
    assert!(matches!(
        restarted.observe(MediaEvent::Session(a)),
        Action::Search(_)
    ));
    assert!(restarted.search.lines.is_empty());
}

#[test]
fn duration_arrival_invalidates_old_request_and_obeys_limit() {
    let now = Instant::now();
    let mut c = Controller::default();
    let mut a = snapshot("Video", 0.0, true, now);
    a.song.duration = 0.0;
    let Action::Search(old) = c.observe(MediaEvent::Session(a.clone())) else {
        panic!("initial search")
    };
    a.song.duration = 700.0;
    assert_eq!(c.observe(MediaEvent::Session(a.clone())), Action::None);
    assert!(c.search.message.contains("too long"));
    assert_eq!(c.search.song.as_ref().unwrap().duration, 700.0);
    assert_eq!(
        c.search.complete(&old, &[result("Video", 200.0, true)], ""),
        Action::None
    );
    assert!(c.search.lines.is_empty());
    let Action::Search(forced) = c.auto() else {
        panic!("force search")
    };
    a.song.duration = 701.0;
    assert_eq!(c.observe(MediaEvent::Session(a.clone())), Action::None);
    a.song.duration = 760.0;
    let Action::Search(new) = c.observe(MediaEvent::Session(a)) else {
        panic!("duration changed")
    };
    assert_ne!(new.generation, forced.generation);
    assert_eq!(new.song.duration, 760.0);
    assert!(c.search.forced());
}

#[test]
fn automatic_cache_requires_known_duration_and_verified_recording() {
    let now = Instant::now();
    let mut c = Controller::default();
    let a = snapshot("A", 0.0, true, now);
    let Action::Search(req) = c.observe(MediaEvent::Session(a)) else {
        panic!("search")
    };
    let weak = result("A", 200.0, false);
    let good = result("A", 200.0, true);
    assert!(!c.remember(&Action::Save(weak)));
    assert!(!c.remember(&Action::Save(result("A", 0.0, true))));
    let action = c.search.complete(&req, &[good], "");
    assert!(c.remember(&action));
    assert!(c.cache.get("A", "Artist", 200.0).is_some());
}

#[test]
fn imported_wrong_recording_is_never_reused_automatically() {
    let now = Instant::now();
    let mut controller = Controller::default();
    controller.cache.put(
        "Original Recording",
        "Artist",
        result("Unrelated Song", 200.0, true),
    );
    assert!(matches!(
        controller.observe(MediaEvent::Session(snapshot(
            "Original Recording",
            0.0,
            false,
            now,
        ))),
        Action::Search(_)
    ));
    assert!(controller.search.lines.is_empty());
    assert!(!controller.search.from_cache);
    assert!(!controller.remember(&Action::Save(result("Unrelated Song", 200.0, true))));
}

#[test]
fn duration_restart_preserves_only_same_manual_offset() {
    let now = Instant::now();
    let mut c = Controller::default();
    let mut a = snapshot("A", 0.0, false, now);
    a.song.duration = 0.0;
    c.observe(MediaEvent::Session(a.clone()));
    c.manual("B".into());
    c.set_offset(3.5);
    a.song.duration = 205.0;
    let Action::Search(req) = c.observe(MediaEvent::Session(a.clone())) else {
        panic!("expected duration restart");
    };
    assert_eq!(req.manual.as_deref(), Some("B"));
    assert_eq!(c.search.offset, 3.5);
    c.search.complete(&req, &[result("B", 205.0, true)], "");
    assert_eq!(c.search.offset, 3.5);
    assert_eq!(c.settings.saved_offset("A", "Artist"), 0.0);
    c.manual("C".into());
    assert_eq!(c.search.offset, 0.0);
    c.set_offset(4.0);
    c.auto();
    assert_eq!(c.search.offset, 0.0);
    c.manual("B".into());
    c.set_offset(5.0);
    c.observe(MediaEvent::Session(snapshot("Other", 0.0, false, now)));
    assert_eq!(c.search.offset, 0.0);
    assert!(c.search.manual.is_none());
}
