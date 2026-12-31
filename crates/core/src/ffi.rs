//! FFI-слой для Kotlin: экспорт функций ядра через uniffi.

use crate::api::PipedClient;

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
    let client = PipedClient::new(&base_url);
    let resp = client
        .search(&query)
        .map_err(|e| CoreError::Network(e.to_string()))?;
    serde_json::to_string(&resp).map_err(|e| CoreError::Parse(e.to_string()))
}

/// Метаданные и стримы видео по ID, возвращает JSON.
#[uniffi::export]
pub fn get_video_details(base_url: String, id: String) -> Result<String, CoreError> {
    let client = PipedClient::new(&base_url);
    let resp = client
        .video(&id)
        .map_err(|e| CoreError::Network(e.to_string()))?;
    serde_json::to_string(&resp).map_err(|e| CoreError::Parse(e.to_string()))
}
