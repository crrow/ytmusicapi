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

use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, COOKIE};
use sha1::{Digest, Sha1};
use std::time::{SystemTime, UNIX_EPOCH};

const YTM_ORIGIN: &str = "https://music.youtube.com";

/// Generate SAPISIDHASH for YouTube Music API authentication
/// Format: "SAPISIDHASH {timestamp}_{sha1_hex}"
/// Where sha1_hex = SHA1("{timestamp} {sapisid} {origin}")
pub(crate) fn generate_sapisid_hash(sapisid: &str, origin: &str) -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards")
        .as_secs();

    let mut hasher = Sha1::new();
    hasher.update(format!("{} {} {}", timestamp, sapisid, origin).as_bytes());
    let hash = hasher.finalize();
    let hex_hash = hex::encode(hash);

    format!("SAPISIDHASH {}_{}", timestamp, hex_hash)
}

/// Extract SAPISID from raw cookie string
/// Looks for __Secure-3PAPISID cookie value
fn extract_sapisid(raw_cookie: &str) -> crate::Result<String> {
    use cookie::Cookie;

    // Remove quotes and parse
    let cookie_str = raw_cookie.trim().trim_matches('"');

    for cookie_part in cookie_str.split(';') {
        let cookie_part = cookie_part.trim();
        if let Ok(parsed) = Cookie::parse(cookie_part) {
            if parsed.name() == "__Secure-3PAPISID" {
                return Ok(parsed.value().to_string());
            }
        }
    }

    Err(crate::Error::MissingCookie {
        cookie_name: "__Secure-3PAPISID".to_string(),
    })
}

pub struct CookieAuth {
    cookie: String,
    sapisid: String,
    origin: String,
}

impl CookieAuth {
    /// Create a new CookieAuth from a raw cookie string
    pub fn new(cookie: &str) -> crate::Result<Self> {
        let cookie = cookie.trim().to_string();
        if cookie.is_empty() {
            return Err(crate::Error::Auth {
                message: "Cookie cannot be empty".to_string(),
            });
        }

        let sapisid = extract_sapisid(&cookie)?;

        Ok(Self {
            cookie,
            sapisid,
            origin: YTM_ORIGIN.to_string(),
        })
    }

    /// Get the current SAPISID value
    pub fn sapisid(&self) -> &str {
        &self.sapisid
    }
}

impl super::Auth for CookieAuth {
    fn apply_headers(&self, headers: &mut HeaderMap) -> crate::Result<()> {
        // Add cookie header
        let cookie_value = HeaderValue::from_str(&self.cookie)
            .map_err(|e| crate::Error::Auth {
                message: format!("Invalid cookie header value: {}", e),
            })?;
        headers.insert(COOKIE, cookie_value);

        // Generate and add SAPISIDHASH authorization
        let auth_hash = generate_sapisid_hash(&self.sapisid, &self.origin);
        let auth_value = HeaderValue::from_str(&auth_hash)
            .map_err(|e| crate::Error::Auth {
                message: format!("Invalid authorization header value: {}", e),
            })?;
        headers.insert(AUTHORIZATION, auth_value);

        Ok(())
    }

    fn cookie(&self) -> Option<&str> {
        Some(&self.cookie)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::Auth;

    #[test]
    fn test_sapisid_hash_format() {
        let hash = generate_sapisid_hash("test_sapisid", "https://music.youtube.com");
        assert!(hash.starts_with("SAPISIDHASH "));

        let parts: Vec<&str> = hash.split_whitespace().collect();
        assert_eq!(parts.len(), 2);

        let timestamp_and_hash: Vec<&str> = parts[1].split('_').collect();
        assert_eq!(timestamp_and_hash.len(), 2);

        // Verify timestamp is numeric
        timestamp_and_hash[0].parse::<u64>().expect("Invalid timestamp");

        // Verify hash is hex (40 chars for SHA1)
        assert_eq!(timestamp_and_hash[1].len(), 40);
    }

    #[test]
    fn test_extract_sapisid_success() {
        let cookie = "__Secure-3PAPISID=test_value; SSID=another";
        let sapisid = extract_sapisid(cookie).unwrap();
        assert_eq!(sapisid, "test_value");
    }

    #[test]
    fn test_extract_sapisid_missing() {
        let cookie = "SSID=value; OTHER=data";
        let result = extract_sapisid(cookie);
        assert!(result.is_err());
    }

    #[test]
    fn test_cookie_auth_creation() {
        let cookie = "__Secure-3PAPISID=test_sapisid; SSID=other";
        let auth = CookieAuth::new(cookie).unwrap();
        assert_eq!(auth.sapisid(), "test_sapisid");
    }

    #[test]
    fn test_cookie_auth_empty() {
        let result = CookieAuth::new("");
        assert!(result.is_err());
    }

    #[test]
    fn test_cookie_auth_apply_headers() {
        let cookie = "__Secure-3PAPISID=test_sapisid; SSID=other";
        let auth = CookieAuth::new(cookie).unwrap();

        let mut headers = HeaderMap::new();
        auth.apply_headers(&mut headers).unwrap();

        assert!(headers.contains_key(COOKIE));
        assert!(headers.contains_key(AUTHORIZATION));

        let auth_header = headers.get(AUTHORIZATION).unwrap().to_str().unwrap();
        assert!(auth_header.starts_with("SAPISIDHASH "));
    }
}
