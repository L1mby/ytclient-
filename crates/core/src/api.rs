//! Клиент Piped API: поиск видео и метаданные стримов.

use crate::playlist::PlaylistDetails;
use serde::{Deserialize, Serialize};

/// Минимальный клиент Piped-инстанса.
pub struct PipedClient {
    agent: ureq::Agent,
    base_url: String,
}

impl PipedClient {
    pub fn new(base_url: &str) -> Self {
        Self {
            agent: ureq::AgentBuilder::new()
                .timeout(std::time::Duration::from_secs(10))
                .build(),
            base_url: base_url.trim_end_matches('/').to_owned(),
        }
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Поиск видео: GET /search?q=...&filter=videos
    pub fn search(&self, query: &str) -> Result<SearchResponse, Box<dyn std::error::Error>> {
        let url = format!(
            "{}/search?q={}&filter=videos",
            self.base_url,
            urlencode(query)
        );
        let res = self.agent.get(&url).call()?;
        Ok(res.into_json()?)
    }

    /// Метаданные и список стримов видео: GET /streams/{id}
    pub fn video(&self, id: &str) -> Result<VideoStreams, Box<dyn std::error::Error>> {
        let url = format!("{}/streams/{}", self.base_url, id);
        let res = self.agent.get(&url).call()?;
        Ok(res.into_json()?)
    }

    /// Тренды в регионе (ISO-код страны, например "RU").
    pub fn trending(&self, region: &str) -> Result<Vec<StreamItem>, Box<dyn std::error::Error>> {
        let url = format!("{}/trending?region={}", self.base_url, urlencode(region));
        let res = self.agent.get(&url).call()?;
        Ok(res.into_json()?)
    }

    /// Плейлист по ID: метаданные и видео.
    pub fn playlist(&self, id: &str) -> Result<PlaylistDetails, Box<dyn std::error::Error>> {
        let url = format!("{}/playlists/{}", self.base_url, urlencode(id));
        let res = self.agent.get(&url).call()?;
        Ok(res.into_json()?)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResponse {
    pub items: Vec<StreamItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamItem {
    pub url: String,
    pub title: String,
    pub uploader_name: Option<String>,
    pub duration: Option<i64>,
    pub views: Option<i64>,
    pub thumbnail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoStreams {
    pub title: String,
    pub uploader: String,
    #[serde(default)]
    pub audio_streams: Vec<MediaStream>,
    #[serde(default)]
    pub video_streams: Vec<MediaStream>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaStream {
    pub url: String,
    pub quality: Option<String>,
    pub video_only: Option<bool>,
}

/// Процентное кодирование для query-параметров (без внешних зависимостей).
pub fn urlencode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = r#"{
        "items": [{
            "url": "/watch?v=dQw4w9WgXcQ",
            "title": "Test video",
            "uploaderName": "Tester",
            "duration": 213,
            "views": 1000,
            "thumbnail": "https://example.test/t.jpg"
        }],
        "nextpage": null
    }"#;

    #[test]
    fn parses_search_response() {
        let r: SearchResponse = serde_json::from_str(FIXTURE).unwrap();
        assert_eq!(r.items.len(), 1);
        assert_eq!(r.items[0].title, "Test video");
        assert_eq!(r.items[0].duration, Some(213));
    }

    #[test]
    fn urlencodes_query() {
        assert_eq!(urlencode("hello world"), "hello%20world");
    }
}
