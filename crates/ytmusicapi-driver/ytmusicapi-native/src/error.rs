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

use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("Failed to serialize request: {source}")]
    SerializeRequest { source: serde_json::Error },

    #[error("Failed to parse response from endpoint {endpoint}: {source}")]
    ParseResponse {
        source: serde_json::Error,
        endpoint: &'static str,
        path: Option<String>,
        snippet: Option<String>,
        path_snippet: Option<String>,
    },

    #[error("Authentication failed: {message}")]
    Auth { message: String },

    #[error("Missing required cookie: {cookie_name}")]
    MissingCookie { cookie_name: String },

    #[error("YouTube Music API error: {message}")]
    ApiError { message: String, status: u16 },
}

pub type Result<T> = std::result::Result<T, Error>;

/// Truncate JSON string for display in error messages
pub(crate) fn truncate_json_string(json: &str) -> String {
    const MAX_LEN: usize = 500;
    if json.len() <= MAX_LEN {
        json.to_string()
    } else {
        format!("{}... (truncated)", &json[..MAX_LEN])
    }
}
