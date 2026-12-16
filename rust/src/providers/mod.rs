//! Asynchronous provider adapters, testable transport, and bounded search orchestration.
mod http;
mod kugou;
mod lrclib;
mod netease;
mod optional;
mod qq;
pub use optional::{Genius, Megalobiz, Musixmatch};

pub use http::{Http, HttpRequest, ReqwestHttp};
pub use kugou::Kugou;
pub use lrclib::Lrclib;
pub use netease::Netease;
pub use qq::QqMusic;

use crate::{
    candidates::{is_exact, rank_cmp, Candidate, RawCandidate},
    matching::{guess_pairs, make_queries, norm_tokens, pair_sim, similarity},
    state::{SearchKind, SearchRequest},
};
use async_trait::async_trait;
use serde_json::Value;
use std::{collections::BTreeMap, sync::Arc, time::Duration};
use tokio::{
    sync::mpsc,
    task::JoinSet,
    time::{timeout, Instant},
};

pub type ProviderResult = Result<Vec<Candidate>, String>;

#[derive(Debug)]
enum Progress {
    Candidate(Candidate),
    Error(&'static str, String),
}

#[derive(Debug, Clone)]
pub struct Query {
    pub pairs: Vec<(String, String)>,
    pub queries: Vec<String>,
    pub duration: f64,
    pub manual: Option<String>,
    pub deep: bool,
    tokens: Vec<(Vec<String>, Vec<String>)>,
    progress: Option<mpsc::UnboundedSender<Progress>>,
}

impl Query {
    pub fn from_request(request: &SearchRequest) -> Self {
        let manual = request.manual.clone();
        let (pairs, queries, tokens) = if let Some(s) = &manual {
            let words: Vec<_> = s.split_whitespace().collect();
            let mut queries = vec![s.clone()];
            for k in 1..=3.min(words.len().saturating_sub(1)) {
                queries.push(words[k..].join(" "));
            }
            (vec![], queries, vec![(vec![], norm_tokens(s))])
        } else {
            let pairs = guess_pairs(&request.song.title, &request.song.artist);
            let queries = make_queries(&pairs);
            let tokens = pairs
                .iter()
                .map(|(a, t)| (norm_tokens(a), norm_tokens(t)))
                .collect();
            (pairs, queries, tokens)
        };
        Self {
            pairs,
            queries,
            tokens,
            duration: request.song.duration,
            manual,
            deep: request.kind == SearchKind::Deep,
            progress: None,
        }
    }

    pub fn score(&self, name: &str, artist: &str) -> f64 {
        if self.tokens.is_empty() {
            return 1.0;
        }
        self.tokens
            .iter()
            .map(|(a, t)| {
                if self.manual.is_some() {
                    similarity(t, name, artist)
                } else {
                    pair_sim(a, t, name, artist)
                }
            })
            .fold(0.0, f64::max)
    }

    pub fn exact(&self, candidates: &[Candidate]) -> bool {
        candidates
            .iter()
            .any(|c| is_exact(c, self.duration, self.manual.is_some()))
    }

    // Publish each accepted candidate before another request can block.
    pub(crate) fn add(&self, out: &mut Vec<Candidate>, candidate: Candidate) {
        if !out.contains(&candidate) {
            if let Some(tx) = &self.progress {
                let _ = tx.send(Progress::Candidate(candidate.clone()));
            }
            out.push(candidate);
        }
    }

    pub(crate) fn finish(
        &self,
        name: &'static str,
        out: Vec<Candidate>,
        last: Option<String>,
    ) -> ProviderResult {
        if let Some(error) = last {
            if out.is_empty() {
                return Err(error);
            }
            if let Some(tx) = &self.progress {
                let _ = tx.send(Progress::Error(name, error));
            }
        }
        Ok(out)
    }

    pub fn first_query(&self) -> &str {
        self.queries.first().map_or("", String::as_str)
    }
}

#[async_trait]
pub trait Provider: Send + Sync {
    fn name(&self) -> &'static str;
    async fn search(&self, http: &dyn Http, query: &Query) -> ProviderResult;
}

#[derive(Debug, Default)]
pub struct SearchReport {
    pub candidates: Vec<Candidate>,
    pub errors: BTreeMap<String, String>,
    pub counts: BTreeMap<String, usize>,
}

impl SearchReport {
    fn record(&mut self, name: &str, result: ProviderResult) {
        match result {
            Ok(c) => {
                self.counts.insert(name.into(), c.len());
                for candidate in c {
                    self.add(candidate);
                }
            }
            Err(e) => {
                self.errors.insert(name.into(), e);
            }
        }
    }

    fn add(&mut self, c: Candidate) {
        if !self.candidates.contains(&c) {
            self.candidates.push(c);
        }
    }
    fn drain(&mut self, rx: &mut mpsc::UnboundedReceiver<Progress>) {
        while let Ok(event) = rx.try_recv() {
            match event {
                Progress::Candidate(c) => self.add(c),
                Progress::Error(name, e) => {
                    self.errors.insert(name.into(), e);
                }
            }
        }
    }

    // Keep legacy quality tiers, but never let asynchronous completion order break ties.
    fn order(&mut self, query: &Query, provider_order: &[&str]) {
        let priority = |c: &Candidate| {
            provider_order
                .iter()
                .position(|name| *name == c.source)
                .unwrap_or(usize::MAX)
        };
        self.candidates.sort_by(|a, b| {
            rank_cmp(a, b, query.duration, query.manual.is_some())
                .then_with(|| priority(a).cmp(&priority(b)))
                .then_with(|| a.source.cmp(&b.source))
                .then_with(|| a.name.cmp(&b.name))
                .then_with(|| a.artist.cmp(&b.artist))
                .then_with(|| a.duration.total_cmp(&b.duration))
                .then_with(|| b.sim.total_cmp(&a.sim))
                .then_with(|| a.verified.cmp(&b.verified))
                .then_with(|| {
                    a.synced
                        .iter()
                        .map(|l| (&l.text, l.time.to_bits()))
                        .cmp(b.synced.iter().map(|l| (&l.text, l.time.to_bits())))
                })
                .then_with(|| a.plain_lines.cmp(&b.plain_lines))
        });
    }

    pub fn failure_message(&self, query: &Query) -> String {
        let mut msg = if self.errors.contains_key("LRCLIB") && self.errors.len() >= 2 {
            "Could not reach the lyrics services (check your internet)".into()
        } else if self.candidates.is_empty() && !self.errors.is_empty() {
            format!(
                "Search incomplete (provider errors): «{}»",
                query.first_query()
            )
        } else if self.candidates.is_empty() {
            format!("No lyrics found: «{}»", query.first_query())
        } else {
            format!(
                "Found tracks but no usable lyrics: «{}»",
                query.first_query()
            )
        };
        if !self.errors.is_empty() && !msg.starts_with("Could not reach") {
            msg.push_str(&format!(
                "\n({} incomplete)",
                self.errors.keys().cloned().collect::<Vec<_>>().join(", ")
            ));
        }
        msg
    }
}

/// LRCLIB gets its own bounded stage; fallback providers share a bounded parallel stage.
/// Dropping this future aborts the parallel workers, and dropping a reqwest future cancels its request.
pub struct SearchEngine {
    primary: Arc<dyn Provider>,
    fallback: Vec<Arc<dyn Provider>>,
    http: Arc<dyn Http>,
    stage_timeout: Duration,
}

impl SearchEngine {
    pub fn new(http: Arc<dyn Http>) -> Self {
        Self::with_providers(
            http,
            Arc::new(Lrclib),
            vec![Arc::new(Netease), Arc::new(Kugou), Arc::new(QqMusic)],
            Duration::from_secs(10),
        )
    }

    /// Enable optional public web sources and an authorized Musixmatch API key.
    /// No paid service or account is needed for the default four sources.
    pub fn with_optional_sources(mut self, web_sources: bool, musixmatch: Option<String>) -> Self {
        if let Some(provider) = musixmatch.and_then(Musixmatch::new) {
            self.fallback.push(Arc::new(provider));
        }
        if web_sources {
            self.fallback.push(Arc::new(Megalobiz));
            self.fallback.push(Arc::new(Genius));
        }
        self
    }

    pub fn with_providers(
        http: Arc<dyn Http>,
        primary: Arc<dyn Provider>,
        fallback: Vec<Arc<dyn Provider>>,
        stage_timeout: Duration,
    ) -> Self {
        Self {
            http,
            primary,
            fallback,
            stage_timeout,
        }
    }

    pub async fn search(&self, query: &Query) -> SearchReport {
        let mut report = SearchReport::default();
        let (tx, mut rx) = mpsc::unbounded_channel();
        let mut query = query.clone();
        query.progress = Some(tx);
        let primary = timeout(
            self.stage_timeout,
            self.primary.search(self.http.as_ref(), &query),
        )
        .await
        .unwrap_or_else(|_| Err("provider deadline exceeded".into()));
        report.record(self.primary.name(), primary);
        report.drain(&mut rx);
        let provider_order: Vec<_> = std::iter::once(self.primary.name())
            .chain(self.fallback.iter().map(|p| p.name()))
            .collect();
        if !query.deep && query.exact(&report.candidates) {
            report.order(&query, &provider_order);
            return report;
        }
        let mut workers = JoinSet::new();
        for provider in &self.fallback {
            let (provider, http, query) =
                (Arc::clone(provider), Arc::clone(&self.http), query.clone());
            workers.spawn(async move {
                (
                    provider.name(),
                    provider.search(http.as_ref(), &query).await,
                )
            });
        }
        let deadline = Instant::now() + self.stage_timeout;
        while !workers.is_empty() {
            match tokio::time::timeout_at(deadline, workers.join_next()).await {
                Ok(Some(Ok((name, result)))) => report.record(name, result),
                Ok(Some(Err(_))) => {
                    report
                        .errors
                        .insert("worker".into(), "provider task failed".into());
                }
                _ => break,
            }
            report.drain(&mut rx);
            // Wait for the bounded fallback stage, rather than choosing the fastest provider.
        }
        if !workers.is_empty() && Instant::now() >= deadline {
            for p in &self.fallback {
                if !report.counts.contains_key(p.name()) && !report.errors.contains_key(p.name()) {
                    report
                        .errors
                        .insert(p.name().into(), "provider deadline exceeded".into());
                }
            }
        }
        workers.abort_all();
        while workers.join_next().await.is_some() {}
        report.drain(&mut rx);
        report.order(&query, &provider_order);
        report
    }
}

pub(crate) fn string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

pub(crate) fn num(v: &Value) -> f64 {
    v.as_f64()
        .or_else(|| v.as_str()?.parse().ok())
        .filter(|x| x.is_finite() && *x >= 0.0)
        .unwrap_or(0.0)
}

pub(crate) fn array_ok(v: &Value) -> bool {
    v.as_array()
        .is_some_and(|rows| rows.iter().all(Value::is_object))
}

pub(crate) fn items(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten().filter(|v| v.is_object())
}

pub(crate) fn artists(v: &Value) -> String {
    v.as_array()
        .into_iter()
        .flatten()
        .map(|a| {
            if a.is_object() {
                string(&a["name"])
            } else {
                string(a)
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Debug)]
pub(crate) struct Track {
    pub id: String,
    pub name: String,
    pub artist: String,
    pub duration: f64,
    pub sim: f64,
}

impl Track {
    pub fn new(id: String, name: String, artist: String, duration: f64, q: &Query) -> Option<Self> {
        let sim = q.score(&name, &artist);
        (sim >= 0.5 && !id.is_empty()).then_some(Self {
            id,
            name,
            artist,
            duration,
            sim,
        })
    }

    pub fn candidate(&self, source: &str, lrc: &str, plain: &str) -> Option<Candidate> {
        Candidate::from_raw(RawCandidate {
            source,
            name: &self.name,
            artist: &self.artist,
            duration: self.duration,
            sim: self.sim,
            lrc,
            plain,
            verified: true,
        })
    }
}

pub(crate) fn sort_tracks(tracks: &mut [Track], duration: f64) {
    let diff = |t: &Track| {
        if duration > 0.0 && t.duration > 0.0 {
            (t.duration - duration).abs()
        } else {
            999.0
        }
    };
    let bucket = |t: &Track| format!("{:.1}", t.sim).parse::<f64>().unwrap_or(0.0);
    tracks.sort_by(|a, b| {
        bucket(b)
            .total_cmp(&bucket(a))
            .then_with(|| diff(a).total_cmp(&diff(b)))
            .then_with(|| a.id.cmp(&b.id))
    });
}
