//! Title normalization, candidate query generation and scoring.
use regex::Regex;
use std::{collections::HashSet, sync::LazyLock};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

static BRACKET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\([^)]*\)|\[[^\]]*\]|\{[^}]*\}").unwrap());
static INNER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(([^)]*)\)|\[([^\]]*)\]|\{([^}]*)\}").unwrap());
static JUNK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(official\s+(music\s+)?video|official\s+audio|official\s+lyric\s+video|lyrics?\s+video|video\s+clip|resmi\s+klip|şarkı\s+sözleri|sarki\s+sozleri|sözleri|sozleri|lyrics?|audio|visuali[sz]er|klip|4k|hd|hq)\b").unwrap()
});
static DASH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+[–—-]\s+").unwrap());
static LONG_DASH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+[–—]\s+").unwrap());
static TOPIC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\s*-\s*Topic$").unwrap());
static VEVO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)VEVO$").unwrap());
static FEAT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\s*\b(feat|ft)\b\.?.*$").unwrap());

const JUNK_TOKENS: &[&str] = &[
    "remastered",
    "remaster",
    "remastering",
    "live",
    "version",
    "edit",
    "radio",
    "original",
    "mix",
    "explicit",
    "feat",
    "ft",
    "official",
    "video",
    "audio",
    "lyrics",
    "lyric",
    "hd",
    "hq",
];

/// Normalize case, Turkish dotted/dotless I and accents.
///
///     use lyrics_overlay_core::matching::norm_tokens;
///     assert_eq!(norm_tokens("Işıklar İçinde Café"), ["isiklar", "icinde", "cafe"]);
pub fn norm_tokens(s: &str) -> Vec<String> {
    let normalized: String = s
        .replace('ı', "i")
        .replace('İ', "I")
        .to_lowercase()
        .nfkd()
        .filter(|c| !is_combining_mark(*c))
        .collect();
    normalized
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Fraction of query words found in title or artist.
pub fn similarity(q: &[String], name: &str, artist: &str) -> f64 {
    if q.is_empty() {
        return 1.0;
    }
    let pool: HashSet<_> = norm_tokens(name)
        .into_iter()
        .chain(norm_tokens(artist))
        .collect();
    if pool.is_empty() {
        return 0.6;
    }
    q.iter().filter(|t| pool.contains(*t)).count() as f64 / q.len() as f64
}

/// Compare title tokens and penalize unrelated extra words.
pub fn title_score(q: &[String], name: &str) -> f64 {
    if q.is_empty() {
        return 1.0;
    }
    let qs: HashSet<_> = q.iter().cloned().collect();
    let mut variants = vec![BRACKET.replace_all(name, " ").into_owned()];
    variants.extend(INNER.captures_iter(name).filter_map(|m| {
        (1..=3).find_map(|i| {
            m.get(i)
                .map(|v| v.as_str().to_owned())
                .filter(|s| !s.is_empty())
        })
    }));
    variants.push(name.to_owned());
    variants
        .iter()
        .map(|v| {
            let cs: HashSet<_> = norm_tokens(v)
                .into_iter()
                .filter(|t| !JUNK_TOKENS.contains(&t.as_str()) || qs.contains(t))
                .collect();
            qs.intersection(&cs).count() as f64 / qs.len().max(cs.len()) as f64
        })
        .fold(0.0, f64::max)
}

/// Check known artist metadata against both candidate fields.
pub fn artist_ok(q: &[String], artist: &str, name: &str) -> bool {
    let a = norm_tokens(artist);
    if q.is_empty() || a.is_empty() {
        return true;
    }
    let pool: HashSet<_> = a.into_iter().chain(norm_tokens(name)).collect();
    q.iter().filter(|t| pool.contains(*t)).count() as f64 / q.len() as f64 >= 0.5
}

/// Title score with a penalty for conflicting artist metadata.
pub fn pair_sim(a: &[String], t: &[String], name: &str, artist: &str) -> f64 {
    title_score(t, name) * if artist_ok(a, artist, name) { 1.0 } else { 0.5 }
}

fn trim_title(t: &str) -> &str {
    t.trim_matches(|c| matches!(c, ' ' | '-' | '–' | '—' | ':'))
}

/// Remove common YouTube title decoration.
pub fn clean_title(title: &str) -> String {
    let t = title.replace('｜', "|").replace('•', " ");
    let t = BRACKET.replace_all(&t, " ");
    let parts: Vec<_> = t
        .split('|')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    let selected = if t.contains('|') && !parts.is_empty() {
        parts
            .iter()
            .copied()
            .find(|p| DASH.is_match(p))
            .or_else(|| {
                parts
                    .iter()
                    .copied()
                    .find(|p| !trim_title(&JUNK.replace_all(p, " ")).is_empty())
            })
            .unwrap_or(parts[0])
    } else {
        t.as_ref()
    };
    let t = LONG_DASH.replace_all(selected, " - ");
    let t = JUNK.replace_all(&t, " ");
    trim_title(&t.split_whitespace().collect::<Vec<_>>().join(" ")).to_owned()
}

/// Remove common channel suffixes.
pub fn clean_artist(artist: &str) -> String {
    let a = TOPIC.replace_all(artist, "");
    VEVO.replace_all(&a, "").trim().to_owned()
}

/// Generate at most six artist/title interpretations.
pub fn guess_pairs(title: &str, artist: &str) -> Vec<(String, String)> {
    let t = clean_title(title);
    let a = clean_artist(artist);
    let mut pairs = Vec::new();
    if let Some((left, right)) = t.split_once(" - ") {
        let (left, right) = (left.trim(), right.trim());
        pairs.push((left.to_owned(), right.to_owned()));
        pairs.push((right.to_owned(), left.to_owned()));
        if !a.is_empty() {
            pairs.push((a.clone(), left.to_owned()));
        }
    }
    if !t.is_empty() {
        pairs.push((a, t));
    }
    let (mut out, mut same, mut seen) = (Vec::new(), Vec::new(), HashSet::new());
    for (x, y) in pairs {
        for yy in [y.clone(), FEAT.replace_all(&y, "").trim().to_owned()] {
            let key = (x.to_lowercase(), yy.to_lowercase());
            if yy.is_empty() || !seen.insert(key.clone()) {
                continue;
            }
            if key.0 == key.1 {
                same.push((x.clone(), yy));
            } else {
                out.push((x.clone(), yy));
            }
        }
    }
    if out.is_empty() {
        out = same;
    }
    out.truncate(6);
    out
}

/// Generate at most six distinct provider queries in legacy order.
pub fn make_queries(pairs: &[(String, String)]) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for (a, t) in pairs {
        for q in [format!("{a} {t}").trim().to_owned(), t.clone()] {
            if !q.is_empty() && seen.insert(q.to_lowercase()) {
                out.push(q);
            }
        }
    }
    out.truncate(6);
    out
}
