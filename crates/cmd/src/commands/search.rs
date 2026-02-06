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

use anyhow::{Context, bail};
use clap::{Args, ValueEnum};
use validator::Validate;
use ytmusicapi_py::CallStub;
use ytmusicapi_types::search::{
    SearchFilter, SearchRequest, SearchScope, SearchSongsFilter, SearchSongsRequest,
};

#[derive(Debug, Clone, Args)]
#[command(about = "Search YouTube Music", long_about = None)]
pub struct SearchCommand {
    /// Query string
    pub query:           String,
    /// Search filter
    #[arg(long, value_enum)]
    pub filter:          Option<SearchFilterArg>,
    /// Search scope
    #[arg(long, value_enum)]
    pub scope:           Option<SearchScopeArg>,
    /// Search result limit
    #[arg(long)]
    pub limit:           Option<u32>,
    /// Ignore spelling corrections
    #[arg(long, default_value_t = false)]
    pub ignore_spelling: bool,
}

#[derive(Debug, Clone, ValueEnum)]
#[clap(rename_all = "snake_case")]
pub enum SearchFilterArg {
    Albums,
    Artists,
    Playlists,
    CommunityPlaylists,
    FeaturedPlaylists,
    #[value(alias = "song")]
    Songs,
    Videos,
    Profiles,
    Podcasts,
    Episodes,
}

impl From<SearchFilterArg> for SearchFilter {
    fn from(value: SearchFilterArg) -> Self {
        match value {
            SearchFilterArg::Albums => Self::Albums,
            SearchFilterArg::Artists => Self::Artists,
            SearchFilterArg::Playlists => Self::Playlists,
            SearchFilterArg::CommunityPlaylists => Self::CommunityPlaylists,
            SearchFilterArg::FeaturedPlaylists => Self::FeaturedPlaylists,
            SearchFilterArg::Songs => Self::Songs,
            SearchFilterArg::Videos => Self::Videos,
            SearchFilterArg::Profiles => Self::Profiles,
            SearchFilterArg::Podcasts => Self::Podcasts,
            SearchFilterArg::Episodes => Self::Episodes,
        }
    }
}

#[derive(Debug, Clone, ValueEnum)]
#[clap(rename_all = "snake_case")]
pub enum SearchScopeArg {
    Library,
    Uploads,
}

impl From<SearchScopeArg> for SearchScope {
    fn from(value: SearchScopeArg) -> Self {
        match value {
            SearchScopeArg::Library => Self::Library,
            SearchScopeArg::Uploads => Self::Uploads,
        }
    }
}

impl SearchCommand {
    pub fn run(self, client: &ytmusicapi_py::YTMusic) -> anyhow::Result<serde_json::Value> {
        if self.query.is_empty() {
            bail!("Search query must not be empty");
        }

        match self.filter {
            None => {
                let request = SearchRequest {
                    query:           self.query,
                    filter:          None,
                    scope:           self.scope.map(Into::into),
                    limit:           self.limit,
                    ignore_spelling: self.ignore_spelling,
                };
                request
                    .validate()
                    .map_err(|e| anyhow::anyhow!(e))
                    .with_context(|| "Invalid search parameters")?;

                client
                    .search(request)
                    .with_context(|| "Failed to call 'search'")
            }
            Some(SearchFilterArg::Songs) => {
                let request = SearchSongsRequest {
                    query:           self.query,
                    filter:          SearchSongsFilter::Songs,
                    scope:           self.scope.map(Into::into),
                    limit:           self.limit,
                    ignore_spelling: self.ignore_spelling,
                };
                request
                    .validate()
                    .map_err(|e| anyhow::anyhow!(e))
                    .with_context(|| "Invalid search parameters")?;

                client
                    .search_songs(request)
                    .with_context(|| "Failed to call 'search'")
            }
            Some(filter) => {
                let request = SearchRequest {
                    query:           self.query,
                    filter:          Some(filter.into()),
                    scope:           self.scope.map(Into::into),
                    limit:           self.limit,
                    ignore_spelling: self.ignore_spelling,
                };
                request
                    .validate()
                    .map_err(|e| anyhow::anyhow!(e))
                    .with_context(|| "Invalid search parameters")?;

                client
                    .search(request)
                    .with_context(|| "Failed to call 'search'")
            }
        }
    }
}
