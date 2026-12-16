//! HTTPS-only JSON transport with per-request time and response-size limits.
use async_trait::async_trait;
use serde_json::Value;
use std::time::Duration;

const MAX_BODY: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequest {
    pub url: String,
    pub query: Vec<(String, String)>,
    pub form: Option<Vec<(String, String)>>,
    pub referer: Option<String>,
}

impl HttpRequest {
    pub fn get(url: &str, query: &[(&str, &str)]) -> Self {
        Self {
            url: url.into(),
            query: query
                .iter()
                .map(|(k, v)| ((*k).into(), (*v).into()))
                .collect(),
            form: None,
            referer: None,
        }
    }
    pub fn form(mut self, form: &[(&str, &str)]) -> Self {
        self.form = Some(
            form.iter()
                .map(|(k, v)| ((*k).into(), (*v).into()))
                .collect(),
        );
        self
    }
    pub fn referer(mut self, value: &str) -> Self {
        self.referer = Some(value.into());
        self
    }
}

#[async_trait]
pub trait Http: Send + Sync {
    async fn json(&self, request: HttpRequest) -> Result<Value, String>;
    async fn text(&self, _request: HttpRequest) -> Result<String, String> {
        Err("HTML transport unavailable".into())
    }
}

pub struct ReqwestHttp {
    client: reqwest::Client,
}

fn same_origin(first: &reqwest::Url, next: &reqwest::Url) -> bool {
    first.scheme() == "https"
        && next.scheme() == "https"
        && first.host_str() == next.host_str()
        && first.port_or_known_default() == next.port_or_known_default()
        && next.username().is_empty()
        && next.password().is_none()
}

impl ReqwestHttp {
    pub fn new() -> Result<Self, reqwest::Error> {
        let client = reqwest::Client::builder()
            .user_agent("LyricsOverlay-Rust/0.1 (https://github.com/cisey/lyrics-overlay)")
            .https_only(true)
            .referer(false)
            .redirect(reqwest::redirect::Policy::custom(|attempt| {
                // Do not forward search metadata, explicit Referer, or key-bearing query to another origin.
                let Some(first) = attempt.previous().first() else {
                    return attempt.stop();
                };
                if attempt.previous().len() >= 3 || !same_origin(first, attempt.url()) {
                    attempt.stop()
                } else {
                    attempt.follow()
                }
            }))
            .connect_timeout(Duration::from_secs(4))
            .timeout(Duration::from_secs(8))
            .build()?;
        Ok(Self { client })
    }
}

/// Parse JSON or a traditional JSONP callback. Never evaluate JavaScript.
pub fn parse_json_body(body: &str) -> Result<Value, String> {
    let text = body.trim_start_matches('\u{feff}').trim();
    if let Ok(value) = serde_json::from_str(text) {
        return Ok(value);
    }
    let (name, rest) = text.split_once('(').ok_or("invalid JSON response")?;
    if name.is_empty()
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '$'))
    {
        return Err("invalid JSONP callback".into());
    }
    let rest = rest.trim_end_matches(';').trim_end();
    let inner = rest.strip_suffix(')').ok_or("invalid JSONP response")?;
    serde_json::from_str(inner).map_err(|_| "invalid JSONP payload".into())
}

impl ReqwestHttp {
    async fn body(&self, request: HttpRequest) -> Result<String, String> {
        let mut builder = if let Some(form) = request.form {
            self.client.post(&request.url).form(&form)
        } else {
            self.client.get(&request.url)
        };
        builder = builder.query(&request.query);
        if let Some(referer) = request.referer {
            builder = builder.header(reqwest::header::REFERER, referer);
        }
        let mut response = builder
            .send()
            .await
            .map_err(|e| e.without_url().to_string())?
            .error_for_status()
            .map_err(|e| e.without_url().to_string())?;
        if response.status().is_redirection() {
            return Err("redirect refused".into());
        }
        if response
            .content_length()
            .is_some_and(|n| n > MAX_BODY as u64)
        {
            return Err("response too large".into());
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|e| e.without_url().to_string())?
        {
            if bytes.len().saturating_add(chunk.len()) > MAX_BODY {
                return Err("response too large".into());
            }
            bytes.extend_from_slice(&chunk);
        }
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}

#[async_trait]
impl Http for ReqwestHttp {
    async fn json(&self, request: HttpRequest) -> Result<Value, String> {
        parse_json_body(&self.body(request).await?)
    }
    async fn text(&self, request: HttpRequest) -> Result<String, String> {
        self.body(request).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn redirect_origin_boundary() {
        let url = |s: &str| reqwest::Url::parse(s).unwrap();
        let base = url("https://api.musixmatch.com/search?apikey=fixture");
        assert!(same_origin(&base, &url("https://api.musixmatch.com/next")));
        assert!(!same_origin(&base, &url("https://example.org/next")));
        assert!(!same_origin(&base, &url("http://api.musixmatch.com/next")));
        assert!(!same_origin(
            &base,
            &url("https://api.musixmatch.com:8443/next")
        ));
    }
    #[test]
    fn json_and_jsonp() {
        assert_eq!(parse_json_body("\u{feff} {\"a\":1}").unwrap()["a"], 1);
        assert_eq!(parse_json_body("callback({\"a\":1});").unwrap()["a"], 1);
        assert!(parse_json_body("alert(1);alert(2)").is_err());
    }
}
