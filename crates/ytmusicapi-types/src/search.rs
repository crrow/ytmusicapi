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

#[allow(clippy::trivially_copy_pass_by_ref)]
const fn is_false(value: &bool) -> bool { !*value }

fn validate_search_request(request: &SearchRequest) -> Result<(), ValidationError> {
    if request.scope == Some(SearchScope::Uploads) && request.filter.is_some() {
        return Err(ValidationError::new("filter_not_allowed_for_uploads"));
    }

    if request.scope == Some(SearchScope::Library)
        && matches!(
            request.filter,
            Some(SearchFilter::CommunityPlaylists | SearchFilter::FeaturedPlaylists)
        )
    {
        return Err(ValidationError::new("filter_not_allowed_for_library"));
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchArtist {
    pub name: Option<String>,
    pub id:   Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchAlbumRef {
    pub name: Option<String>,
    pub id:   Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchFeedbackTokens {
    pub add:    Option<String>,
    pub remove: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchListenAgainFeedbackTokens {
    pub pin:   Option<String>,
    pub unpin: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchThumbnail {
    pub height: Option<i64>,
    pub url:    Option<String>,
    pub width:  Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchMediaBase {
    pub title:            Option<String>,
    pub artists:          Option<Vec<SearchArtist>>,
    pub album:            Option<SearchAlbumRef>,
    pub duration:         Option<String>,
    pub duration_seconds: Option<i64>,
    pub views:            Option<String>,
    pub year:             Option<String>,
    pub is_explicit:      Option<bool>,
    pub in_library:       Option<bool>,

    pub video_id:   Option<String>,
    pub video_type: Option<String>,

    #[serde(rename = "feedbackTokens")]
    pub feedback_tokens:              Option<SearchFeedbackTokens>,
    #[serde(rename = "pinnedToListenAgain")]
    pub pinned_to_listen_again:       Option<bool>,
    #[serde(rename = "listenAgainFeedbackTokens")]
    pub listen_again_feedback_tokens: Option<SearchListenAgainFeedbackTokens>,

    pub thumbnails: Option<Vec<SearchThumbnail>>,
}

pub type SearchResponse = Vec<SearchResult>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub category:    Option<String>,
    pub result_type: Option<String>,

    #[serde(flatten)]
    pub media: SearchMediaBase,

    pub artist: Option<String>,

    pub browse_id:          Option<String>,
    pub playlist_id:        Option<String>,
    #[serde(rename = "type")]
    pub search_result_type: Option<String>,

    pub author:      Option<SearchAuthor>,
    pub item_count:  Option<SearchItemCount>,
    pub subscribers: Option<String>,

    pub shuffle_id: Option<String>,
    pub radio_id:   Option<String>,

    pub name:         Option<String>,
    pub date:         Option<String>,
    pub live:         Option<bool>,
    pub podcast:      Option<SearchPodcastRef>,
    #[serde(rename = "releaseDate")]
    pub release_date: Option<String>,

    #[serde(rename = "feedbackToken")]
    pub feedback_token: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchPodcastRef {
    pub name: Option<String>,
    pub id:   Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SearchAuthor {
    Name(String),
    Artists(Vec<SearchArtist>),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SearchItemCount {
    Integer(i64),
    String(String),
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

#[allow(clippy::unnecessary_wraps)]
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
    pub category:    Option<String>,
    #[serde(rename = "resultType")]
    pub result_type: Option<String>,
    #[serde(flatten)]
    pub media:       SearchMediaBase,
}
