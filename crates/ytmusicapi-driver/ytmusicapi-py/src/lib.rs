// Copyright 2025 Crrow
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use serde::Serialize;
use serde_json::Value;

mod error;

pub use error::{Error, Result};
use tracing::instrument;
pub use ytmusicapi_types::{
    account_info::AccountInfoResponse as AccountInfo,
    library_playlists::LibraryPlaylistsResponse as LibraryPlaylists,
    playlist::PlaylistResponse as Playlist,
};

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(untagged)]
pub enum AccountInfoResponse {
    Parsed(AccountInfo),
    Source(Value),
}

pub struct YTMusic {
    inner: ytmusicapi_sys::YTMusic,
}

impl YTMusic {
    pub fn new(cookie: &str) -> Result<Self> {
        let inner = ytmusicapi_sys::YTMusic::new(cookie)
            .map_err(|message| Error::PythonCall { message })?;
        Ok(Self { inner })
    }

    /// Get account information.
    ///
    /// # Arguments
    ///
    /// * `source` - If true, returns raw API response. If false, returns
    ///   Python-parsed result.
    #[instrument("get_account_info", skip(self))]
    pub fn get_account_info(&self, source: bool) -> Result<AccountInfoResponse> {
        let response = self
            .inner
            .get_account_info(source)
            .map_err(|message| Error::PythonCall { message })?;

        if source {
            Ok(AccountInfoResponse::Source(response))
        } else {
            // Python has already parsed it, just deserialize into AccountInfo
            let parsed = serde_json::from_value(response)
                .map_err(|source| Error::ParseResponse { source })?;
            Ok(AccountInfoResponse::Parsed(parsed))
        }
    }

    /// Get the user's library playlists.
    #[instrument("get_library_playlists", skip(self))]
    pub fn get_library_playlists(&self, limit: Option<u32>) -> Result<LibraryPlaylists> {
        let response = self
            .inner
            .get_library_playlists(limit)
            .map_err(|message| Error::PythonCall { message })?;

        serde_json::from_value(response).map_err(|source| Error::ParseResponse { source })
    }

    /// Get detailed information about a specific playlist.
    #[instrument("get_playlist", skip(self), fields(playlist_id = %playlist_id))]
    pub fn get_playlist(&self, playlist_id: &str, limit: Option<u32>) -> Result<Playlist> {
        let response = self
            .inner
            .get_playlist(playlist_id, limit)
            .map_err(|message| Error::PythonCall { message })?;

        serde_json::from_value(response).map_err(|source| Error::ParseResponse { source })
    }
}
