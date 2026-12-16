//! LRCLIB structured and free-text search.
use super::{
    array_ok, items, num, string, Http, HttpRequest, Provider, ProviderResult, Query, Track,
};
use async_trait::async_trait;
use std::collections::HashSet;

pub struct Lrclib;

#[async_trait]
impl Provider for Lrclib {
    fn name(&self) -> &'static str {
        "LRCLIB"
    }
    async fn search(&self, http: &dyn Http, q: &Query) -> ProviderResult {
        let url = "https://lrclib.net/api/search";
        let mut requests = Vec::new();
        if q.manual.is_none() {
            for (a, t) in q.pairs.iter().take(3).filter(|(a, _)| !a.is_empty()) {
                requests.push(HttpRequest::get(
                    url,
                    &[("track_name", t), ("artist_name", a)],
                ));
            }
        }
        for query in q.queries.iter().take(4) {
            requests.push(HttpRequest::get(url, &[("q", query)]));
        }
        let (mut out, mut seen, mut last) = (Vec::new(), HashSet::new(), None);
        for request in requests {
            match http.json(request).await {
                Ok(data) => {
                    if !array_ok(&data) {
                        last = Some("invalid LRCLIB search response".into());
                        continue;
                    }
                    for row in items(&data) {
                        let id = string(&row["id"]);
                        if id.trim().is_empty()
                            || !row["trackName"]
                                .as_str()
                                .is_some_and(|s| !s.trim().is_empty())
                            || !row["artistName"].is_string()
                            || !row["syncedLyrics"].is_null() && !row["syncedLyrics"].is_string()
                            || !row["plainLyrics"].is_null() && !row["plainLyrics"].is_string()
                        {
                            last = Some("invalid LRCLIB track record".into());
                            continue;
                        }
                        if !seen.insert(id.clone()) || row["instrumental"].as_bool() == Some(true) {
                            continue;
                        }
                        if let Some(t) = Track::new(
                            id,
                            string(&row["trackName"]),
                            string(&row["artistName"]),
                            num(&row["duration"]),
                            q,
                        ) {
                            if let Some(c) = t.candidate(
                                self.name(),
                                &string(&row["syncedLyrics"]),
                                &string(&row["plainLyrics"]),
                            ) {
                                q.add(&mut out, c);
                            }
                        }
                    }
                }
                Err(e) => last = Some(e),
            }
            if !q.deep && q.exact(&out) {
                break;
            }
        }
        q.finish(self.name(), out, last)
    }
}
