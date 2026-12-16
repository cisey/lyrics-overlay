//! Single-owner search state machine. Workers return generation-tagged responses.
use crate::{
    cache::Cache,
    candidates::{build_alts, choose, identity, is_exact, Candidate},
    lyrics::{estimate_times, Line},
    matching::{clean_title, guess_pairs, norm_tokens, pair_sim},
    settings::Settings,
};
use std::collections::HashSet;

pub const MAX_DURATION: f64 = 600.0;
pub const SCROLL_RETURN_SECONDS: f64 = 8.0;

/// Revalidate stored metadata against the current automatic track, not a previous manual score.
pub fn cache_matches(song: &Song, candidate: &Candidate) -> bool {
    if song.title.is_empty() || song.duration <= 0.0 || candidate.duration <= 0.0 {
        return false;
    }
    let mut checked = candidate.clone();
    checked.sim = guess_pairs(&song.title, &song.artist)
        .iter()
        .map(|(a, t)| {
            pair_sim(
                &norm_tokens(a),
                &norm_tokens(t),
                &checked.name,
                &checked.artist,
            )
        })
        .fold(0.0, f64::max);
    checked.valid() && is_exact(&checked, song.duration, false)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Song {
    pub title: String,
    pub artist: String,
    pub duration: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchKind {
    Quick,
    Deep,
}

/// Immutable search request sent to a worker; no UI state is shared with it.
#[derive(Clone, Debug, PartialEq)]
pub struct SearchRequest {
    pub generation: u64,
    pub song: Song,
    pub manual: Option<String>,
    pub kind: SearchKind,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SearchState {
    generation: u64,
    pub song: Option<Song>,
    pub manual: Option<String>,
    pub lines: Vec<Line>,
    pub message: String,
    pub source: String,
    pub note: String,
    pub offset: f64,
    pub scroll: isize,
    pub scroll_at: Option<f64>,
    pub alternatives: Vec<(Candidate, String)>,
    pub alt_index: usize,
    pub from_cache: bool,
    force: bool,
    quick_running: bool,
    deep_running: bool,
    deep_done: bool,
}

impl Default for SearchState {
    fn default() -> Self {
        Self {
            generation: 0,
            song: None,
            manual: None,
            lines: vec![],
            message: "Waiting for music...".into(),
            source: String::new(),
            note: String::new(),
            offset: 0.0,
            scroll: 0,
            scroll_at: None,
            alternatives: vec![],
            alt_index: 0,
            from_cache: false,
            force: false,
            quick_running: false,
            deep_running: false,
            deep_done: false,
        }
    }
}

/// A transition can ask the caller to launch a worker or persist a chosen candidate.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    None,
    Search(SearchRequest),
    Save(Candidate),
}

impl SearchState {
    /// Current search generation, for cancellation by the desktop owner.
    pub fn generation(&self) -> u64 {
        self.generation
    }
    pub fn forced(&self) -> bool {
        self.force
    }

    /// Clear media and invalidate any pending searches.
    pub fn clear_media(&mut self) {
        *self = Self {
            generation: self.generation.wrapping_add(1),
            ..Self::default()
        };
    }

    fn request(&self, kind: SearchKind) -> Option<SearchRequest> {
        Some(SearchRequest {
            generation: self.generation,
            song: self.song.clone()?,
            manual: self.manual.clone(),
            kind,
        })
    }

    fn show(&mut self, c: &Candidate, note: String) {
        let duration = self.song.as_ref().map_or(0.0, |s| s.duration);
        self.lines = if c.synced.is_empty() {
            estimate_times(
                c.plain_lines.len(),
                if duration > 0.0 { duration } else { c.duration },
            )
            .into_iter()
            .zip(c.plain_lines.iter().cloned())
            .map(|(time, text)| Line { time, text })
            .collect()
        } else {
            c.synced.clone()
        };
        self.message.clear();
        self.source.clone_from(&c.source);
        self.note = note;
    }

    /// Invalidate every previous worker, reset view, then consult cache or start search.
    pub fn start(
        &mut self,
        song: Song,
        manual: Option<String>,
        force: bool,
        settings: &Settings,
        cache: &Cache,
    ) -> Action {
        self.start_inner(song, manual, force, false, settings, cache)
    }

    pub fn restart_duration(
        &mut self,
        song: Song,
        manual: Option<String>,
        force: bool,
        settings: &Settings,
        cache: &Cache,
    ) -> Action {
        let preserve = manual.is_some()
            && manual == self.manual
            && self
                .song
                .as_ref()
                .is_some_and(|old| old.title == song.title && old.artist == song.artist);
        let offset = self.offset;
        let action = self.start_inner(song, manual, force, true, settings, cache);
        if preserve {
            self.set_offset(offset);
        }
        action
    }

    fn start_inner(
        &mut self,
        mut song: Song,
        manual: Option<String>,
        force: bool,
        bypass_cache: bool,
        settings: &Settings,
        cache: &Cache,
    ) -> Action {
        let generation = self.generation.wrapping_add(1);
        if !song.duration.is_finite() || song.duration < 0.0 {
            song.duration = 0.0;
        }
        let manual = manual
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty());
        let offset = if manual.is_some() {
            0.0
        } else {
            settings.saved_offset(&song.title, &song.artist)
        };
        *self = Self {
            generation,
            song: Some(song.clone()),
            manual,
            offset,
            force,
            ..Self::default()
        };
        if self.manual.is_none() && !force && song.duration > MAX_DURATION {
            self.message =
                "Doesn't look like a song (video too long - click Auto to search anyway)".into();
            return Action::None;
        }
        if self.manual.is_none() && clean_title(&song.title).is_empty() {
            return Action::None;
        }
        if self.manual.is_none() && !force && !bypass_cache && song.duration > 0.0 {
            if let Some(c) = cache
                .get(&song.title, &song.artist, song.duration)
                .filter(|c| cache_matches(&song, c))
            {
                self.show(c, String::new());
                self.source = format!("Saved ({})", c.source);
                self.alternatives.push((c.clone(), String::new()));
                self.from_cache = true;
                return Action::None;
            }
        }
        self.message = "Searching lyrics...".into();
        self.quick_running = true;
        self.request(SearchKind::Quick)
            .map_or(Action::None, Action::Search)
    }

    /// Apply only a current, outstanding worker response. Repeated or stale replies are ignored.
    pub fn complete(
        &mut self,
        request: &SearchRequest,
        candidates: &[Candidate],
        failure: &str,
    ) -> Action {
        if self.request(request.kind).as_ref() != Some(request) {
            return Action::None;
        }
        let duration = request.song.duration;
        let manual = request.manual.is_some();
        match request.kind {
            SearchKind::Quick if self.quick_running => {
                self.quick_running = false;
                let choice = choose(candidates, duration, manual);
                self.alternatives = build_alts(
                    choice.as_ref().map(|(c, _)| *c),
                    candidates,
                    duration,
                    manual,
                )
                .into_iter()
                .map(|(c, n)| (c.clone(), n))
                .collect();
                self.alt_index = 0;
                if let Some((c, note)) = choice {
                    let save = !c.synced.is_empty() && note.is_empty();
                    self.show(c, note);
                    if save {
                        return Action::Save(c.clone());
                    }
                } else {
                    self.message = if failure.is_empty() {
                        "No lyrics found".into()
                    } else {
                        failure.into()
                    };
                }
                Action::None
            }
            SearchKind::Deep if self.deep_running => {
                self.deep_running = false;
                self.deep_done = true;
                let known: Vec<_> = self.alternatives.iter().map(|(c, _)| c.clone()).collect();
                let ids: HashSet<_> = known.iter().map(identity).collect();
                let mut combined = known.clone();
                combined.extend_from_slice(candidates);
                let merged = build_alts(known.first(), &combined, duration, manual);
                let fresh = merged.iter().position(|(c, _)| !ids.contains(&identity(c)));
                let selected = self
                    .alternatives
                    .get(self.alt_index)
                    .map(|(c, _)| identity(c));
                let preserved_index =
                    selected.and_then(|id| merged.iter().position(|(c, _)| identity(c) == id));
                self.alternatives = merged.into_iter().map(|(c, n)| (c.clone(), n)).collect();
                if let Some(i) = fresh {
                    self.select(i)
                } else {
                    self.alt_index = preserved_index.unwrap_or(0);
                    self.note = "no other results found".into();
                    if self.lines.is_empty() {
                        self.message = if failure.is_empty() {
                            "No lyrics found".into()
                        } else {
                            failure.into()
                        };
                    }
                    Action::None
                }
            }
            _ => Action::None,
        }
    }

    fn select(&mut self, i: usize) -> Action {
        let Some((c, note)) = self.alternatives.get(i).cloned() else {
            return Action::None;
        };
        self.alt_index = i;
        self.show(&c, note);
        self.offset = 0.0;
        self.scroll = 0;
        self.scroll_at = None;
        self.from_cache = false;
        Action::Save(c)
    }

    /// Cycle results, then launch at most one deep search for this generation.
    pub fn next_result(&mut self) -> Action {
        if self.quick_running || self.deep_running {
            return Action::None;
        }
        let Some(song) = &self.song else {
            return Action::None;
        };
        if song.title.is_empty() && self.manual.is_none() {
            return Action::None;
        }
        // If automatic selection rejected every candidate, Next must not skip the first alternative.
        if self.lines.is_empty() && !self.alternatives.is_empty() {
            return self.select(0);
        }
        if self.alt_index + 1 < self.alternatives.len() {
            return self.select(self.alt_index + 1);
        }
        if self.deep_done {
            self.note = "no other results found".into();
            return Action::None;
        }
        self.deep_running = true;
        if self.lines.is_empty() {
            self.message = "Searching more sources...".into();
        }
        self.note = "searching more sources...".into();
        self.request(SearchKind::Deep)
            .map_or(Action::None, Action::Search)
    }

    pub fn set_offset(&mut self, value: f64) {
        if value.is_finite() {
            self.offset = value;
        }
    }

    /// Apply +/-0.5 or +/-5 second adjustments, or any finite delta.
    pub fn adjust_offset(&mut self, delta: f64) {
        self.set_offset(self.offset + delta);
    }

    /// Record wheel browsing; the caller passes monotonic time in seconds.
    pub fn browse(&mut self, delta: isize, now: f64) {
        if now.is_finite() {
            self.scroll = self.scroll.saturating_add(delta);
            self.scroll_at = Some(now);
        }
    }

    pub fn tick(&mut self, now: f64) {
        if self
            .scroll_at
            .is_some_and(|t| now - t >= SCROLL_RETURN_SECONDS)
        {
            self.scroll = 0;
            self.scroll_at = None;
        }
    }
}
