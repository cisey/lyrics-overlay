//! NetEase search and timed lyric retrieval (unofficial interface).
use super::{
    array_ok, artists, items, num, sort_tracks, string, Http, HttpRequest, Provider,
    ProviderResult, Query, Track,
};
use async_trait::async_trait;

pub struct Netease;
const REFERER: &str = "https://music.163.com/";

#[async_trait]
impl Provider for Netease {
    fn name(&self) -> &'static str {
        "NetEase"
    }
    async fn search(&self, http: &dyn Http, q: &Query) -> ProviderResult {
        let (mut out, mut last) = (Vec::new(), None);
        for query in q.queries.iter().take(3) {
            let request = HttpRequest::get(
                "https://music.163.com/api/search/get/web",
                &[("csrf_token", "")],
            )
            .form(&[("s", query), ("type", "1"), ("limit", "6"), ("offset", "0")])
            .referer(REFERER);
            let data = match http.json(request).await {
                Ok(v) => v,
                Err(e) => {
                    last = Some(e);
                    continue;
                }
            };
            if data["code"].as_i64().is_some_and(|c| c != 200)
                || (!array_ok(&data["result"]["songs"])
                    && data["result"]["songCount"].as_u64() != Some(0))
            {
                last = Some("invalid NetEase search response".into());
                continue;
            }
            let mut tracks: Vec<_> = items(&data["result"]["songs"])
                .filter_map(|r| {
                    let a = if r["artists"].is_array() {
                        &r["artists"]
                    } else {
                        &r["ar"]
                    };
                    let duration = if num(&r["duration"]) > 0.0 {
                        num(&r["duration"])
                    } else {
                        num(&r["dt"])
                    };
                    Track::new(
                        string(&r["id"]),
                        string(&r["name"]),
                        artists(a),
                        duration / 1000.0,
                        q,
                    )
                })
                .collect();
            sort_tracks(&mut tracks, q.duration);
            for t in tracks.iter().take(2) {
                let request = HttpRequest::get(
                    "https://music.163.com/api/song/lyric",
                    &[("id", &t.id), ("lv", "1"), ("kv", "1"), ("tv", "-1")],
                )
                .referer(REFERER);
                match http.json(request).await {
                    Ok(v) => {
                        if v["code"].as_i64().is_some_and(|c| c != 200)
                            || (!v["lrc"]["lyric"].is_string()
                                && v["nolyric"].as_bool() != Some(true)
                                && v["uncollected"].as_bool() != Some(true))
                        {
                            last = Some("invalid NetEase lyric response".into());
                            continue;
                        }
                        let lrc = string(&v["lrc"]["lyric"]);
                        if lrc.contains('[') && !lrc.contains("纯音乐") {
                            if let Some(c) = t.candidate(self.name(), &lrc, "") {
                                q.add(&mut out, c);
                            }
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
