use async_trait::async_trait;
use base64::{engine::general_purpose::STANDARD, Engine};
use lyrics_overlay_core::{
    providers::{
        Http, HttpRequest, Kugou, Lrclib, Netease, Provider, ProviderResult, QqMusic, Query,
        SearchEngine,
    },
    state::{SearchKind, SearchRequest, Song},
};
use serde_json::{json, Value};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

const LRC: &str = "[00:01]One\n[00:02]Two\n[00:03]Three";

#[derive(Default)]
struct Mock {
    calls: Mutex<Vec<HttpRequest>>,
}

#[async_trait]
impl Http for Mock {
    async fn json(&self, r: HttpRequest) -> Result<Value, String> {
        let url = r.url.clone();
        self.calls.lock().unwrap().push(r);
        let result = if url.contains("lrclib") {
            json!([{"id":1,"trackName":"Song","artistName":"Artist","duration":200,"syncedLyrics":LRC},{"id":2,"trackName":"Song","artistName":"Artist","instrumental":true,"syncedLyrics":LRC}])
        } else if url.contains("get/web") {
            json!({"result":{"songs":[{"id":2,"name":"Song","artists":[{"name":"Artist"}],"duration":200000}]}})
        } else if url.contains("163.com/api/song/lyric") {
            json!({"lrc":{"lyric":LRC}})
        } else if url.contains("mobilecdn") {
            json!({"data":{"info":[{"hash":"abc","songname":"Song","singername":"Artist","duration":200}]}})
        } else if url.contains("kugou.com/search") {
            json!({"candidates":[{"id":3,"accesskey":"fixture"}]})
        } else if url.contains("kugou.com/download") {
            json!({"content":STANDARD.encode(LRC)})
        } else if url.contains("client_search_cp") {
            json!({"data":{"song":{"list":[{"mid":"x","name":"Song","singer":[{"name":"Artist"}],"interval":200}]}}})
        } else if url.contains("fcg_query_lyric") {
            json!({"lyric":STANDARD.encode("[00:01]One &amp; Two\n[00:02]Two\n[00:03]Three")})
        } else {
            return Err("unexpected URL".into());
        };
        Ok(result)
    }
}

fn query(kind: SearchKind) -> Query {
    Query::from_request(&SearchRequest {
        generation: 1,
        song: Song {
            title: "Song".into(),
            artist: "Artist".into(),
            duration: 200.0,
        },
        manual: None,
        kind,
    })
}

#[tokio::test]
async fn all_four_adapters_parse_synthetic_responses() {
    let http = Mock::default();
    let q = query(SearchKind::Quick);
    let providers: Vec<Box<dyn Provider>> = vec![
        Box::new(Lrclib),
        Box::new(Netease),
        Box::new(Kugou),
        Box::new(QqMusic),
    ];
    for provider in providers {
        let c = provider.search(&http, &q).await.unwrap();
        assert_eq!(c.len(), 1, "{}", provider.name());
        assert_eq!(c[0].source, provider.name());
        assert_eq!(c[0].synced.len(), 3);
        assert!(q.exact(&c));
        if provider.name() == "QQ Music" {
            assert_eq!(c[0].synced[0].text, "One & Two");
        }
    }
    assert!(http
        .calls
        .lock()
        .unwrap()
        .iter()
        .all(|r| r.url.starts_with("https://")));
}

#[tokio::test]
async fn quick_stops_at_lrclib_deep_visits_all() {
    let http = Arc::new(Mock::default());
    let engine = SearchEngine::new(http.clone());
    let report = engine.search(&query(SearchKind::Quick)).await;
    assert_eq!(report.counts.len(), 1);
    assert_eq!(report.candidates[0].source, "LRCLIB");
    let report = engine.search(&query(SearchKind::Deep)).await;
    assert_eq!(report.counts.len(), 4);
    assert_eq!(report.candidates.len(), 4);
    assert!(report.errors.is_empty());
}

struct Slow;
#[async_trait]
impl Provider for Slow {
    fn name(&self) -> &'static str {
        "Slow"
    }
    async fn search(&self, _: &dyn Http, _: &Query) -> ProviderResult {
        tokio::time::sleep(Duration::from_secs(1)).await;
        Ok(vec![])
    }
}

#[tokio::test]
async fn deadline_is_reported_without_blocking_other_providers() {
    let engine = SearchEngine::with_providers(
        Arc::new(Mock::default()),
        Arc::new(Lrclib),
        vec![Arc::new(Slow)],
        Duration::from_millis(50),
    );
    let report = engine.search(&query(SearchKind::Deep)).await;
    assert!(report.errors.contains_key("Slow"));
    assert_eq!(report.candidates.len(), 1);
}

struct Broken;
#[async_trait]
impl Http for Broken {
    async fn json(&self, _: HttpRequest) -> Result<Value, String> {
        Ok(json!({"unexpected":"schema"}))
    }
}
#[tokio::test]
async fn malformed_success_is_not_an_empty_search() {
    let engine = SearchEngine::new(Arc::new(Broken));
    let q = query(SearchKind::Deep);
    let report = engine.search(&q).await;
    assert_eq!(report.errors.len(), 4);
    assert!(report.candidates.is_empty());
    for p in ["LRCLIB", "NetEase", "KuGou", "QQ Music"] {
        assert!(report.errors.contains_key(p));
    }
    assert!(!report.failure_message(&q).starts_with("No lyrics found"));
}
struct Partial;
#[async_trait]
impl Http for Partial {
    async fn json(&self, r: HttpRequest) -> Result<Value, String> {
        if r.query.iter().any(|(key, _)| key == "track_name") {
            Ok(
                json!([{"id":1,"trackName":"Song","artistName":"Artist","duration":200,"plainLyrics":"One\nTwo\nThree\nFour"}]),
            )
        } else {
            tokio::time::sleep(Duration::from_secs(1)).await;
            Err("late".into())
        }
    }
}
#[tokio::test]
async fn partial_candidate_survives_primary_deadline() {
    let engine = SearchEngine::with_providers(
        Arc::new(Partial),
        Arc::new(Lrclib),
        vec![],
        Duration::from_millis(50),
    );
    let report = engine.search(&query(SearchKind::Deep)).await;
    assert!(report.errors.contains_key("LRCLIB"));
    assert_eq!(report.candidates.len(), 1);
    assert_eq!(report.candidates[0].plain_lines.len(), 4);
}
struct Retry;
#[async_trait]
impl Http for Retry {
    async fn json(&self, r: HttpRequest) -> Result<Value, String> {
        if r.url.contains("mobilecdn") {
            Ok(
                json!({"data":{"info":[{"hash":"abc","songname":"Song","singername":"Artist","duration":200}]}}),
            )
        } else if r.url.contains("kugou.com/search") {
            Ok(json!({"candidates":[{"id":1,"accesskey":"a"},{"id":2,"accesskey":"b"}]}))
        } else if r.query.iter().any(|(k, v)| k == "id" && v == "1") {
            Err("HTTP 503".into())
        } else {
            Ok(json!({"content":STANDARD.encode(LRC)}))
        }
    }
}
#[tokio::test]
async fn kugou_tries_second_download_after_first_fails() {
    let result = Kugou
        .search(&Retry, &query(SearchKind::Quick))
        .await
        .unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].synced.len(), 3);
}

struct Empty;
#[async_trait]
impl Provider for Empty {
    fn name(&self) -> &'static str {
        "Empty"
    }
    async fn search(&self, _: &dyn Http, _: &Query) -> ProviderResult {
        Ok(vec![])
    }
}
struct Timed {
    name: &'static str,
    delay: u64,
}
#[async_trait]
impl Provider for Timed {
    fn name(&self) -> &'static str {
        self.name
    }
    async fn search(&self, _: &dyn Http, _: &Query) -> ProviderResult {
        tokio::time::sleep(Duration::from_millis(self.delay)).await;
        Ok(vec![lyrics_overlay_core::candidates::Candidate::from_raw(
            lyrics_overlay_core::candidates::RawCandidate {
                source: self.name,
                name: "Song",
                artist: "Artist",
                duration: 200.0,
                sim: 0.95,
                lrc: LRC,
                plain: "",
                verified: true,
            },
        )
        .unwrap()])
    }
}
#[tokio::test]
async fn quick_fallback_selection_is_independent_of_completion_order() {
    for (a, b) in [(1, 20), (20, 1)] {
        let engine = SearchEngine::with_providers(
            Arc::new(Mock::default()),
            Arc::new(Empty),
            vec![
                Arc::new(Timed {
                    name: "Preferred",
                    delay: a,
                }),
                Arc::new(Timed {
                    name: "Other",
                    delay: b,
                }),
            ],
            Duration::from_millis(200),
        );
        let report = engine.search(&query(SearchKind::Quick)).await;
        assert_eq!(report.candidates.len(), 2);
        assert_eq!(
            lyrics_overlay_core::candidates::choose(&report.candidates, 200.0, false)
                .unwrap()
                .0
                .source,
            "Preferred"
        );
        assert_eq!(report.candidates[1].source, "Other");
    }
}

struct Rows(Result<Value, String>);
#[async_trait]
impl Http for Rows {
    async fn json(&self, _: HttpRequest) -> Result<Value, String> {
        self.0.clone()
    }
}

#[tokio::test]
async fn lrclib_distinguishes_empty_invalid_mixed_and_rate_limited_rows() {
    let valid =
        json!({"id":1,"trackName":"Song","artistName":"Artist","duration":200,"syncedLyrics":LRC});
    for (response, count, error) in [
        (Ok(json!([])), 0, false),
        (Ok(json!([{"id":1,"trackName":false}])), 0, true),
        (
            Ok(json!([{"id":1,"trackName":false},valid.clone()])),
            1,
            true,
        ),
        (Err("HTTP 429".into()), 0, true),
    ] {
        let engine = SearchEngine::with_providers(
            Arc::new(Rows(response)),
            Arc::new(Lrclib),
            vec![],
            Duration::from_millis(200),
        );
        let q = query(SearchKind::Deep);
        let report = engine.search(&q).await;
        assert_eq!(report.candidates.len(), count);
        assert_eq!(report.errors.contains_key("LRCLIB"), error);
        if error {
            assert!(!report.failure_message(&q).starts_with("No lyrics found"));
        }
    }
}
