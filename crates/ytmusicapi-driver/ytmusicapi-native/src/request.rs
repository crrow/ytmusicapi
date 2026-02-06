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

use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, ACCEPT_ENCODING, CONTENT_TYPE, ORIGIN, USER_AGENT as USER_AGENT_HEADER};
use serde_json::{json, Value};

/// YouTube Music API base URL
pub const YTM_DOMAIN: &str = "https://music.youtube.com";

/// YouTube Music API endpoint base
pub const YTM_BASE_API: &str = "https://music.youtube.com/youtubei/v1/";

/// Base query parameters
pub const YTM_PARAMS: &str = "?alt=json";

/// API key parameter (only for browser auth)
pub const YTM_PARAMS_KEY: &str = "&key=AIzaSyC9XL3ZjWddXya6X74dJoCTL-WEYFDNX30";

/// User agent for requests
pub const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:88.0) Gecko/20100101 Firefox/88.0";

/// Initialize YouTube Music API context
pub fn initialize_context() -> Value {
    let client_version = format!("1.{}.01.00", chrono::Utc::now().format("%Y%m%d"));

    json!({
        "context": {
            "client": {
                "clientName": "WEB_REMIX",
                "clientVersion": client_version,
            },
            "user": {},
        }
    })
}

/// Build base headers for YouTube Music API requests
pub fn build_base_headers() -> crate::Result<HeaderMap> {
    let mut headers = HeaderMap::new();

    headers.insert(USER_AGENT_HEADER, HeaderValue::from_static(USER_AGENT));
    headers.insert(ACCEPT, HeaderValue::from_static("*/*"));
    headers.insert(ACCEPT_ENCODING, HeaderValue::from_static("gzip, deflate"));
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    headers.insert(ORIGIN, HeaderValue::from_static(YTM_DOMAIN));

    // Add x-goog-authuser header
    headers.insert("x-goog-authuser", HeaderValue::from_static("0"));

    Ok(headers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initialize_context() {
        let context = initialize_context();
        assert!(context["context"]["client"]["clientName"].as_str().unwrap() == "WEB_REMIX");
        assert!(context["context"]["client"]["clientVersion"].as_str().unwrap().starts_with("1."));
    }

    #[test]
    fn test_build_base_headers() {
        let headers = build_base_headers().unwrap();
        assert!(headers.contains_key(USER_AGENT_HEADER));
        assert!(headers.contains_key(CONTENT_TYPE));
        assert_eq!(
            headers.get(CONTENT_TYPE).unwrap(),
            "application/json"
        );
    }
}
