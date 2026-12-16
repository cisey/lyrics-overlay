//! Optional provider adapters. No copied web signatures, credentials or challenge bypass.
use super::{items, num, string, Http, HttpRequest, Provider, ProviderResult, Query, Track};
use crate::{
    candidates::{Candidate, RawCandidate},
    matching::{norm_tokens, similarity},
};
use async_trait::async_trait;
use scraper::{Html, Selector};
use serde_json::Value;
use std::collections::HashSet;

pub struct Musixmatch {
    api_key: String,
}
pub struct Megalobiz;
pub struct Genius;

impl Musixmatch {
    /// Supply an authorized API key if available; never require one for the base app.
    pub fn new(api_key: String) -> Option<Self> {
        let api_key = api_key.trim().to_owned();
        (!api_key.is_empty()).then_some(Self { api_key })
    }
}

fn mxm_body(value: &Value) -> Result<&Value, String> {
    let status = value["message"]["header"]["status_code"].as_u64();
    match status {
        Some(200) => Ok(&value["message"]["body"]),
        Some(404) => Ok(&Value::Null),
        Some(code) => Err(format!("Musixmatch API status {code}")),
        None => Err("invalid Musixmatch response".into()),
    }
}

#[async_trait]
impl Provider for Musixmatch {
    fn name(&self) -> &'static str {
        "Musixmatch"
    }
    async fn search(&self, http: &dyn Http, q: &Query) -> ProviderResult {
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        let mut last = None;
        for query in q.queries.iter().take(2) {
            let data = match http
                .json(HttpRequest::get(
                    "https://api.musixmatch.com/ws/1.1/track.search",
                    &[
                        ("q", query),
                        ("page_size", "3"),
                        ("f_has_subtitle", "1"),
                        ("apikey", &self.api_key),
                    ],
                ))
                .await
            {
                Ok(v) => v,
                Err(e) => {
                    last = Some(e);
                    continue;
                }
            };
            let body = match mxm_body(&data) {
                Ok(v) => v,
                Err(e) => {
                    last = Some(e);
                    continue;
                }
            };
            if !body.is_null() && !super::array_ok(&body["track_list"]) {
                last = Some("invalid Musixmatch track list".into());
                continue;
            }
            for entry in items(&body["track_list"]).take(3) {
                let row = &entry["track"];
                let Some(t) = Track::new(
                    string(&row["track_id"]),
                    string(&row["track_name"]),
                    string(&row["artist_name"]),
                    num(&row["track_length"]),
                    q,
                ) else {
                    continue;
                };
                if !seen.insert(t.id.clone()) {
                    continue;
                }
                let data = match http
                    .json(HttpRequest::get(
                        "https://api.musixmatch.com/ws/1.1/track.subtitle.get",
                        &[
                            ("track_id", &t.id),
                            ("subtitle_format", "lrc"),
                            ("apikey", &self.api_key),
                        ],
                    ))
                    .await
                {
                    Ok(v) => v,
                    Err(e) => {
                        last = Some(e);
                        continue;
                    }
                };
                let body = match mxm_body(&data) {
                    Ok(v) => v,
                    Err(e) => {
                        last = Some(e);
                        continue;
                    }
                };
                if let Some(c) =
                    t.candidate(self.name(), &string(&body["subtitle"]["subtitle_body"]), "")
                {
                    q.add(&mut out, c);
                }
            }
            if !q.deep && q.exact(&out) {
                break;
            }
        }
        q.finish(self.name(), out, last)
    }
}

fn unverified(source: &str, lrc: &str, plain: &str) -> Option<Candidate> {
    Candidate::from_raw(RawCandidate {
        source,
        name: "",
        artist: "",
        duration: 0.0,
        sim: 0.5,
        lrc,
        plain,
        verified: false,
    })
}

/// Preserve explicit line breaks, without splitting every inline formatting span.
fn block_text(el: scraper::ElementRef<'_>) -> String {
    let mut out = String::new();
    for node in el.descendants() {
        if let Some(text) = node.value().as_text() {
            out.push_str(text);
        } else if node.value().as_element().is_some_and(|e| e.name() == "br") {
            out.push('\n');
        }
    }
    out
}

fn mega_link(html: &str, query: &str) -> Option<String> {
    let doc = Html::parse_document(html);
    let selector = Selector::parse("a[href]").ok()?;
    let words = norm_tokens(query);
    doc.select(&selector)
        .filter_map(|el| {
            let href = el.value().attr("href")?;
            if !href.starts_with("/lrc/maker/") {
                return None;
            }
            let url = reqwest::Url::parse("https://www.megalobiz.com")
                .ok()?
                .join(href)
                .ok()?;
            if url.host_str() != Some("www.megalobiz.com") || !url.path().starts_with("/lrc/maker/")
            {
                return None;
            }
            let title = el.text().collect::<String>();
            let score = similarity(&words, &title, "");
            (score >= 0.5).then_some((score, url.to_string()))
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, url)| url)
}

fn mega_lyrics(html: &str, url: &str) -> Option<String> {
    let url = reqwest::Url::parse(url).ok()?;
    let id = url.path().rsplit('.').next()?;
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let selector = Selector::parse(&format!("div#lrc_{id}_details")).ok()?;
    let doc = Html::parse_document(html);
    let el = doc.select(&selector).next()?;
    Some(block_text(el))
}

#[async_trait]
impl Provider for Megalobiz {
    fn name(&self) -> &'static str {
        "Megalobiz"
    }
    async fn search(&self, http: &dyn Http, q: &Query) -> ProviderResult {
        let mut last = None;
        for query in q.queries.iter().take(2) {
            let html = match http
                .text(HttpRequest::get(
                    "https://www.megalobiz.com/search/all",
                    &[
                        ("qry", query),
                        ("searchButton.x", "0"),
                        ("searchButton.y", "0"),
                    ],
                ))
                .await
            {
                Ok(html) => html,
                Err(e) => {
                    last = Some(e);
                    continue;
                }
            };
            let Some(url) = mega_link(&html, query) else {
                continue;
            };
            let html = match http.text(HttpRequest::get(&url, &[])).await {
                Ok(html) => html,
                Err(e) => {
                    last = Some(e);
                    continue;
                }
            };
            if let Some(c) =
                mega_lyrics(&html, &url).and_then(|lrc| unverified(self.name(), &lrc, ""))
            {
                return q.finish(self.name(), vec![c], last);
            }
            last = Some("Megalobiz lyric markup missing or unusable".into());
        }
        q.finish(self.name(), vec![], last)
    }
}

fn genius_url(value: &Value, q: &Query) -> Option<String> {
    items(&value["response"]["sections"])
        .flat_map(|s| items(&s["hits"]))
        .filter_map(|h| {
            if h["type"].as_str() != Some("song") {
                return None;
            }
            let row = &h["result"];
            let score = q.score(
                &string(&row["title"]),
                &string(&row["primary_artist"]["name"]),
            );
            let url = reqwest::Url::parse(row["url"].as_str()?).ok()?;
            if score < 0.5
                || url.scheme() != "https"
                || !matches!(url.host_str(), Some("genius.com" | "www.genius.com"))
            {
                return None;
            }
            Some((score, url.to_string()))
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, url)| url)
}

fn genius_lyrics(html: &str) -> String {
    let doc = Html::parse_document(html);
    let selector = Selector::parse("div[data-lyrics-container=true]").expect("static selector");
    doc.select(&selector)
        .map(block_text)
        .collect::<Vec<_>>()
        .join("\n")
}

#[async_trait]
impl Provider for Genius {
    fn name(&self) -> &'static str {
        "Genius"
    }
    async fn search(&self, http: &dyn Http, q: &Query) -> ProviderResult {
        let mut last = None;
        for query in q.queries.iter().take(2) {
            let data = match http
                .json(HttpRequest::get(
                    "https://genius.com/api/search/multi",
                    &[("q", query), ("per_page", "5")],
                ))
                .await
            {
                Ok(v) => v,
                Err(e) => {
                    last = Some(e);
                    continue;
                }
            };
            if !super::array_ok(&data["response"]["sections"]) {
                last = Some("invalid Genius search response".into());
                continue;
            }
            let Some(url) = genius_url(&data, q) else {
                continue;
            };
            let html = match http.text(HttpRequest::get(&url, &[])).await {
                Ok(html) => html,
                Err(e) => {
                    last = Some(e);
                    continue;
                }
            };
            if let Some(c) = unverified(self.name(), "", &genius_lyrics(&html)) {
                return q.finish(self.name(), vec![c], last);
            }
            last = Some("Genius lyric markup missing or unusable".into());
        }
        q.finish(self.name(), vec![], last)
    }
}
