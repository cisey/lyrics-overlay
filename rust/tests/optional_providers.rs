use async_trait::async_trait;
use lyrics_overlay_core::{
    providers::{Genius, Http, HttpRequest, Megalobiz, Musixmatch, Provider, Query},
    state::{SearchKind, SearchRequest, Song},
};
use serde_json::{json, Value};

struct Mock;
#[async_trait]
impl Http for Mock {
    async fn json(&self, r: HttpRequest) -> Result<Value, String> {
        if r.url.ends_with("track.search") {
            assert!(r.query.iter().any(|(k, v)| k == "apikey" && v == "fixture"));
            Ok(
                json!({"message":{"header":{"status_code":200},"body":{"track_list":[{"track":{"track_id":1,"track_name":"Song","artist_name":"Artist","track_length":200}}]}}}),
            )
        } else if r.url.ends_with("track.subtitle.get") {
            Ok(
                json!({"message":{"header":{"status_code":200},"body":{"subtitle":{"subtitle_body":"[00:01]One\n[00:02]Two\n[00:03]Three"}}}}),
            )
        } else if r.url.contains("genius.com/api/search") {
            Ok(
                json!({"response":{"sections":[{"hits":[{"type":"song","result":{"title":"Song","primary_artist":{"name":"Artist"},"url":"https://genius.com/Artist-song-lyrics"}}]}]}}),
            )
        } else {
            Err("unexpected request".into())
        }
    }
    async fn text(&self, r: HttpRequest) -> Result<String, String> {
        if r.url.ends_with("/search/all") {
            Ok(r#"<a href="/lrc/maker/artist-song.123">Artist Song (lyrics)</a>"#.into())
        } else if r.url.ends_with(".123") {
            Ok(
                r#"<div id="lrc_123_details">[00:01]One<br>[00:02]Two<br>[00:03]Three</div>"#
                    .into(),
            )
        } else if r.url.ends_with("-lyrics") {
            Ok(r#"<div data-lyrics-container="true">One <span>word</span><br>Two<br>Three<br>Four</div>"#.into())
        } else {
            Err("unexpected request".into())
        }
    }
}

fn query() -> Query {
    Query::from_request(&SearchRequest {
        generation: 1,
        song: Song {
            title: "Song".into(),
            artist: "Artist".into(),
            duration: 200.0,
        },
        manual: None,
        kind: SearchKind::Deep,
    })
}

#[tokio::test]
async fn optional_sources_parse_synthetic_fixtures() {
    let q = query();
    assert!(Musixmatch::new(" ".into()).is_none());
    let mxm = Musixmatch::new("fixture".into())
        .unwrap()
        .search(&Mock, &q)
        .await
        .unwrap();
    assert_eq!(mxm.len(), 1);
    assert!(mxm[0].verified);
    let mega = Megalobiz.search(&Mock, &q).await.unwrap();
    assert_eq!(mega[0].synced.len(), 3);
    assert!(!mega[0].verified);
    let genius = Genius.search(&Mock, &q).await.unwrap();
    assert_eq!(genius[0].plain_lines, ["One word", "Two", "Three", "Four"]);
    assert!(!genius[0].verified);
}
