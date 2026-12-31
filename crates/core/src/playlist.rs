//! Плейлисты и тренды.

use serde::{Deserialize, Serialize};

use crate::api::StreamItem;

/// Метаданные плейлиста с превью видео.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistDetails {
    pub name: String,
    pub thumbnail_url: Option<String>,
    pub uploader: Option<String>,
    #[serde(default)]
    pub related_streams: Vec<StreamItem>,
}
