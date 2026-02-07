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

mod setup;

use std::{
    env, fs,
    path::{Path, PathBuf},
    sync::OnceLock,
};

use pyo3::{
    prelude::*,
    types::{PyDict, PyTuple},
};
use serde_json::Value;

/// A wrapper around the Python YTMusic class.
pub struct YTMusic {
    cookie: String,
}

impl YTMusic {
    /// Create a YTMusic client from a browser cookie string.
    pub fn new(cookie: &str) -> Result<Self, String> {
        let cookie = cookie.trim().to_string();
        if cookie.is_empty() {
            return Err("Cookie cannot be empty".to_string());
        }

        Ok(Self { cookie })
    }

    /// Call a method on the Python YTMusic instance.
    pub fn call_method(&self, method: &str, args: &Value) -> Result<Value, String> {
        if !args.is_array() && !args.is_object() {
            return Err("Args must be an array or object".to_string());
        }

        with_interpreter(|py| {
            let instance = build_client(py, &self.cookie)?;
            let method_obj = instance.getattr(method).map_err(|e| e.to_string())?;
            call_python_callable(py, &method_obj, args)
        })
    }

    /// Check whether the current client is authenticated.
    pub fn check_auth(&self) -> Result<(), String> {
        self.call_method("_check_auth", &Value::Array(Vec::new()))
            .map(|_| ())
    }

    /// Send a POST request using the underlying Python client.
    pub fn send_request(&self, endpoint: &str, body: &Value) -> Result<Value, String> {
        with_interpreter(|py| {
            let instance = build_client(py, &self.cookie)?;
            let json_mod = py.import("json").map_err(|e| e.to_string())?;

            let body_json = serde_json::to_string(body).map_err(|e| e.to_string())?;
            let py_body = json_mod
                .call_method1("loads", (body_json,))
                .map_err(|e| e.to_string())?;

            let response = instance
                .call_method1("_send_request", (endpoint, py_body))
                .map_err(|e| format!("POST request failed: {e}"))?;

            py_to_json_value(py, &response)
        })
    }

    /// Send a GET request using the underlying Python client.
    pub fn send_get_request(
        &self,
        url: &str,
        params: Option<Value>,
        use_base_headers: bool,
    ) -> Result<Value, String> {
        with_interpreter(|py| {
            let instance = build_client(py, &self.cookie)?;
            let json_mod = py.import("json").map_err(|e| e.to_string())?;

            let kwargs = PyDict::new(py);
            if let Some(value) = params {
                let json_str = serde_json::to_string(&value).map_err(|e| e.to_string())?;
                let py_params = json_mod
                    .call_method1("loads", (json_str,))
                    .map_err(|e| e.to_string())?;
                kwargs
                    .set_item("params", py_params)
                    .map_err(|e| e.to_string())?;
            } else {
                kwargs
                    .set_item("params", py.None())
                    .map_err(|e| e.to_string())?;
            }
            kwargs
                .set_item("use_base_headers", use_base_headers)
                .map_err(|e| e.to_string())?;

            let response = instance
                .call_method("_send_get_request", (url,), Some(&kwargs))
                .map_err(|e| format!("GET request failed: {e}"))?;

            let text: String = response
                .getattr("text")
                .map_err(|e| format!("Failed to access response text: {e}"))?
                .extract()
                .map_err(|e: PyErr| e.to_string())?;

            serde_json::from_str(&text).map_err(|e| format!("Failed to parse response JSON: {e}"))
        })
    }
}

/// Call a Python function with arguments.
pub fn call_python_function(
    module_path: &str,
    function_name: &str,
    args: &Value,
) -> Result<Value, String> {
    if !args.is_array() && !args.is_object() {
        return Err("Args must be an array or object".to_string());
    }

    with_interpreter(|py| {
        let module = py
            .import(module_path)
            .map_err(|e| format!("Failed to import module {module_path}: {e}"))?;
        let function = module
            .getattr(function_name)
            .map_err(|e| format!("Failed to get function {function_name}: {e}"))?;
        call_python_callable(py, &function, args)
    })
}

fn with_interpreter<T, F>(f: F) -> Result<T, String>
where
    F: FnOnce(Python<'_>) -> Result<T, String>,
{
    let venv = setup::ensure_runtime_env()?;
    configure_python_env(venv)?;

    Python::attach(|py| {
        configure_sys_path(py, venv)?;
        f(py)
    })
}

fn configure_python_env(venv: &ytmusicapi_uv::VenvInfo) -> Result<(), String> {
    static PYTHON_ENV_INIT: OnceLock<Result<(), String>> = OnceLock::new();
    PYTHON_ENV_INIT
        .get_or_init(|| {
            if let Some(home) = python_home_from_venv(venv) {
                // SAFETY: initialized once before first Python interpreter initialization.
                unsafe {
                    env::set_var("PYTHONHOME", &home);

                    // Set library path so the runtime can find libpython
                    let lib_dir = home.join("lib");
                    if lib_dir.exists() {
                        #[cfg(target_os = "macos")]
                        {
                            let current = env::var("DYLD_LIBRARY_PATH").unwrap_or_default();
                            let new_path = if current.is_empty() {
                                lib_dir.to_string_lossy().to_string()
                            } else {
                                format!("{}:{}", lib_dir.to_string_lossy(), current)
                            };
                            env::set_var("DYLD_LIBRARY_PATH", new_path);
                        }

                        #[cfg(target_os = "linux")]
                        {
                            let current = env::var("LD_LIBRARY_PATH").unwrap_or_default();
                            let new_path = if current.is_empty() {
                                lib_dir.to_string_lossy().to_string()
                            } else {
                                format!("{}:{}", lib_dir.to_string_lossy(), current)
                            };
                            env::set_var("LD_LIBRARY_PATH", new_path);
                        }
                    }
                }
            }
            Ok(())
        })
        .clone()
}

fn configure_sys_path(py: Python<'_>, venv: &ytmusicapi_uv::VenvInfo) -> Result<(), String> {
    let sys = py.import("sys").map_err(|e| e.to_string())?;
    let path = sys.getattr("path").map_err(|e| e.to_string())?;

    if let Ok(override_path) = env::var("YTMUSICAPI_PYTHONPATH") {
        path.call_method1("insert", (0, override_path))
            .map_err(|e| format!("Failed to set YTMUSICAPI_PYTHONPATH: {e}"))?;
    }

    // Add venv site-packages to sys.path
    let site_packages = if cfg!(windows) {
        venv.path.join("Lib").join("site-packages")
    } else {
        detect_venv_site_packages(&venv.path).unwrap_or_else(|| {
            venv.path
                .join("lib")
                .join("python3.11")
                .join("site-packages")
        })
    };

    if site_packages.exists() {
        path.call_method1("insert", (0, site_packages.to_string_lossy().to_string()))
            .map_err(|e| format!("Failed to add site-packages to sys.path: {e}"))?;
    }

    Ok(())
}

fn python_home_from_venv(venv: &ytmusicapi_uv::VenvInfo) -> Option<PathBuf> {
    let cfg_path = venv.path.join("pyvenv.cfg");
    let text = fs::read_to_string(cfg_path).ok()?;
    let mut home_bin: Option<PathBuf> = None;
    let mut version_mm: Option<String> = None;

    for line in text.lines() {
        let mut parts = line.splitn(2, '=');
        let key = parts.next()?.trim();
        let value = parts.next()?.trim();
        if key.eq_ignore_ascii_case("home") {
            home_bin = Some(PathBuf::from(value));
        } else if key.eq_ignore_ascii_case("version_info") {
            // e.g. "3.14.2" -> "3.14"
            let mut seg = value.split('.');
            let major = seg.next().unwrap_or_default();
            let minor = seg.next().unwrap_or_default();
            if !major.is_empty() && !minor.is_empty() {
                version_mm = Some(format!("{major}.{minor}"));
            }
        }
    }

    let home_bin = home_bin?;
    let base = home_bin.parent()?;

    // Homebrew framework Python stores stdlib under:
    // <prefix>/Frameworks/Python.framework/Versions/X.Y
    if let Some(mm) = version_mm {
        let framework_home = base
            .join("Frameworks")
            .join("Python.framework")
            .join("Versions")
            .join(mm);
        if framework_home.exists() {
            return Some(framework_home);
        }
    }

    Some(base.to_path_buf())
}

fn detect_venv_site_packages(venv_path: &Path) -> Option<PathBuf> {
    let lib_dir = venv_path.join("lib");
    let entries = fs::read_dir(lib_dir).ok()?;

    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = path.file_name()?.to_str()?;
        if name.starts_with("python3.") {
            return Some(path.join("site-packages"));
        }
    }

    None
}

fn build_client<'py>(py: Python<'py>, cookie: &str) -> Result<Bound<'py, PyAny>, String> {
    let browser_mod = py
        .import("ytmusicapi.auth.browser")
        .map_err(|e| format!("Failed to import ytmusicapi.auth.browser: {e}"))?;

    let setup_fn = browser_mod
        .getattr("setup_browser")
        .map_err(|e| format!("Failed to get setup_browser function: {e}"))?;

    let headers_raw = format!("cookie: {}\nx-goog-authuser: 0", cookie.trim());
    let headers_json_str: String = setup_fn
        .call1((py.None(), headers_raw))
        .map_err(|e| format!("Failed to setup browser headers: {e}"))?
        .extract()
        .map_err(|e: PyErr| format!("Failed to extract headers JSON: {e}"))?;

    let json_mod = py.import("json").map_err(|e| e.to_string())?;
    let headers_dict = json_mod
        .call_method1("loads", (headers_json_str,))
        .map_err(|e| format!("Failed to parse headers JSON: {e}"))?;

    headers_dict
        .set_item("authorization", "SAPISIDHASH placeholder")
        .map_err(|e| e.to_string())?;

    let final_json_str: String = json_mod
        .call_method1("dumps", (&headers_dict,))
        .map_err(|e| format!("Failed to serialize headers: {e}"))?
        .extract()
        .map_err(|e: PyErr| e.to_string())?;

    let ytmusic_module = py
        .import("ytmusicapi")
        .map_err(|e| format!("Failed to import ytmusicapi: {e}"))?;

    let ytmusic_class = ytmusic_module
        .getattr("YTMusic")
        .map_err(|e| format!("Failed to get YTMusic class: {e}"))?;

    ytmusic_class
        .call1((final_json_str,))
        .map_err(|e| format!("Failed to create YTMusic instance: {e}"))
}

fn call_python_callable(
    py: Python<'_>,
    callable: &Bound<'_, PyAny>,
    args: &Value,
) -> Result<Value, String> {
    let json_mod = py.import("json").map_err(|e| e.to_string())?;

    let result = if let Value::Array(arr) = args {
        let py_args: Result<Vec<_>, String> = arr
            .iter()
            .map(|v| {
                let json_str = serde_json::to_string(v).map_err(|e| e.to_string())?;
                json_mod
                    .call_method1("loads", (json_str,))
                    .map_err(|e| e.to_string())
            })
            .collect();

        let tuple = PyTuple::new(py, py_args?).map_err(|e| e.to_string())?;
        callable
            .call1(&tuple)
            .map_err(|e| format!("Python call failed: {e}"))?
    } else if let Value::Object(_) = args {
        let json_str = serde_json::to_string(args).map_err(|e| e.to_string())?;
        let py_kwargs = json_mod
            .call_method1("loads", (json_str,))
            .map_err(|e| e.to_string())?;
        let kwargs = py_kwargs
            .cast::<PyDict>()
            .map_err(|e| format!("Failed to cast kwargs to dict: {e}"))?;

        callable
            .call((), Some(&kwargs))
            .map_err(|e| format!("Python call failed: {e}"))?
    } else {
        return Err("Args must be an array or object".to_string());
    };

    py_to_json_value(py, &result)
}

fn py_to_json_value(py: Python<'_>, obj: &Bound<'_, PyAny>) -> Result<Value, String> {
    let json_mod = py.import("json").map_err(|e| e.to_string())?;
    let default_fn = py
        .eval(
            c"lambda o: __import__('dataclasses').asdict(o) if __import__('dataclasses').is_dataclass(o) and not isinstance(o, type) else str(o)",
            None,
            None,
        )
        .map_err(|e| format!("Failed to create default serializer: {e}"))?;

    let kwargs = PyDict::new(py);
    kwargs
        .set_item("default", &default_fn)
        .map_err(|e| e.to_string())?;

    let json_str: String = json_mod
        .call_method("dumps", (obj,), Some(&kwargs))
        .map_err(|e| format!("Failed to serialize Python value: {e}"))?
        .extract()
        .map_err(|e: PyErr| format!("Failed to extract JSON string: {e}"))?;

    serde_json::from_str(&json_str).map_err(|e| format!("Failed to parse result JSON: {e}"))
}
