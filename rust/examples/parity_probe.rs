//! Read synthetic fixture requests from stdin and emit comparable JSON.
use lyrics_overlay_core::{
    candidates::{build_alts, choose, Candidate, RawCandidate},
    lyrics::{clean_plain, estimate_times, parse_lrc, parse_synced},
    matching::{clean_title, guess_pairs, make_queries, norm_tokens, pair_sim, title_score},
    playback::clamped_index,
};
use serde_json::{json, Value};
use std::io::{self, Read};

fn s(v: &Value) -> &str {
    v.as_str().expect("fixture string")
}
fn n(v: &Value) -> f64 {
    v.as_f64().expect("fixture number")
}
fn evaluate(v: &Value) -> Value {
    match s(&v["op"]) {
        "normalize" => json!(norm_tokens(s(&v["text"]))),
        "clean_title" => json!(clean_title(s(&v["text"]))),
        "pairs" => {
            let pairs = guess_pairs(s(&v["title"]), s(&v["artist"]));
            json!({"queries":make_queries(&pairs),"pairs":pairs})
        }
        "title_score" => json!(title_score(&norm_tokens(s(&v["query"])), s(&v["name"]))),
        "pair_score" => json!(pair_sim(
            &norm_tokens(s(&v["artist"])),
            &norm_tokens(s(&v["title"])),
            s(&v["name"]),
            s(&v["candidate_artist"])
        )),
        "lrc" | "synced" => {
            let lines = if s(&v["op"]) == "lrc" {
                parse_lrc(s(&v["text"]))
            } else {
                parse_synced(s(&v["text"]))
            };
            json!({"times":lines.iter().map(|l|l.time).collect::<Vec<_>>(),"lines":lines.iter().map(|l|&l.text).collect::<Vec<_>>()})
        }
        "plain" => json!(clean_plain(s(&v["text"]))),
        "estimate" => json!(estimate_times(
            v["count"].as_u64().unwrap() as usize,
            n(&v["duration"])
        )),
        "index" => {
            let times: Vec<f64> = serde_json::from_value(v["times"].clone()).unwrap();
            json!(clamped_index(
                &times,
                n(&v["position"]),
                v["scroll"].as_i64().unwrap() as isize
            ))
        }
        "rank" => {
            let cands: Vec<Candidate> = v["candidates"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|c| {
                    Candidate::from_raw(RawCandidate {
                        source: s(&c["source"]),
                        name: s(&c["name"]),
                        artist: s(&c["artist"]),
                        duration: n(&c["duration"]),
                        sim: n(&c["sim"]),
                        lrc: s(&c["lrc"]),
                        plain: s(&c["plain"]),
                        verified: c["verified"].as_bool().unwrap(),
                    })
                })
                .collect();
            let duration = n(&v["duration"]);
            let manual = v["manual"].as_bool().unwrap();
            let choice = choose(&cands, duration, manual);
            let alts = build_alts(choice.as_ref().map(|(c, _)| *c), &cands, duration, manual);
            json!({"choice":choice.map(|(c,n)|json!([c.source,n])),"alts":alts.iter().map(|(c,n)|json!([c.source,n])).collect::<Vec<_>>()})
        }
        _ => panic!("unknown fixture operation"),
    }
}
fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let fixtures: Vec<Value> = serde_json::from_str(&input).unwrap();
    if std::env::args().any(|a| a == "--benchmark") {
        use std::{hint::black_box, time::Instant};
        const ROUNDS: usize = 100;
        for fixture in &fixtures {
            black_box(evaluate(fixture));
        }
        let mut samples = Vec::new();
        for _ in 0..7 {
            let start = Instant::now();
            for _ in 0..ROUNDS {
                for fixture in &fixtures {
                    black_box(evaluate(black_box(fixture)));
                }
            }
            samples.push(start.elapsed().as_secs_f64());
        }
        println!(
            "{}",
            json!({"rounds":ROUNDS,"fixtures":fixtures.len(),"seconds":samples})
        );
    } else {
        println!(
            "{}",
            json!(fixtures.iter().map(evaluate).collect::<Vec<_>>())
        );
    }
}
