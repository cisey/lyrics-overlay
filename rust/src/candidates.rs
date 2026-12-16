//! Candidate selection and alternative ordering, ported from Python v1.6.
use crate::lyrics::{clean_plain, parse_synced, Line};
use serde::{Deserialize, Serialize};
use std::{cmp::Ordering, collections::HashSet};

pub const MAX_ALTS: usize = 12;
const DURATION_TOLERANCE: f64 = 25.0;
const MAX_DURATION_DIFF: f64 = 120.0;
const MIN_SIM: f64 = 0.5;
const STRONG_SIM: f64 = 0.75;
const WEAK_NOTE: &str = "match not verified - may be wrong, click a line to sync";

/// A provider result, keeping paired timestamps and text together.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Candidate {
    pub source: String,
    pub name: String,
    pub artist: String,
    pub duration: f64,
    pub sim: f64,
    pub synced: Vec<Line>,
    pub plain_lines: Vec<String>,
    pub verified: bool,
}

/// Raw text payload before parsing and validation.
#[derive(Debug, Clone)]
pub struct RawCandidate<'a> {
    pub source: &'a str,
    pub name: &'a str,
    pub artist: &'a str,
    pub duration: f64,
    pub sim: f64,
    pub lrc: &'a str,
    pub plain: &'a str,
    pub verified: bool,
}

impl Candidate {
    /// Reject candidates with neither enough timed lines nor enough plain lines.
    pub fn from_raw(raw: RawCandidate<'_>) -> Option<Self> {
        let mut synced = parse_synced(raw.lrc);
        if synced.len() < 3 {
            synced.clear();
        }
        let mut plain_lines = clean_plain(raw.plain);
        if plain_lines.len() < 4 {
            plain_lines.clear();
        }
        let c = Self {
            source: raw.source.into(),
            name: raw.name.into(),
            artist: raw.artist.into(),
            duration: raw.duration,
            sim: raw.sim,
            synced,
            plain_lines,
            verified: raw.verified,
        };
        c.valid().then_some(c)
    }

    /// Reject malformed persisted or provider-supplied data.
    pub fn valid(&self) -> bool {
        self.duration.is_finite()
            && self.duration >= 0.0
            && self.sim.is_finite()
            && (0.0..=1.0).contains(&self.sim)
            && (!self.synced.is_empty() || !self.plain_lines.is_empty())
            && self.synced.iter().all(|l| l.time.is_finite())
            && self.synced.windows(2).all(|w| w[0].time <= w[1].time)
    }
}

/// Unknown durations are treated neutrally.
pub fn duration_diff(c: &Candidate, duration: f64) -> f64 {
    if duration > 0.0 && c.duration > 0.0 {
        (c.duration - duration).abs()
    } else {
        DURATION_TOLERANCE / 2.0
    }
}

pub fn is_exact(c: &Candidate, duration: f64, manual: bool) -> bool {
    !c.synced.is_empty()
        && c.verified
        && if manual {
            c.sim >= MIN_SIM
        } else {
            c.sim >= STRONG_SIM && duration_diff(c, duration) <= DURATION_TOLERANCE
        }
}

fn threshold(manual: bool) -> f64 {
    if manual {
        MIN_SIM
    } else {
        STRONG_SIM
    }
}

fn fmt_time(value: f64) -> String {
    let n = value.max(0.0) as u64;
    format!("{}:{:02}", n / 60, n % 60)
}

fn mismatch(c: &Candidate, duration: f64) -> String {
    format!(
        "record {} vs video {} - click a line to sync",
        fmt_time(c.duration),
        fmt_time(duration)
    )
}

fn plain_note(c: &Candidate) -> String {
    if c.verified {
        "unsynced text, estimated timing".into()
    } else {
        "unsynced text, estimated timing (match not verified)".into()
    }
}

/// Explain the confidence or duration issue of an alternative result.
pub fn describe(c: &Candidate, duration: f64, manual: bool) -> String {
    if c.synced.is_empty() {
        return plain_note(c);
    }
    if is_exact(c, duration, manual) {
        return String::new();
    }
    if !c.verified || (!manual && c.sim < STRONG_SIM) {
        return WEAK_NOTE.into();
    }
    if duration_diff(c, duration) <= MAX_DURATION_DIFF {
        return mismatch(c, duration);
    }
    format!(
        "different length (record {} vs video {}) - may not match",
        fmt_time(c.duration),
        fmt_time(duration)
    )
}

fn class(c: &Candidate, duration: f64, manual: bool) -> u8 {
    if c.synced.is_empty() {
        return if c.verified { 4 } else { 5 };
    }
    if is_exact(c, duration, manual) {
        0
    } else if c.verified
        && c.sim >= threshold(manual)
        && duration_diff(c, duration) <= MAX_DURATION_DIFF
    {
        1
    } else if !c.verified || c.sim < STRONG_SIM {
        2
    } else {
        3
    }
}

// Formatting to one decimal follows the legacy similarity bucket rule.
fn sim_bucket(c: &Candidate) -> f64 {
    format!("{:.1}", c.sim).parse::<f64>().unwrap_or(0.0)
}

fn tie_break(a: &Candidate, b: &Candidate, duration: f64) -> Ordering {
    sim_bucket(b)
        .total_cmp(&sim_bucket(a))
        .then_with(|| duration_diff(a, duration).total_cmp(&duration_diff(b, duration)))
}

/// Comparison for the alternatives list; lower rank is better.
pub fn rank_cmp(a: &Candidate, b: &Candidate, duration: f64, manual: bool) -> Ordering {
    class(a, duration, manual)
        .cmp(&class(b, duration, manual))
        .then_with(|| tie_break(a, b, duration))
}

/// Select a result using the legacy priority tiers.
pub fn choose(cands: &[Candidate], duration: f64, manual: bool) -> Option<(&Candidate, String)> {
    let valid = || cands.iter().filter(|c| c.valid());
    if let Some(best) = valid()
        .filter(|c| c.verified && !c.synced.is_empty())
        .min_by(|a, b| {
            (!is_exact(a, duration, manual))
                .cmp(&(!is_exact(b, duration, manual)))
                .then_with(|| tie_break(a, b, duration))
        })
    {
        if is_exact(best, duration, manual) {
            return Some((best, String::new()));
        }
        if best.sim >= threshold(manual) && duration_diff(best, duration) <= MAX_DURATION_DIFF {
            return Some((best, mismatch(best, duration)));
        }
    }
    if let Some(loose) = valid().find(|c| {
        !c.synced.is_empty()
            && if c.verified {
                c.sim < STRONG_SIM && duration_diff(c, duration) <= DURATION_TOLERANCE
            } else {
                duration <= 0.0 || c.synced.last().is_some_and(|l| l.time <= duration + 30.0)
            }
    }) {
        return Some((loose, WEAK_NOTE.into()));
    }
    valid()
        .filter(|c| !c.plain_lines.is_empty() && (!c.verified || c.sim >= threshold(manual)))
        .min_by(|a, b| {
            (!a.verified)
                .cmp(&(!b.verified))
                .then_with(|| tie_break(a, b, duration))
        })
        .map(|c| (c, plain_note(c)))
}

// Compare complete normalized payload, not just the first line and line counts.
// Ignore ranking score, which can vary between queries for the same recording.
#[derive(PartialEq, Eq, Hash)]
pub(crate) struct CandidateIdentity<'a> {
    source: &'a str,
    name: &'a str,
    artist: &'a str,
    duration: u64,
    synced: Vec<(u64, &'a str)>,
    plain: &'a [String],
}

pub(crate) fn identity(c: &Candidate) -> CandidateIdentity<'_> {
    CandidateIdentity {
        source: &c.source,
        name: &c.name,
        artist: &c.artist,
        duration: c.duration.to_bits(),
        synced: c
            .synced
            .iter()
            .map(|l| (l.time.to_bits(), l.text.as_str()))
            .collect(),
        plain: &c.plain_lines,
    }
}

/// Keep the chosen result first, then unique alternatives in rank order.
pub fn build_alts<'a>(
    first: Option<&'a Candidate>,
    cands: &'a [Candidate],
    duration: f64,
    manual: bool,
) -> Vec<(&'a Candidate, String)> {
    let mut ordered: Vec<_> = cands.iter().filter(|c| c.valid()).collect();
    ordered.sort_by(|a, b| rank_cmp(a, b, duration, manual));
    let mut seen = HashSet::new();
    first
        .into_iter()
        .chain(ordered)
        .filter(|c| c.valid() && seen.insert(identity(c)))
        .take(MAX_ALTS)
        .map(|c| (c, describe(c, duration, manual)))
        .collect()
}
