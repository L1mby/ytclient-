//! FFI-слой для Kotlin: экспорт функций ядра через uniffi.

use crate::api::PipedClient;

/// Публичные Piped-инстансы: пробуются по порядку, если основной не отвечает.
const FALLBACK_INSTANCES: &[&str] = &[
    "https://api.piped.private.coffee",
    "https://pipedapi.ducks.party",
    "https://pipedapi.kavin.rocks",
    "https://pipedapi.adminforge.de",
    "https://pipedapi.reallyaweso.me",
];

/// Выполняет запрос через основной инстанс, при сбое перебирает резервные.
fn with_fallback<F, T>(primary: &str, request: F) -> Result<T, CoreError>
where
    F: Fn(&PipedClient) -> Result<T, Box<dyn std::error::Error>>,
{
    let mut urls = vec![primary.to_owned()];
    for u in FALLBACK_INSTANCES {
        if !urls.iter().any(|x| x == u) {
            urls.push((*u).to_owned());
        }
    }
    let mut last = String::new();
    for url in urls {
        let client = PipedClient::new(&url);
        match request(&client) {
            Ok(v) => return Ok(v),
            Err(e) => last = format!("{url}: {e}"),
        }
    }
    Err(CoreError::Network(last))
}

/// Типизированная ошибка ядра для FFI.
#[derive(Debug, uniffi::Error, thiserror::Error)]
pub enum CoreError {
    #[error("network: {0}")]
    Network(String),
    #[error("parse: {0}")]
    Parse(String),
}

/// Версия ядра.
#[uniffi::export]
pub fn core_version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

/// Поиск видео на Piped-инстансе, возвращает JSON.
#[uniffi::export]
pub fn search_videos(base_url: String, query: String) -> Result<String, CoreError> {
    let resp = with_fallback(&base_url, |c| c.search(&query))?;
    serde_json::to_string(&resp).map_err(|e| CoreError::Parse(e.to_string()))
}

/// Метаданные и стримы видео по ID, возвращает JSON.
#[uniffi::export]
pub fn get_video_details(base_url: String, id: String) -> Result<String, CoreError> {
    let resp = with_fallback(&base_url, |c| c.video(&id))?;
    serde_json::to_string(&resp).map_err(|e| CoreError::Parse(e.to_string()))
}

/// Тренды в регионе (ISO-код страны, например "RU"), возвращает JSON.
#[uniffi::export]
pub fn trending_videos(base_url: String, region: String) -> Result<String, CoreError> {
    let items = with_fallback(&base_url, |c| c.trending(&region))?;
    serde_json::to_string(&items).map_err(|e| CoreError::Parse(e.to_string()))
}

/// Плейлист по ID: метаданные и видео, возвращает JSON.
#[uniffi::export]
pub fn get_playlist(base_url: String, id: String) -> Result<String, CoreError> {
    let resp = with_fallback(&base_url, |c| c.playlist(&id))?;
    serde_json::to_string(&resp).map_err(|e| CoreError::Parse(e.to_string()))
}

/// Строит аргументы CLI byedpi из JSON-конфигурации прокси.
#[uniffi::export]
pub fn proxy_args(config_json: String) -> Result<Vec<String>, CoreError> {
    let cfg: crate::config::ProxyConfig = serde_json::from_str(&config_json)
        .map_err(|e| CoreError::Parse(e.to_string()))?;
    Ok(cfg.byedpi_args())
}
