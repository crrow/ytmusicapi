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

use serde_json::Value;

mod error;

use error::truncate_json_string;
pub use error::{Error, Result};
use tracing::instrument;
pub use ytmusicapi_types::endpoint::{CallStub, Endpoint};

pub struct YTMusic {
    inner: ytmusicapi_sys::YTMusic,
}

impl YTMusic {
    pub fn new(cookie: &str) -> Result<Self> {
        let inner = ytmusicapi_sys::YTMusic::new(cookie)
            .map_err(|message| Error::PythonCall { message })?;
        Ok(Self { inner })
    }

    /// Call any ytmusicapi endpoint with type-safe request/response.
    ///
    /// # Type Parameters
    ///
    /// * `E` - The endpoint type that defines the request/response types and
    ///   function name
    ///
    /// # Arguments
    ///
    /// * `request` - The request parameters for this endpoint
    ///
    /// # Example
    ///
    /// ```ignore
    /// use ytmusicapi_types::account_info::AccountInfoEndpoint;
    ///
    /// let client = YTMusic::new(cookie)?;
    /// let account = client.call::<AccountInfoEndpoint>("".into())?;
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[instrument("call_endpoint", skip(self, request), fields(endpoint = E::FUNCTION_NAME))]
    pub fn call<E>(&self, request: E::Request) -> Result<E::Response>
    where
        E: Endpoint,
    {
        // 1. Serialize request to JSON
        let mut args =
            serde_json::to_value(&request).map_err(|source| Error::SerializeRequest { source })?;

        // Python FFI expects args as an array (positional) or object (kwargs).
        // Unit structs serialize to null, String newtypes serialize to a bare string —
        // wrap both into an array so they become valid positional args.
        if args.is_null() {
            args = serde_json::json!([]);
        } else if args.is_string() {
            args = serde_json::json!([args]);
        }

        // 2. Call Python method
        let response = self
            .inner
            .call_method(E::FUNCTION_NAME, &args)
            .map_err(|message| Error::PythonCall { message })?;

        // 3. Deserialize response with path tracking
        let snippet = serde_json::to_string(&response)
            .ok()
            .map(|value| truncate_json_string(&value));
        let response_json = serde_json::to_string(&response)
            .map_err(|source| Error::SerializeRequest { source })?;
        let mut de = serde_json::Deserializer::from_str(&response_json);
        match serde_path_to_error::deserialize(&mut de) {
            Ok(value) => Ok(value),
            Err(err) => {
                let path = err.path().to_string();
                let source = err.into_inner();
                let path_snippet = extract_path_snippet(&response, &path);
                Err(Error::ParseResponse {
                    source,
                    endpoint: E::FUNCTION_NAME,
                    path: if path.is_empty() { None } else { Some(path) },
                    snippet,
                    path_snippet,
                })
            }
        }
    }

    /// Call any ytmusicapi method by name with raw JSON arguments.
    ///
    /// Unlike [`Self::call`], this does not require a compile-time endpoint
    /// type.
    /// Arguments are passed directly to the Python method.
    #[instrument("call_raw", skip(self, args), fields(method = %method))]
    pub fn call_raw(&self, method: &str, args: &Value) -> Result<Value> {
        self.inner
            .call_method(method, args)
            .map_err(|message| Error::PythonCall { message })
    }
}

impl CallStub for YTMusic {
    type Error = Error;

    fn call_typed<E>(&self, request: E::Request) -> Result<E::Response>
    where
        E: Endpoint,
    {
        self.call::<E>(request)
    }

    fn serialize_error(&self, source: serde_json::Error) -> Error {
        Error::SerializeRequest { source }
    }

    // All endpoint methods automatically available via default implementations
}

fn extract_path_snippet(response: &serde_json::Value, path: &str) -> Option<String> {
    if path.is_empty() {
        return None;
    }

    let mut current = response;
    let mut chars = path.chars().peekable();
    while let Some(ch) = chars.peek().copied() {
        match ch {
            '.' => {
                chars.next();
            }
            '[' => {
                chars.next();
                let mut num = String::new();
                while let Some(c) = chars.peek().copied() {
                    if c == ']' {
                        break;
                    }
                    num.push(c);
                    chars.next();
                }
                if chars.peek().copied() == Some(']') {
                    chars.next();
                }
                let Ok(index) = num.parse::<usize>() else {
                    return None;
                };
                let serde_json::Value::Array(arr) = current else {
                    return None;
                };
                current = arr.get(index)?;
            }
            _ => {
                let mut key = String::new();
                while let Some(c) = chars.peek().copied() {
                    if c == '.' || c == '[' {
                        break;
                    }
                    key.push(c);
                    chars.next();
                }
                let serde_json::Value::Object(map) = current else {
                    return None;
                };
                current = map.get(&key)?;
            }
        }
    }

    serde_json::to_string(current)
        .ok()
        .map(|value| truncate_json_string(&value))
}
