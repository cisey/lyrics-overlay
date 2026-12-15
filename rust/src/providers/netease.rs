//! NetEase search and timed lyric retrieval (unofficial interface).
use super::{artists,items,num,sort_tracks,string,Http,HttpRequest,Provider,ProviderResult,Query,Track};
use async_trait::async_trait;

pub struct Netease;
const REFERER:&str="https://music.163.com/";

#[async_trait]
impl Provider for Netease {
    fn name(&self)->&'static str{"NetEase"}
    async fn search(&self,http:&dyn Http,q:&Query)->ProviderResult{
        let(mut out,mut ok,mut last)=(Vec::new(),false,None);
        for query in q.queries.iter().take(3){
            let request=HttpRequest::get("https://music.163.com/api/search/get/web",&[("csrf_token","")])
                .form(&[("s",query),("type","1"),("limit","6"),("offset","0")]).referer(REFERER);
            let data=match http.json(request).await{Ok(v)=>{ok=true;v},Err(e)=>{last=Some(e);continue}};
            let mut tracks:Vec<_>=items(&data["result"]["songs"]).filter_map(|r|{
                let a=if r["artists"].is_array(){&r["artists"]}else{&r["ar"]};
                let duration=if num(&r["duration"])>0.0{num(&r["duration"])}else{num(&r["dt"])};
                Track::new(string(&r["id"]),string(&r["name"]),artists(a),duration/1000.0,q)
            }).collect();
            sort_tracks(&mut tracks,q.duration);
            for t in tracks.iter().take(2){
                let request=HttpRequest::get("https://music.163.com/api/song/lyric",&[("id",&t.id),("lv","1"),("kv","1"),("tv","-1")]).referer(REFERER);
                match http.json(request).await{
                    Ok(v)=>{let lrc=string(&v["lrc"]["lyric"]);if lrc.contains('[') && !lrc.contains("纯音乐"){if let Some(c)=t.candidate(self.name(),&lrc,""){out.push(c);}}},
                    Err(e)=>last=Some(e),
                }
            }
            if q.exact(&out){break;}
        }
        if !ok{if let Some(e)=last{return Err(e);}}
        Ok(out)
    }
}
