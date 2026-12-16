use lyrics_overlay_core::{
    cache::Cache,
    candidates::Candidate,
    lyrics::Line,
    settings::{Settings, MAX_OFFSETS},
    state::{Action, SearchKind, SearchRequest, SearchState, Song},
};
use std::fs;

fn song(title: &str, duration: f64) -> Song {
    Song {
        title: title.into(),
        artist: "Artist".into(),
        duration,
    }
}
fn cand(source: &str) -> Candidate {
    Candidate {
        source: source.into(),
        name: "Song".into(),
        artist: "Artist".into(),
        duration: 200.0,
        sim: 0.95,
        verified: true,
        synced: [1.0, 2.0, 3.0]
            .into_iter()
            .map(|time| Line {
                time,
                text: format!("Line {time}"),
            })
            .collect(),
        plain_lines: vec![],
    }
}
fn request(a: Action) -> SearchRequest {
    if let Action::Search(r) = a {
        r
    } else {
        panic!("expected search")
    }
}

#[test]
fn stale_and_duplicate_workers_are_ignored() {
    let mut s = SearchState::default();
    let (settings, cache) = (Settings::default(), Cache::default());
    let old = request(s.start(song("Old", 200.0), None, false, &settings, &cache));
    let new = request(s.start(song("New", 200.0), None, false, &settings, &cache));
    assert_eq!(s.complete(&old, &[cand("Old")], ""), Action::None);
    assert!(s.lines.is_empty());
    assert!(matches!(
        s.complete(&new, &[cand("New")], ""),
        Action::Save(_)
    ));
    assert_eq!(s.complete(&new, &[cand("Duplicate")], ""), Action::None);
    assert_eq!(s.source, "New");
}

#[test]
fn deep_search_preserves_manual_and_runs_once() {
    let mut s = SearchState::default();
    let (settings, cache) = (Settings::default(), Cache::default());
    let quick = request(s.start(
        song("", 0.0),
        Some("Manual Song".into()),
        false,
        &settings,
        &cache,
    ));
    s.complete(&quick, &[cand("LRCLIB")], "");
    let deep = request(s.next_result());
    assert_eq!(deep.kind, SearchKind::Deep);
    assert_eq!(deep.manual.as_deref(), Some("Manual Song"));
    assert_eq!(s.next_result(), Action::None);
    assert!(matches!(
        s.complete(&deep, &[cand("NetEase")], ""),
        Action::Save(_)
    ));
    assert_eq!(s.source, "NetEase");
    assert_eq!(s.next_result(), Action::None);
    assert_eq!(s.note, "no other results found");
}

#[test]
fn duration_guard_cache_and_auto() {
    let mut s = SearchState::default();
    let mut settings = Settings::default();
    let mut cache = Cache::default();
    settings.remember_offset("Song", "Artist", 0.5);
    cache.put("Song", "Artist", cand("LRCLIB"));
    assert_eq!(
        s.start(song("Long", 750.0), None, false, &settings, &cache),
        Action::None
    );
    assert!(s.message.contains("too long"));
    assert!(matches!(
        s.start(song("Long", 750.0), None, true, &settings, &cache),
        Action::Search(_)
    ));
    assert_eq!(
        s.start(song("Song", 200.0), None, false, &settings, &cache),
        Action::None
    );
    assert!(s.from_cache);
    assert_eq!(s.offset, 0.5);
    assert!(matches!(
        s.start(song("Song", 200.0), None, true, &settings, &cache),
        Action::Search(_)
    ));
    assert!(!s.from_cache);
    s.adjust_offset(-0.5);
    assert_eq!(s.offset, 0.0);
    s.browse(2, 10.0);
    s.tick(17.99);
    assert_eq!(s.scroll, 2);
    s.tick(18.0);
    assert_eq!(s.scroll, 0);
}

#[test]
fn settings_import_limits_and_atomic_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let old = dir.path().join("python.json");
    let new = dir.path().join("rust.json");
    let json = r#"{"theme":"neon","opacity":80,"font_size":99,"x":-1920,"width":100,"extra":"keep","offsets":{"Song | Artist":1.2}}"#;
    fs::write(&old, json).unwrap();
    let mut s = Settings::import_legacy(&old).unwrap();
    assert_eq!(s.appearance().theme, "neon");
    assert_eq!(s.appearance().opacity, 80.0);
    assert_eq!(s.appearance().font_size, 34);
    assert_eq!(s.geometry().x, Some(-1920));
    assert_eq!(s.geometry().width, 300);
    assert_eq!(s.saved_offset("Song", "Artist"), 1.2);
    for i in 0..=MAX_OFFSETS {
        s.remember_offset(&format!("Song {i}"), "Artist", 0.5);
    }
    assert_eq!(s.saved_offset("Song 0", "Artist"), 0.0);
    s.remember_offset("Song 1", "Artist", 0.0);
    assert_eq!(s.saved_offset("Song 1", "Artist"), 0.0);
    s.save(&new).unwrap();
    s.save(&new).unwrap();
    let restored = Settings::load(&new).unwrap();
    assert_eq!(restored.appearance(), s.appearance());
    assert_eq!(
        restored.saved_offset(&format!("Song {MAX_OFFSETS}"), "Artist"),
        0.5
    );
    let value: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&new).unwrap()).unwrap();
    assert_eq!(value["extra"], "keep");
    assert_eq!(fs::read_to_string(&old).unwrap(), json);
    fs::write(&new, "{").unwrap();
    assert!(Settings::load(&new).is_err());
}

#[test]
fn next_does_not_skip_first_rejected_alternative() {
    let mut s = SearchState::default();
    let (settings, cache) = (Settings::default(), Cache::default());
    let quick = request(s.start(song("Song", 200.0), None, false, &settings, &cache));
    let mut first = cand("First");
    first.duration = 500.0;
    let mut second = cand("Second");
    second.duration = 600.0;
    assert_eq!(s.complete(&quick, &[first, second], ""), Action::None);
    assert!(s.lines.is_empty());
    assert!(matches!(s.next_result(), Action::Save(_)));
    assert_eq!(s.source, "First");
}

#[test]
fn next_deep_keeps_same_metadata_with_different_timing() {
    let mut s = SearchState::default();
    let (settings, cache) = (Settings::default(), Cache::default());
    let quick = request(s.start(song("Song", 200.0), None, false, &settings, &cache));
    let first = cand("LRCLIB");
    let mut second = first.clone();
    second.synced[1].time = 2.5;
    second.synced[1].text = "Different lyric".into();
    s.complete(&quick, std::slice::from_ref(&first), "");
    let deep = request(s.next_result());
    s.complete(&deep, &[first, second.clone()], "");
    assert_eq!(s.alternatives.len(), 2);
    assert_eq!(s.lines, second.synced);
}
