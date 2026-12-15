use async_trait::async_trait;
use base64::{engine::general_purpose::STANDARD,Engine};
use lyrics_overlay_core::{providers::{Http,HttpRequest,Provider,Lrclib,Netease,Kugou,QqMusic,Query,SearchEngine,ProviderResult},state::{SearchRequest,SearchKind,Song}};
use serde_json::{json,Value};
use std::{sync::{Arc,Mutex},time::Duration};

const LRC:&str="[00:01]One\n[00:02]Two\n[00:03]Three";

#[derive(Default)]
struct Mock {calls:Mutex<Vec<HttpRequest>>}

#[async_trait]
impl Http for Mock {
    async fn json(&self,r:HttpRequest)->Result<Value,String>{
        let url=r.url.clone();
        self.calls.lock().unwrap().push(r);
        let result=if url.contains("lrclib"){
            json!([{"id":1,"trackName":"Song","artistName":"Artist","duration":200,"syncedLyrics":LRC},{"id":2,"trackName":"Song","artistName":"Artist","instrumental":true,"syncedLyrics":LRC}])
        }else if url.contains("get/web"){
            json!({"result":{"songs":[{"id":2,"name":"Song","artists":[{"name":"Artist"}],"duration":200000}]}})
        }else if url.contains("163.com/api/song/lyric"){
            json!({"lrc":{"lyric":LRC}})
        }else if url.contains("mobilecdn"){
            json!({"data":{"info":[{"hash":"abc","songname":"Song","singername":"Artist","duration":200}]}})
        }else if url.contains("kugou.com/search"){
            json!({"candidates":[{"id":3,"accesskey":"fixture"}]})
        }else if url.contains("kugou.com/download"){
            json!({"content":STANDARD.encode(LRC)})
        }else if url.contains("client_search_cp"){
            json!({"data":{"song":{"list":[{"mid":"x","name":"Song","singer":[{"name":"Artist"}],"interval":200}]}}})
        }else if url.contains("fcg_query_lyric"){
            json!({"lyric":STANDARD.encode("[00:01]One &amp; Two\n[00:02]Two\n[00:03]Three")})
        }else{return Err("unexpected URL".into());};
        Ok(result)
    }
}

fn query(kind:SearchKind)->Query{
    Query::from_request(&SearchRequest{generation:1,song:Song{title:"Song".into(),artist:"Artist".into(),duration:200.0},manual:None,kind})
}

#[tokio::test]
async fn all_four_adapters_parse_synthetic_responses(){
    let http=Mock::default();
    let q=query(SearchKind::Quick);
    let providers:Vec<Box<dyn Provider>>=vec![Box::new(Lrclib),Box::new(Netease),Box::new(Kugou),Box::new(QqMusic)];
    for provider in providers{
        let c=provider.search(&http,&q).await.unwrap();
        assert_eq!(c.len(),1, "{}",provider.name());
        assert_eq!(c[0].source,provider.name());
        assert_eq!(c[0].synced.len(),3);
        assert!(q.exact(&c));
        if provider.name()=="QQ Music"{assert_eq!(c[0].synced[0].text,"One & Two");}
    }
    assert!(http.calls.lock().unwrap().iter().all(|r|r.url.starts_with("https://")));
}

#[tokio::test]
async fn quick_stops_at_lrclib_deep_visits_all(){
    let http=Arc::new(Mock::default());
    let engine=SearchEngine::new(http.clone());
    let report=engine.search(&query(SearchKind::Quick)).await;
    assert_eq!(report.counts.len(),1);
    assert_eq!(report.candidates[0].source,"LRCLIB");
    let report=engine.search(&query(SearchKind::Deep)).await;
    assert_eq!(report.counts.len(),4);
    assert_eq!(report.candidates.len(),4);
    assert!(report.errors.is_empty());
}

struct Slow;
#[async_trait]
impl Provider for Slow {
    fn name(&self)->&'static str{"Slow"}
    async fn search(&self,_:&dyn Http,_:&Query)->ProviderResult{
        tokio::time::sleep(Duration::from_secs(1)).await;
        Ok(vec![])
    }
}

#[tokio::test]
async fn deadline_is_reported_without_blocking_other_providers(){
    let engine=SearchEngine::with_providers(Arc::new(Mock::default()),Arc::new(Lrclib),vec![Arc::new(Slow)],Duration::from_millis(50));
    let report=engine.search(&query(SearchKind::Deep)).await;
    assert!(report.errors.contains_key("Slow"));
    assert_eq!(report.candidates.len(),1);
}
