//! Offline executable smoke test. Never opens the user's profile, network or GUI.
use crate::{
    cache::Cache,
    candidates::{Candidate, RawCandidate},
    controller::Controller,
    media::{MediaEvent, MediaSnapshot},
    state::{Action, Song},
};
use serde_json::json;
use std::{
    fs::OpenOptions,
    io::{self, Write},
    path::Path,
    time::Instant,
};

fn require(condition: bool, message: &str) -> io::Result<()> {
    if condition {
        Ok(())
    } else {
        Err(io::Error::other(message))
    }
}

fn request(action: Action) -> io::Result<crate::state::SearchRequest> {
    match action {
        Action::Search(request) => Ok(request),
        _ => Err(io::Error::other("expected search request")),
    }
}

fn fixture(name: &str) -> io::Result<Candidate> {
    Candidate::from_raw(RawCandidate {
        source: "self-test",
        name,
        artist: "Fixture Artist",
        duration: 200.0,
        sim: 1.0,
        lrc: "[00:01]One\n[00:02]Two\n[00:03]Three",
        plain: "",
        verified: true,
    })
    .ok_or_else(|| io::Error::other("LRC parse failed"))
}

pub fn run(output: &Path) -> io::Result<()> {
    let mut controller = Controller::default();
    let now = Instant::now();
    let mut media = MediaSnapshot {
        session_id: "fixture".into(),
        song: Song {
            title: "Fixture Song".into(),
            artist: "Fixture Artist".into(),
            duration: 0.0,
        },
        position: 2.5,
        playing: false,
        sampled_at: now,
    };
    let stale = request(controller.observe(MediaEvent::Session(media.clone())))?;
    media.song.duration = 200.0;
    let current = request(controller.observe(MediaEvent::Session(media.clone())))?;
    require(current.generation != stale.generation, "stale generation")?;
    let candidate = fixture("Fixture Song")?;
    require(candidate.synced.len() == 3, "LRC line count")?;
    require(
        controller.search.complete(&stale, &[], "stale") == Action::None,
        "stale response accepted",
    )?;
    let action = controller.search.complete(&current, &[candidate], "");
    require(controller.remember(&action), "automatic cache save failed")?;
    require(controller.active_line(now) == 1, "playback index")?;
    let manual = request(controller.manual("Unrelated Recording".into()))?;
    let action = controller
        .search
        .complete(&manual, &[fixture("Unrelated Recording")?], "");
    require(!controller.remember(&action), "manual polluted cache")?;
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("cache.json");
    controller.cache.save(&path)?;
    let mut restarted = Controller {
        cache: Cache::load(&path)?,
        ..Default::default()
    };
    require(
        restarted.observe(MediaEvent::Session(media)) == Action::None,
        "cache roundtrip",
    )?;
    require(restarted.search.from_cache, "cache not selected")?;
    require(
        restarted.search.lines.len() == 3 && restarted.search.lines[0].text == "One",
        "cache content",
    )?;
    let report = json!({
        "status": "passed",
        "mode": "offline-core",
        "version": env!("CARGO_PKG_VERSION"),
        "checks": ["lrc", "duration-generation", "stale-response", "playback-index",
                   "manual-cache-isolation", "cache-roundtrip"],
        "windows_gui_tested": false,
        "live_network_tested": false
    });
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?;
    serde_json::to_writer_pretty(&mut file, &report)?;
    file.write_all(b"\n")?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn self_test_writes_report_and_never_overwrites() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("report.json");
        run(&path).unwrap();
        let before = std::fs::read(&path).unwrap();
        let report: serde_json::Value = serde_json::from_slice(&before).unwrap();
        assert_eq!(report["status"], "passed");
        assert_eq!(report["windows_gui_tested"], false);
        assert_eq!(report["checks"].as_array().unwrap().len(), 6);
        assert_eq!(run(&path).unwrap_err().kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }
}
