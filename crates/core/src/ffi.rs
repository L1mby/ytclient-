//! FFI-слой для Kotlin: экспорт функций ядра через uniffi.

use crate::api::PipedClient;

/// Версия ядра.
#[uniffi::export]
pub fn core_version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

/// Поиск видео на Piped-инстансе, возвращает JSON.
#[uniffi::export]
pub fn search_videos(base_url: String, query: String) -> Result<String, String> {
    let client = PipedClient::new(&base_url);
    match client.search(&query) {
        Ok(resp) => serde_json::to_string(&resp).map_err(|e| e.to_string()),
        Err(e) => Err(e.to_string()),
    }
}

/// Метаданные и стримы видео по ID, возвращает JSON.
#[uniffi::export]
pub fn get_video_details(base_url: String, id: String) -> Result<String, String> {
    let client = PipedClient::new(&base_url);
    match client.video(&id) {
        Ok(resp) => serde_json::to_string(&resp).map_err(|e| e.to_string()),
        Err(e) => Err(e.to_string()),
    }
}
