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

use serde::Deserialize;

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
}

/// Fetch the latest uv version from GitHub API
pub fn fetch_latest_uv_version() -> Result<String, Box<dyn std::error::Error>> {
    let url = "https://api.github.com/repos/astral-sh/uv/releases/latest";

    let client = reqwest::blocking::Client::builder()
        .user_agent("ytmusicapi-rs")
        .build()?;

    let response: GithubRelease = client.get(url).send()?.error_for_status()?.json()?;

    Ok(response.tag_name)
}

/// Normalize version (remove 'v' prefix)
pub fn normalize_version(version: &str) -> String {
    version.trim_start_matches('v').to_string()
}
