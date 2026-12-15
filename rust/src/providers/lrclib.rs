//! LRCLIB structured and free-text search.
use super::{Http,HttpRequest,Provider,ProviderResult,Query,Track,items,num,string};
use async_trait::async_trait;
use std::collections::HashSet;

pub struct Lrclib;

#[async_trait]
impl Provider for Lrclib {
    fn name(&self)->&'static str{"LRCLIB"}
    async fn search(&self,http:&dyn Http,q:&Query)->ProviderResult{
        let url="https://lrclib.net/api/search";
        let mut requests=Vec::new();
        if q.manual.is_none(){
            for (a,t) in q.pairs.iter().take(3).filter(|(a,_)|!a.is_empty()){
                requests.push(HttpRequest::get(url,&[("track_name",t),("artist_name",a)]));
            }
        }
        for query in q.queries.iter().take(4){requests.push(HttpRequest::get(url,&[("q",query)]));}
        let(mut out,mut seen,mut ok,mut last)=(Vec::new(),HashSet::new(),false,None);
        for request in requests{
            match http.json(request).await{
                Ok(data)=>{
                    ok=true;
                    for row in items(&data){
                        let id=string(&row["id"]);
                        if !seen.insert(id.clone()) || row["instrumental"].as_bool()==Some(true){continue;}
                        if let Some(t)=Track::new(id,string(&row["trackName"]),string(&row["artistName"]),num(&row["duration"]),q){
                            if let Some(c)=t.candidate(self.name(),&string(&row["syncedLyrics"]),&string(&row["plainLyrics"])){out.push(c);}
                        }
                    }
                }
                Err(e)=>last=Some(e),
            }
            if q.exact(&out){break;}
        }
        if !ok {if let Some(e)=last{return Err(e);}}
        Ok(out)
    }
}
