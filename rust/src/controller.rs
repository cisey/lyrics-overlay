//! Connect media snapshots, search state, settings and cache without platform UI dependencies.
use crate::{
    cache::Cache,
    candidates::is_exact,
    media::{MediaEvent, MediaSnapshot},
    settings::Settings,
    state::{Action, SearchState, Song},
};
use std::time::Instant;

#[derive(Debug, Default)]
pub struct Controller {
    pub search: SearchState,
    pub settings: Settings,
    pub cache: Cache,
    pub media: Option<MediaSnapshot>,
    pub media_error: Option<String>,
}

impl Controller {
    /// Handle song/player changes; repeated timeline samples do not restart searches.
    pub fn observe(&mut self, event: MediaEvent) -> Action {
        match event {
            MediaEvent::Session(snapshot) => {
                self.media_error = None;
                let changed = self
                    .media
                    .as_ref()
                    .is_none_or(|old| !old.same_track(&snapshot));
                let song = snapshot.song.clone();
                self.media = Some(snapshot);
                if changed {
                    return self
                        .search
                        .start(song, None, false, &self.settings, &self.cache);
                }
                // Compare to the search's duration, not the previous jittery media sample.
                let revise = self.search.song.as_ref().is_some_and(|old| {
                    song.duration.is_finite()
                        && song.duration > 0.0
                        && (old.duration <= 0.0
                            || (song.duration - old.duration).abs() > 25.0
                            || ((old.duration > crate::state::MAX_DURATION)
                                != (song.duration > crate::state::MAX_DURATION)))
                });
                if revise {
                    let manual = self.search.manual.clone();
                    let force = self.search.forced();
                    // Reassess candidates against the new duration, bypassing any old cache.
                    return self.search.restart_duration(
                        song,
                        manual,
                        force,
                        &self.settings,
                        &self.cache,
                    );
                }
            }
            MediaEvent::NoSession => {
                self.media_error = None;
                if self.media.take().is_some() {
                    self.search.clear_media();
                }
            }
            MediaEvent::Unavailable(error) => {
                self.media_error = Some(error);
                if self.media.take().is_some() {
                    self.search.clear_media();
                }
            }
        }
        Action::None
    }

    /// Explicit manual search also works without a media session.
    pub fn manual(&mut self, query: String) -> Action {
        let song = self.media.as_ref().map(|s| s.song.clone()).unwrap_or(Song {
            title: String::new(),
            artist: String::new(),
            duration: 0.0,
        });
        self.search
            .start(song, Some(query), false, &self.settings, &self.cache)
    }

    pub fn auto(&mut self) -> Action {
        let Some(media) = &self.media else {
            return Action::None;
        };
        self.search
            .start(media.song.clone(), None, true, &self.settings, &self.cache)
    }

    pub fn position(&self, now: Instant) -> f64 {
        self.media.as_ref().map_or(0.0, |s| s.position_at(now))
    }

    /// Return the displayed lyric index without allocating a separate time array.
    pub fn active_line(&self, now: Instant) -> isize {
        let lines = &self.search.lines;
        if lines.is_empty() {
            return -1;
        }
        let t = self.position(now) + self.search.offset;
        let index = lines.partition_point(|line| line.time <= t) as isize - 1;
        index
            .saturating_add(self.search.scroll)
            .clamp(-1, lines.len() as isize - 1)
    }

    pub fn set_offset(&mut self, offset: f64) {
        if !offset.is_finite() {
            return;
        }
        self.search.set_offset(offset);
        if self.search.manual.is_none() {
            if let Some(song) = &self.search.song {
                self.settings
                    .remember_offset(&song.title, &song.artist, self.search.offset);
            }
        }
    }

    /// Click-to-sync uses the same 0.3-second lead as Python.
    pub fn sync_line(&mut self, index: usize, now: Instant) {
        if let Some(line) = self.search.lines.get(index) {
            self.set_offset(line.time + 0.3 - self.position(now));
            self.search.scroll = 0;
            self.search.scroll_at = None;
        }
    }

    /// Apply a cache-write action locally; persistence is the UI owner's responsibility.
    pub fn remember(&mut self, action: &Action) -> bool {
        // A manual or weak selection is never an automatic recording identity.
        if self.search.manual.is_some() {
            return false;
        }
        if let (Action::Save(candidate), Some(song)) = (action, &self.search.song) {
            if song.title.is_empty()
                || song.duration <= 0.0
                || candidate.duration <= 0.0
                || !is_exact(candidate, song.duration, false)
            {
                return false;
            }
            self.cache.put(&song.title, &song.artist, candidate.clone());
            return true;
        }
        false
    }
}
