use lyrics_overlay_core::{
    cache::{Cache, CACHE_MAX},
    candidates::{build_alts, choose, rank_cmp, Candidate, RawCandidate},
    lyrics::Line,
};
use std::{cmp::Ordering, fs};

fn cand(source: &str, sim: f64, duration: f64, synced: bool, verified: bool) -> Candidate {
    Candidate {
        source: source.into(),
        name: "Song".into(),
        artist: "Artist".into(),
        duration,
        sim,
        verified,
        synced: if synced {
            [1.0, 2.0, 3.0]
                .into_iter()
                .map(|time| Line {
                    time,
                    text: format!("Line {time}"),
                })
                .collect()
        } else {
            vec![]
        },
        plain_lines: if synced {
            vec![]
        } else {
            ["a", "b", "c", "d"].into_iter().map(String::from).collect()
        },
    }
}

#[test]
fn selection_and_alternatives() {
    let candidates = vec![
        cand("Genius", 0.8, 200.0, false, false),
        cand("Megalobiz", 0.5, 0.0, true, false),
        cand("LRCLIB", 0.95, 202.0, true, true),
    ];
    let (best, note) = choose(&candidates, 200.0, false).unwrap();
    assert_eq!(best.source, "LRCLIB");
    assert!(note.is_empty());
    let alts = build_alts(Some(best), &candidates, 200.0, false);
    assert_eq!(
        alts.iter()
            .map(|(c, _)| c.source.as_str())
            .collect::<Vec<_>>(),
        ["LRCLIB", "Megalobiz", "Genius"]
    );
    assert_eq!(rank_cmp(best, &candidates[0], 200.0, false), Ordering::Less);
    assert_eq!(build_alts(Some(best), &candidates, 200.0, false).len(), 3);
}

#[test]
fn selection_thresholds_and_validation() {
    let weak = cand("weak", 0.5, 200.0, true, true);
    assert!(!choose(std::slice::from_ref(&weak), 200.0, false)
        .unwrap()
        .1
        .is_empty());
    assert!(choose(std::slice::from_ref(&weak), 200.0, true)
        .unwrap()
        .1
        .is_empty());
    let far = cand("far", 0.95, 400.0, true, true);
    assert!(choose(&[far], 200.0, false).is_none());
    let mut broken = cand("bad", 0.9, 200.0, true, true);
    broken.synced[0].time = f64::NAN;
    assert!(choose(&[broken], 200.0, false).is_none());
    let raw = RawCandidate {
        source: "test",
        name: "Song",
        artist: "Artist",
        duration: 200.0,
        sim: 0.9,
        lrc: "[00:01]One",
        plain: "a\nb\nc\nd",
        verified: true,
    };
    let c = Candidate::from_raw(raw).unwrap();
    assert!(c.synced.is_empty());
    assert_eq!(c.plain_lines.len(), 4);
}

#[test]
fn cache_roundtrip_eviction_and_replacement() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rust-cache.json");
    let mut cache = Cache::default();
    assert!(Cache::load(&path).unwrap().is_empty());
    for i in 0..=CACHE_MAX {
        cache.put(
            &format!("Track {i}"),
            "Artist",
            cand("LRCLIB", 0.95, 200.0, true, true),
        );
    }
    assert_eq!(cache.len(), CACHE_MAX);
    assert!(cache.get("Track 0", "Artist", 200.0).is_none());
    cache.save(&path).unwrap();
    let mut cache = Cache::load(&path).unwrap();
    assert!(cache.get("Track 1", "Artist", 205.0).is_some());
    assert!(cache.get("Track 1", "Artist", 300.0).is_none());
    cache.clear();
    cache.save(&path).unwrap();
    assert!(Cache::load(&path).unwrap().is_empty());
    fs::write(&path, "{broken").unwrap();
    assert!(Cache::load(&path).is_err());
}

#[test]
fn legacy_import_is_read_only() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("legacy.json");
    let json = r#"{"Track | Artist":{"source":"LRCLIB","name":"Track","artist":"Artist","duration":200.0,"sim":0.95,"times":[1,2,3],"lines":["a","b","c"],"plain_lines":[],"verified":true},"bad":{"times":[]}}"#;
    fs::write(&path, json).unwrap();
    let cache = Cache::import_legacy(&path).unwrap();
    assert_eq!(cache.len(), 1);
    assert_eq!(
        cache.get("Track", "Artist", 205.0).unwrap().synced[0].text,
        "a"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), json);
}

#[test]
fn different_lyric_payloads_are_not_duplicates() {
    let first = cand("LRCLIB", 0.95, 200.0, true, true);
    let mut second = first.clone();
    second.synced[1].time = 2.5;
    second.synced[1].text = "Different lyric".into();
    let candidates = [first.clone(), first.clone(), second.clone()];
    let alternatives = build_alts(Some(&first), &candidates, 200.0, false);
    assert_eq!(alternatives.len(), 2);
    assert_eq!(alternatives[1].0, &second);
}
