//! KuGou search, lyric candidate lookup and base64 LRC download.
//! Unlike the legacy implementation, there is no insecure HTTP fallback.
use super::{
    array_ok, items, num, sort_tracks, string, Http, HttpRequest, Provider, ProviderResult, Query,
    Track,
};
use async_trait::async_trait;
use base64::{engine::general_purpose::STANDARD, Engine};

pub struct Kugou;

async fn fetch_lrc(
    http: &dyn Http,
    t: &Track,
    query: &str,
    duration: f64,
) -> Result<String, String> {
    let millis = ((if t.duration > 0.0 {
        t.duration
    } else {
        duration
    }) * 1000.0)
        .max(0.0) as u64;
    let data = http
        .json(HttpRequest::get(
            "https://lyrics.kugou.com/search",
            &[
                ("ver", "1"),
                ("man", "yes"),
                ("client", "pc"),
                ("keyword", query),
                ("duration", &millis.to_string()),
                ("hash", &t.id),
            ],
        ))
        .await?;
    if !array_ok(&data["candidates"]) {
        return Err("invalid KuGou lyric search response".into());
    }
    let mut last = None;
    for row in items(&data["candidates"]).take(2) {
        let (id, key) = (string(&row["id"]), string(&row["accesskey"]));
        if id.is_empty() || key.is_empty() {
            continue;
        }
        let data = match http
            .json(HttpRequest::get(
                "https://lyrics.kugou.com/download",
                &[
                    ("ver", "1"),
                    ("client", "pc"),
                    ("id", &id),
                    ("accesskey", &key),
                    ("fmt", "lrc"),
                    ("charset", "utf8"),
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
        if let Ok(bytes) = STANDARD.decode(string(&data["content"])) {
            let text = String::from_utf8_lossy(&bytes)
                .trim_start_matches('\u{feff}')
                .to_owned();
            if text.contains('[') {
                return Ok(text);
            }
        }
        last = Some("invalid KuGou lyric payload".into());
    }
    if let Some(error) = last {
        return Err(error);
    }
    Ok(String::new())
}

#[async_trait]
impl Provider for Kugou {
    fn name(&self) -> &'static str {
        "KuGou"
    }
    async fn search(&self, http: &dyn Http, q: &Query) -> ProviderResult {
        let (mut out, mut last) = (Vec::new(), None);
        for query in q.queries.iter().take(3) {
            let request = HttpRequest::get(
                "https://mobilecdn.kugou.com/api/v3/search/song",
                &[
                    ("format", "json"),
                    ("keyword", query),
                    ("page", "1"),
                    ("pagesize", "12"),
                    ("showtype", "1"),
                ],
            );
            let data = match http.json(request).await {
                Ok(v) => v,
                Err(e) => {
                    last = Some(e);
                    continue;
                }
            };
            if !array_ok(&data["data"]["info"]) {
                last = Some("invalid KuGou search response".into());
                continue;
            }
            let mut tracks: Vec<_> = items(&data["data"]["info"])
                .flat_map(|r| std::iter::once(r).chain(items(&r["group"])))
                .filter_map(|r| {
                    Track::new(
                        string(&r["hash"]),
                        string(&r["songname"]),
                        string(&r["singername"]),
                        num(&r["duration"]),
                        q,
                    )
                })
                .collect();
            sort_tracks(&mut tracks, q.duration);
            for t in tracks.iter().take(3) {
                match fetch_lrc(http, t, query, q.duration).await {
                    Ok(lrc) => {
                        if let Some(c) = t.candidate(self.name(), &lrc, "") {
                            q.add(&mut out, c);
                        }
                    }
                    Err(e) => last = Some(e),
                }
            }
            if !q.deep && q.exact(&out) {
                break;
            }
        }
        q.finish(self.name(), out, last)
    }
}
