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

use std::{path::Path, sync::Once};

use pyo3::{prelude::*, types::PyDict};
use serde_json::Value;

/// Set PYTHONHOME from the compile-time recorded path if not already set.
/// This is needed for standalone Python builds (e.g. uv-managed) where
/// the baked-in sys.prefix is wrong.
fn ensure_python_home() {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        if std::env::var_os("PYTHONHOME").is_some() {
            return;
        }
        let home = env!("PYTHON_HOME");
        if Path::new(home).exists() {
            // SAFETY: called exactly once before Python is initialized
            unsafe { std::env::set_var("PYTHONHOME", home) };
        }
    });
}

/// A wrapper around the Python YTMusic class.
pub struct YTMusic {
    py_instance: Py<PyAny>,
}

impl YTMusic {
    /// Create a YTMusic client from a browser cookie string.
    ///
    /// Pass the raw cookie text copied from your browser's developer tools.
    /// The cookie must contain `__Secure-3PAPISID` for authentication.
    pub fn new(cookie: &str) -> Result<Self, String> {
        ensure_python_home();

        Python::attach(|py| {
            // Step 1: Call setup_browser to generate complete headers JSON
            // This mimics: ytmusicapi.auth.browser.setup_browser(None, headers_raw)
            let browser_mod = py.import("ytmusicapi.auth.browser").map_err(|e| {
                format!(
                    "Failed to import ytmusicapi: {e}. Please install it: pip install ytmusicapi"
                )
            })?;

            let setup_fn = browser_mod
                .getattr("setup_browser")
                .map_err(|e| format!("Failed to get setup_browser function: {e}"))?;

            // Construct minimal headers_raw with cookie and x-goog-authuser
            let headers_raw = format!("cookie: {}\nx-goog-authuser: 0", cookie.trim());

            // Call setup_browser(filepath=None, headers_raw=headers_raw)
            let headers_json_str: String = setup_fn
                .call1((py.None(), headers_raw))
                .map_err(|e| format!("Failed to setup browser headers: {e}"))?
                .extract()
                .map_err(|e: pyo3::PyErr| format!("Failed to extract headers JSON: {e}"))?;

            // Step 2: Add placeholder authorization header for BROWSER auth type detection
            // Python will regenerate this on every request with the correct SAPISIDHASH
            let json_mod = py.import("json").map_err(|e| e.to_string())?;
            let headers_dict = json_mod
                .call_method1("loads", (headers_json_str,))
                .map_err(|e| format!("Failed to parse headers JSON: {e}"))?;

            headers_dict
                .set_item("authorization", "SAPISIDHASH placeholder")
                .map_err(|e| e.to_string())?;

            let final_json_str = json_mod
                .call_method1("dumps", (headers_dict,))
                .map_err(|e| format!("Failed to serialize headers: {e}"))?;
            let final_json_str: String = final_json_str
                .extract()
                .map_err(|e: pyo3::PyErr| e.to_string())?;

            // Step 3: Create YTMusic instance with the complete headers JSON
            let ytmusic_module = py
                .import("ytmusicapi")
                .map_err(|e| format!("Failed to import ytmusicapi: {e}"))?;

            let ytmusic_class = ytmusic_module
                .getattr("YTMusic")
                .map_err(|e| format!("Failed to get YTMusic class: {e}"))?;

            let instance = ytmusic_class
                .call1((final_json_str,))
                .map_err(|e| format!("Failed to create YTMusic instance: {e}"))?;

            Ok(Self {
                py_instance: instance.unbind(),
            })
        })
    }

    /// Call a method on the Python YTMusic instance.
    ///
    /// # Arguments
    ///
    /// * `method` - The method name (e.g., "search", "get_song", "get_album")
    /// * `args` - Arguments as a JSON Value (array for positional args, object
    ///   for keyword args)
    pub fn call_method(&self, method: &str, args: Value) -> Result<Value, String> {
        Python::attach(|py| {
            let py_instance = self.py_instance.bind(py);
            let json_mod = py.import("json").map_err(|e| e.to_string())?;

            let result = if let Value::Array(arr) = &args {
                // Convert each arg to Python object using json.loads()
                let py_args: Result<Vec<_>, String> = arr
                    .iter()
                    .map(|v| {
                        let json_str = serde_json::to_string(v).map_err(|e| e.to_string())?;
                        json_mod
                            .call_method1("loads", (json_str,))
                            .map_err(|e| e.to_string())
                    })
                    .collect();

                let tuple: Bound<'_, pyo3::types::PyTuple> =
                    pyo3::types::PyTuple::new(py, py_args?).map_err(|e| e.to_string())?;

                py_instance
                    .call_method1(method, tuple)
                    .map_err(|e| format!("Method call failed: {e}"))?
            } else if let Value::Object(_) = &args {
                // Convert kwargs object to Python dict using json.loads()
                let json_str = serde_json::to_string(&args).map_err(|e| e.to_string())?;
                let py_kwargs = json_mod
                    .call_method1("loads", (json_str,))
                    .map_err(|e| e.to_string())?;
                let kwargs: &Bound<'_, PyDict> = py_kwargs
                    .cast()
                    .map_err(|e| format!("Failed to cast to dict: {e}"))?;

                py_instance
                    .call_method(method, (), Some(kwargs))
                    .map_err(|e| format!("Method call failed: {e}"))?
            } else {
                return Err("Args must be an array or object".to_string());
            };

            // Convert Python result to JSON using json.dumps()
            let json_str = json_mod
                .call_method1("dumps", (&result,))
                .map_err(|e| format!("Failed to serialize result: {e}"))?;
            let json_str: String = json_str.extract().map_err(|e: pyo3::PyErr| e.to_string())?;
            serde_json::from_str(&json_str).map_err(|e| format!("Failed to parse result JSON: {e}"))
        })
    }

    /// Check whether the current client is authenticated.
    pub fn check_auth(&self) -> Result<(), String> {
        self.call_method("_check_auth", Value::Array(Vec::new()))
            .map(|_| ())
    }

    /// Get account information.
    ///
    /// # Arguments
    ///
    /// * `source` - If true, returns raw API response via direct HTTP request.
    ///   If false, calls Python ytmusicapi's get_account_info() for parsed
    ///   result.
    pub fn get_account_info(&self, source: bool) -> Result<Value, String> {
        if source {
            // Direct HTTP request to get raw response
            self.send_request(
                "account/account_menu",
                Value::Object(serde_json::Map::new()),
            )
        } else {
            // Call Python's get_account_info() method for parsed result
            self.call_method("get_account_info", Value::Array(Vec::new()))
        }
    }

    /// Get the user's library playlists.
    ///
    /// # Arguments
    ///
    /// * `limit` - Number of playlists to retrieve. None retrieves all
    ///   playlists.
    ///
    /// # Known Issues
    ///
    /// **Upstream Bug**: The Python ytmusicapi library has a bug where the
    /// `limit` parameter is not respected. As of ytmusicapi 1.9.1:
    /// - `get_library_playlists(limit=1)` returns 25 playlists instead of 1
    /// - This is a bug in the Python library itself, not in our Rust wrapper
    /// - Our Rust code correctly passes the limit parameter to Python
    /// - Workaround: Filter/slice the results in Rust code if you need exact
    ///   limits
    ///
    /// Reference: Tested on 2026-02-04 with ytmusicapi 1.9.1
    pub fn get_library_playlists(&self, limit: Option<u32>) -> Result<Value, String> {
        let args = if let Some(limit_val) = limit {
            serde_json::json!({"limit": limit_val})
        } else {
            serde_json::json!({"limit": serde_json::Value::Null})
        };
        self.call_method("get_library_playlists", args)
    }

    /// Get detailed information about a specific playlist.
    ///
    /// # Arguments
    ///
    /// * `playlist_id` - The playlist ID (e.g., "PLQwVIlKxHM6...")
    /// * `limit` - Maximum number of songs to retrieve. None retrieves all
    ///   songs.
    pub fn get_playlist(&self, playlist_id: &str, limit: Option<u32>) -> Result<Value, String> {
        let args = if let Some(limit_val) = limit {
            serde_json::json!({"playlistId": playlist_id, "limit": limit_val})
        } else {
            serde_json::json!({"playlistId": playlist_id})
        };
        self.call_method("get_playlist", args)
    }

    /// Send a POST request using the underlying Python client.
    ///
    /// This calls the internal `_send_request` and returns the JSON-decoded
    /// response body.
    pub fn send_request(&self, endpoint: &str, body: Value) -> Result<Value, String> {
        Python::attach(|py| {
            let py_instance = self.py_instance.bind(py);
            let json_mod = py.import("json").map_err(|e| e.to_string())?;

            let json_str = serde_json::to_string(&body).map_err(|e| e.to_string())?;
            let py_body = json_mod
                .call_method1("loads", (json_str,))
                .map_err(|e| e.to_string())?;

            let response = py_instance
                .call_method1("_send_request", (endpoint, py_body))
                .map_err(|e| format!("POST request failed: {e}"))?;

            let json_str = json_mod
                .call_method1("dumps", (&response,))
                .map_err(|e| format!("Failed to serialize response: {e}"))?;
            let json_str: String = json_str.extract().map_err(|e: pyo3::PyErr| e.to_string())?;
            serde_json::from_str(&json_str)
                .map_err(|e| format!("Failed to parse response JSON: {e}"))
        })
    }

    /// Send a GET request using the underlying Python client.
    ///
    /// This calls the internal `_send_get_request` and returns the JSON-decoded
    /// response body.
    pub fn send_get_request(
        &self,
        url: &str,
        params: Option<Value>,
        use_base_headers: bool,
    ) -> Result<Value, String> {
        Python::attach(|py| {
            let py_instance = self.py_instance.bind(py);
            let json_mod = py.import("json").map_err(|e| e.to_string())?;

            let py_params: Py<PyAny> = match params {
                Some(value) => {
                    let json_str = serde_json::to_string(&value).map_err(|e| e.to_string())?;
                    json_mod
                        .call_method1("loads", (json_str,))
                        .map_err(|e| e.to_string())?
                        .unbind()
                }
                None => py.None(),
            };

            let kwargs = PyDict::new(py);
            kwargs
                .set_item("params", py_params)
                .map_err(|e| e.to_string())?;
            kwargs
                .set_item("use_base_headers", use_base_headers)
                .map_err(|e| e.to_string())?;

            let response = py_instance
                .call_method("_send_get_request", (url,), Some(&kwargs))
                .map_err(|e| format!("GET request failed: {e}"))?;

            let text: String = response
                .getattr("text")
                .map_err(|e| format!("Failed to access response text: {e}"))?
                .extract()
                .map_err(|e: pyo3::PyErr| e.to_string())?;

            let parsed = json_mod
                .call_method1("loads", (text,))
                .map_err(|e| format!("Failed to parse response JSON: {e}"))?;
            let json_str = json_mod
                .call_method1("dumps", (&parsed,))
                .map_err(|e| format!("Failed to serialize response: {e}"))?;
            let json_str: String = json_str.extract().map_err(|e: pyo3::PyErr| e.to_string())?;
            serde_json::from_str(&json_str)
                .map_err(|e| format!("Failed to parse response JSON: {e}"))
        })
    }
}

/// Call a Python function with arguments.
///
/// This is a pure function call - useful for calling ytmusicapi's parser
/// functions or any other Python utility function.
///
/// # Arguments
///
/// * `module_path` - The module path (e.g., "ytmusicapi.parsers.albums")
/// * `function_name` - The function name (e.g., "parse_album")
/// * `args` - Arguments as a JSON Value (array for positional args, object for
///   keyword args)
///
/// # Example
///
/// ```ignore
/// // Call ytmusicapi parser function
/// let result = call_python_function(
///     "ytmusicapi.parsers.albums",
///     "parse_album",
///     json!([response_data])
/// )?;
/// ```
pub fn call_python_function(
    module_path: &str,
    function_name: &str,
    args: Value,
) -> Result<Value, String> {
    ensure_python_home();

    Python::attach(|py| {
        // Import the module
        let module = py
            .import(module_path)
            .map_err(|e| format!("Failed to import module {module_path}: {e}"))?;

        // Get the function
        let function = module
            .getattr(function_name)
            .map_err(|e| format!("Failed to get function {function_name}: {e}"))?;

        let json_mod = py.import("json").map_err(|e| e.to_string())?;

        // Prepare arguments
        let result = if let Value::Array(arr) = &args {
            let py_args: Result<Vec<_>, String> = arr
                .iter()
                .map(|v| {
                    let json_str = serde_json::to_string(v).map_err(|e| e.to_string())?;
                    json_mod
                        .call_method1("loads", (json_str,))
                        .map_err(|e| e.to_string())
                })
                .collect();

            let tuple = pyo3::types::PyTuple::new(py, py_args?).map_err(|e| e.to_string())?;
            function
                .call1(tuple)
                .map_err(|e| format!("Function call failed: {e}"))?
        } else if let Value::Object(_) = &args {
            let json_str = serde_json::to_string(&args).map_err(|e| e.to_string())?;
            let py_kwargs = json_mod
                .call_method1("loads", (json_str,))
                .map_err(|e| e.to_string())?;
            let kwargs: &Bound<'_, PyDict> = py_kwargs
                .cast()
                .map_err(|e| format!("Failed to cast to dict: {e}"))?;

            function
                .call((), Some(kwargs))
                .map_err(|e| format!("Function call failed: {e}"))?
        } else {
            return Err("Args must be an array or object".to_string());
        };

        // Convert result to JSON
        let json_str = json_mod
            .call_method1("dumps", (&result,))
            .map_err(|e| format!("Failed to serialize result: {e}"))?;
        let json_str: String = json_str.extract().map_err(|e: pyo3::PyErr| e.to_string())?;
        serde_json::from_str(&json_str).map_err(|e| format!("Failed to parse result JSON: {e}"))
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn init_env() {
        static INIT: Once = Once::new();
        INIT.call_once(|| {
            let _ = dotenvy::dotenv();
        });
    }

    fn get_ytmusic_client() -> YTMusic {
        init_env();
        let cookie = std::env::var("YTMUSICAPI_COOKIE")
            .expect("YTMUSICAPI_COOKIE environment variable must be set");
        YTMusic::new(&cookie).expect("Failed to create YTMusic client")
    }

    #[test]
    fn test_initialization() {
        ensure_python_home();
        Python::attach(|py| {
            let result = py.import("ytmusicapi");
            assert!(
                result.is_ok(),
                "ytmusicapi should be importable. Install it: pip install ytmusicapi"
            );
        });
    }

    #[test]
    fn test_search() {
        let yt = get_ytmusic_client();
        let results = yt
            .call_method("search", json!(["Oasis Wonderwall"]))
            .expect("search failed");
        assert!(results.is_array());
        assert!(!results.as_array().unwrap().is_empty());
    }

    #[test]
    fn test_search_with_filter() {
        let yt = get_ytmusic_client();
        let results = yt
            .call_method("search", json!({"query": "Oasis", "filter": "songs"}))
            .expect("search with filter failed");
        assert!(results.is_array());
        println!("Search results: {results}");
    }

    #[test]
    fn test_get_song() {
        let yt = get_ytmusic_client();
        let song = yt
            .call_method("get_song", json!(["6hzrDeceEKc"]))
            .expect("get_song failed");
        assert!(song.is_object());
        assert!(song.as_object().unwrap().contains_key("videoDetails"));
    }

    #[test]
    fn test_get_album() {
        let yt = get_ytmusic_client();
        let album = yt
            .call_method("get_album", json!(["MPREb_9nqEki4ZDpp"]))
            .expect("get_album failed");
        assert!(album.is_object());
        assert!(album.as_object().unwrap().contains_key("title"));
    }

    #[test]
    fn test_call_python_function() {
        ensure_python_home();

        // Test calling a pure Python function (json.loads)
        let result = call_python_function(
            "json",
            "loads",
            json!([r#"{"test": "value", "number": 42}"#]),
        )
        .expect("json.loads failed");

        assert!(result.is_object());
        assert_eq!(result["test"], "value");
        assert_eq!(result["number"], 42);
    }

    #[test]
    fn test_get_account_info_raw() {
        let yt = get_ytmusic_client();

        // Test raw response (source = true)
        let raw = yt
            .get_account_info(true)
            .expect("get_account_info(true) failed");

        println!("Raw account info response:");
        println!("{}", serde_json::to_string_pretty(&raw).unwrap());

        // Verify it's a valid response object with nested structure
        assert!(raw.is_object());
        let actions = raw.get("actions").expect("Response should have 'actions'");
        assert!(actions.is_array());
    }

    #[test]
    fn test_get_account_info_parsed() {
        let yt = get_ytmusic_client();

        // Test parsed response (source = false)
        let parsed = yt
            .get_account_info(false)
            .expect("get_account_info(false) failed");

        println!("Parsed account info:");
        println!("{}", serde_json::to_string_pretty(&parsed).unwrap());

        // Verify it has the parsed fields
        assert!(parsed.is_object());
        assert!(parsed.get("accountName").is_some());
    }

    #[test]
    fn test_get_raw_playlist_and_parse() {
        tracing_subscriber::fmt()
            .with_env_filter("ytmusicapi_sys=debug")
            .try_init()
            .ok();

        let yt = get_ytmusic_client();

        // Step 1: Get raw playlist response using YTMusic instance method
        // Using a well-known public playlist
        let playlist_id = "RDCLAK5uy_kmPRjHDECIcuVwnKsx2Ng7fyNgFKWNJFs"; // YouTube Music chart
        let raw_response = yt
            .call_method("get_playlist", json!([playlist_id]))
            .expect("get_playlist failed");

        println!(
            "Raw response keys: {:?}",
            raw_response.as_object().map(|o| o.keys())
        );

        // Step 2: Use call_python_function to parse the response with ytmusicapi's
        // parser Note: ytmusicapi's parsers are usually internal, but we can
        // explore what's available

        // For demonstration, let's verify the raw response has expected structure
        assert!(raw_response.is_object(), "Response should be an object");
        let obj = raw_response.as_object().unwrap();

        // Common playlist response fields
        assert!(
            obj.contains_key("id") || obj.contains_key("playlistId"),
            "Response should have playlist ID"
        );

        println!("Successfully got and validated playlist response");
        println!("Response has {} top-level keys", obj.len());

        // The raw response can now be processed by custom parsers
        // or re-parsed with different logic using call_python_function
    }
}
