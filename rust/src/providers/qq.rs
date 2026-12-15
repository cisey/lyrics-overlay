//! QQ Music search and timed lyrics (unofficial interface).
use super::{artists,items,num,sort_tracks,string,Http,HttpRequest,Provider,ProviderResult,Query,Track};
use async_trait::async_trait;
use base64::{engine::general_purpose::STANDARD,Engine};

pub struct QqMusic;
const REFERER:&str="https://y.qq.com/";

fn fallback(a:String,b:&serde_json::Value)->String{if a.is_empty(){string(b)}else{a}}

#[async_trait]
impl Provider for QqMusic {
    fn name(&self)->&'static str{"QQ Music"}
    async fn search(&self,http:&dyn Http,q:&Query)->ProviderResult{
        let(mut out,mut ok,mut last)=(Vec::new(),false,None);
        for query in q.queries.iter().take(3){
            let request=HttpRequest::get("https://c.y.qq.com/soso/fcgi-bin/client_search_cp",&[("w",query),("format","json"),("p","1"),("n","6"),("new_json","1")]).referer(REFERER);
            let data=match http.json(request).await{Ok(v)=>{ok=true;v},Err(e)=>{last=Some(e);continue}};
            let mut tracks:Vec<_>=items(&data["data"]["song"]["list"]).filter_map(|r|
                Track::new(fallback(string(&r["mid"]),&r["songmid"]),fallback(string(&r["name"]),&r["songname"]),artists(&r["singer"]),num(&r["interval"]),q)).collect();
            sort_tracks(&mut tracks,q.duration);
            for t in tracks.iter().take(2){
                let request=HttpRequest::get("https://c.y.qq.com/lyric/fcgi-bin/fcg_query_lyric_new.fcg",&[("songmid",&t.id),("format","json"),("nobase64","1"),("g_tk","5381")]).referer(REFERER);
                match http.json(request).await{
                    Ok(v)=>{
                        let mut lrc=string(&v["lyric"]);
                        if !lrc.contains('['){if let Ok(bytes)=STANDARD.decode(&lrc){lrc=String::from_utf8_lossy(&bytes).into_owned();}}
                        if let Some(c)=t.candidate(self.name(),&html_escape::decode_html_entities(&lrc),""){out.push(c);}
                    }
                    Err(e)=>last=Some(e),
                }
            }
            if q.exact(&out){break;}
        }
        if !ok{if let Some(e)=last{return Err(e);}}
        Ok(out)
    }
}
