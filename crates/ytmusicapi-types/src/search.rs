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

use bon::Builder;
use serde::{Deserialize, Serialize};
use validator::{Validate, ValidationError};

use crate::endpoint::Endpoint;

pub fn deserialize_null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    let value = Option::<T>::deserialize(deserializer)?;
    Ok(value.unwrap_or_default())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SearchEndpoint;

impl Endpoint for SearchEndpoint {
    type Request = SearchRequest;
    type Response = SearchResponse;

    const FUNCTION_NAME: &'static str = "search";
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Builder, Validate)]
#[validate(schema(function = "validate_search_request"))]
pub struct SearchRequest {
    #[builder(into)]
    pub query:           String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter:          Option<SearchFilter>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope:           Option<SearchScope>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit:           Option<u32>,
    #[builder(default)]
    #[serde(skip_serializing_if = "is_false")]
    pub ignore_spelling: bool,
}

impl From<String> for SearchRequest {
    fn from(value: String) -> Self {
        Self {
            query:           value,
            filter:          None,
            scope:           None,
            limit:           None,
            ignore_spelling: false,
        }
    }
}

impl From<&str> for SearchRequest {
    fn from(value: &str) -> Self { Self::from(value.to_owned()) }
}

fn is_false(value: &bool) -> bool { !*value }

fn validate_search_request(request: &SearchRequest) -> Result<(), ValidationError> {
    if request.scope == Some(SearchScope::Uploads) && request.filter.is_some() {
        return Err(ValidationError::new("filter_not_allowed_for_uploads"));
    }

    if request.scope == Some(SearchScope::Library) {
        if matches!(
            request.filter,
            Some(SearchFilter::CommunityPlaylists | SearchFilter::FeaturedPlaylists)
        ) {
            return Err(ValidationError::new("filter_not_allowed_for_library"));
        }
    }

    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchFilter {
    Albums,
    Artists,
    Playlists,
    CommunityPlaylists,
    FeaturedPlaylists,
    Songs,
    Videos,
    Profiles,
    Podcasts,
    Episodes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchScope {
    Library,
    Uploads,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct SearchArtist {
    pub name: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub id:   String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct SearchAlbumRef {
    pub name: String,
    pub id:   String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct SearchFeedbackTokens {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub add:    String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub remove: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct SearchListenAgainFeedbackTokens {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub pin:   String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub unpin: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct SearchThumbnail {
    pub height: i64,
    pub url:    String,
    pub width:  i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SearchMediaBase {
    pub title:            String,
    pub artists:          Vec<SearchArtist>,
    pub album:            SearchAlbumRef,
    pub duration:         String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub duration_seconds: i64,
    pub views:            String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub year:             String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub is_explicit:      bool,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub in_library:       bool,

    pub video_id:   String,
    pub video_type: String,

    #[serde(rename = "feedbackTokens")]
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub feedback_tokens:              SearchFeedbackTokens,
    #[serde(rename = "pinnedToListenAgain")]
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub pinned_to_listen_again:       bool,
    #[serde(rename = "listenAgainFeedbackTokens")]
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub listen_again_feedback_tokens: SearchListenAgainFeedbackTokens,

    pub thumbnails: Vec<SearchThumbnail>,
}

pub type SearchResponse = Vec<SearchResult>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub category:    String,
    pub result_type: String,

    #[serde(flatten)]
    pub media: SearchMediaBase,

    pub artist: String,

    pub browse_id:          String,
    pub playlist_id:        String,
    #[serde(rename = "type")]
    pub search_result_type: String,

    pub author:      SearchAuthor,
    pub item_count:  SearchItemCount,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub subscribers: String,

    pub shuffle_id: String,
    pub radio_id:   String,

    pub name:         String,
    pub date:         String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub live:         bool,
    pub podcast:      SearchPodcastRef,
    #[serde(rename = "releaseDate")]
    pub release_date: String,

    #[serde(rename = "feedbackToken")]
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub feedback_token: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct SearchPodcastRef {
    pub name: String,
    pub id:   String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SearchAuthor {
    Name(String),
    Artists(Vec<SearchArtist>),
}

impl Default for SearchAuthor {
    fn default() -> Self { Self::Name(String::new()) }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SearchItemCount {
    Integer(i64),
    String(String),
}

impl Default for SearchItemCount {
    fn default() -> Self { Self::Integer(0) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SearchSongsEndpoint;

impl Endpoint for SearchSongsEndpoint {
    type Request = SearchSongsRequest;
    type Response = SearchSongsResponse;

    const FUNCTION_NAME: &'static str = "search";
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Builder, Validate)]
#[validate(schema(function = "validate_search_songs_request"))]
pub struct SearchSongsRequest {
    #[builder(into)]
    pub query:           String,
    #[builder(default)]
    pub filter:          SearchSongsFilter,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope:           Option<SearchScope>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit:           Option<u32>,
    #[builder(default)]
    #[serde(skip_serializing_if = "is_false")]
    pub ignore_spelling: bool,
}

impl From<String> for SearchSongsRequest {
    fn from(value: String) -> Self {
        Self {
            query:           value,
            filter:          SearchSongsFilter::Songs,
            scope:           None,
            limit:           None,
            ignore_spelling: false,
        }
    }
}

impl From<&str> for SearchSongsRequest {
    fn from(value: &str) -> Self { Self::from(value.to_owned()) }
}

fn validate_search_songs_request(request: &SearchSongsRequest) -> Result<(), ValidationError> {
    if request.scope == Some(SearchScope::Uploads) {
        return Ok(());
    }

    if request.scope == Some(SearchScope::Library) {
        return Ok(());
    }

    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SearchSongsFilter {
    #[default]
    Songs,
}

pub type SearchSongsResponse = Vec<SearchSongsResult>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchSongsResult {
    pub category:    String,
    #[serde(rename = "resultType")]
    pub result_type: String,
    #[serde(flatten)]
    pub media:       SearchMediaBase,
}
