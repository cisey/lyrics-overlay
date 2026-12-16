//! LRC and JSON timing parsers. Timestamps are measured in seconds.
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::LazyLock;

/// One lyric line, with a finite timestamp.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub time: f64,
    pub text: String,
}

static TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[([0-9]+):([0-9]+(?:\.[0-9]+)?)\]").unwrap());
static BRACKET: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[[^\]]*\]").unwrap());
static OFFSET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\s*\[offset:\s*([+-]?[0-9]+)\s*\]\s*$").unwrap());
static ZH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(作词|作曲|编曲|制作人|制作|监制|词|曲|混音|母带|录音|和声|吉他|贝斯|鼓|弦乐|演唱|原唱|翻唱|出品|发行|策划|统筹|封面|OP|SP|ISRC)\s*[:：]").unwrap()
});
static EN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^\s*(lyrics?|words?|music|composed|composer|written|writers?|arranged|arranger|producer|produced|mixed|mixing|mastered|mastering|performed|vocals?|guitars?|bass|drums|keyboards?|publisher|label|artist|album|title|song)(\s+by)?\s*[:：]").unwrap()
});
static META: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[[^\]]*\]$").unwrap());

fn finalize(mut lines: Vec<Line>) -> Vec<Line> {
    lines.retain(|line| line.time.is_finite());
    lines.sort_by(|a, b| a.time.total_cmp(&b.time));
    lines
        .into_iter()
        .enumerate()
        .filter_map(|(i, line)| {
            if ZH.is_match(&line.text) || (i < 10 && EN.is_match(&line.text)) {
                None
            } else {
                Some(line)
            }
        })
        .collect()
}

/// Parse LRC, including repeated tags and the last offset header.
///
///     use lyrics_overlay_core::lyrics::parse_lrc;
///     assert_eq!(parse_lrc("[offset:500]\n[00:02]Example")[0].time, 1.5);
pub fn parse_lrc(text: &str) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut offset = 0.0;
    for row in text.lines() {
        if let Some(m) = OFFSET.captures(row) {
            offset = m[1]
                .parse::<f64>()
                .ok()
                .filter(|x| x.is_finite())
                .unwrap_or(0.0)
                / 1000.0;
            continue;
        }
        let content = BRACKET.replace_all(row, "").trim().to_owned();
        for tag in TAG.captures_iter(row) {
            if let (Ok(m), Ok(s)) = (tag[1].parse::<f64>(), tag[2].parse::<f64>()) {
                lines.push(Line {
                    time: m * 60.0 + s,
                    text: content.clone(),
                });
            }
        }
    }
    lines.retain(|line| line.time.is_finite());
    if offset != 0.0 {
        for line in &mut lines {
            line.time = (line.time - offset).max(0.0);
        }
    }
    finalize(lines)
}

/// Parse Musixmatch JSON or fall back to ordinary LRC.
pub fn parse_synced(text: &str) -> Vec<Line> {
    let trimmed = text.trim_start();
    let prefix: String = trimmed.chars().take(400).collect();
    if trimmed.starts_with('[') && prefix.contains("\"text\"") {
        if let Ok(Value::Array(items)) = serde_json::from_str::<Value>(trimmed) {
            let mut lines = Vec::new();
            for item in items {
                if !item.is_object() {
                    continue;
                }
                let t = &item["time"];
                let t = if t.is_object() { &t["total"] } else { t };
                let time = t.as_f64().or_else(|| t.as_str()?.parse().ok());
                if let Some(time) = time.filter(|t| t.is_finite()) {
                    let content = item["text"].as_str().unwrap_or("").trim().to_owned();
                    lines.push(Line {
                        time,
                        text: content,
                    });
                }
            }
            if !lines.is_empty() {
                return finalize(lines);
            }
        }
    }
    parse_lrc(text)
}

/// Remove blank lines and standalone metadata from unsynced lyrics.
pub fn clean_plain(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !META.is_match(s))
        .map(str::to_owned)
        .collect()
}

/// Spread unsynced lines over the duration, with the legacy lead/tail rules.
pub fn estimate_times(n: usize, duration: f64) -> Vec<f64> {
    if n == 0 {
        return Vec::new();
    }
    if duration.is_finite() && duration > 30.0 {
        let lead = 12.0_f64.min(duration * 0.05);
        let tail = 10.0_f64.min(duration * 0.05);
        let step = (duration - lead - tail).max(n as f64) / n as f64;
        (0..n).map(|i| lead + i as f64 * step).collect()
    } else {
        (0..n).map(|i| 4.0 * i as f64).collect()
    }
}
