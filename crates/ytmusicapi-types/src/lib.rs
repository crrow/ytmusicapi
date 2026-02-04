pub mod generated;

// Manually maintained types (not auto-generated)
use serde::{Deserialize, Serialize};

/// Account information from YouTube Music
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountInfo {
    pub account_name:      String,
    pub account_photo_url: String,
    pub channel_handle:    String,
}

// Re-export commonly used generated types
pub use generated::{explore::Explore, playlist::Playlist};
