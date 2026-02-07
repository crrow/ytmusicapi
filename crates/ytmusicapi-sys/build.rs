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

use std::{env, fs, path::PathBuf};

use pyo3_build_config::get as pyo3_get;
use ytmusicapi_uv::UvManager;

fn main() {
    println!("cargo:rerun-if-env-changed=YTMUSICAPI_PYTHON_VERSION");
    println!("cargo:rerun-if-env-changed=YTMUSICAPI_SKIP_SETUP");

    // Allow skipping auto-setup for CI or special scenarios
    if env::var("YTMUSICAPI_SKIP_SETUP").is_ok() {
        return;
    }

    let cache_dir = dirs::cache_dir()
        .expect("Unable to get cache directory")
        .join("ytmusicapi");

    // Initialize UV manager
    let uv = UvManager::new(cache_dir.clone()).expect("Failed to initialize UV");

    // Install Python
    let python_version =
        env::var("YTMUSICAPI_PYTHON_VERSION").unwrap_or_else(|_| "3.11".to_string());
    let python = uv
        .ensure_python(&python_version)
        .expect("Failed to install Python");

    // Create virtual environment
    let venv_path = cache_dir.join(format!("venv-py{python_version}"));
    let venv = uv
        .create_venv(&venv_path, &python)
        .expect("Failed to create virtual environment");

    // Install ytmusicapi
    if !uv
        .is_package_installed(&venv, "ytmusicapi")
        .unwrap_or(false)
    {
        println!("cargo:warning=Installing ytmusicapi...");
        uv.install_package(&venv, "ytmusicapi")
            .expect("Failed to install ytmusicapi");
    }

    // Set pyo3 compilation environment variables
    println!("cargo:rustc-env=PYO3_PYTHON={}", venv.python_exe.display());
    let compiled = pyo3_get().version;
    let compiled_python_version = format!("{}.{}", compiled.major, compiled.minor);
    println!("cargo:rustc-env=YTMUSICAPI_COMPILED_PYTHON_VERSION={compiled_python_version}");

    if let Some(home) = venv.python_exe.parent().and_then(|p| p.parent()) {
        println!("cargo:rustc-env=PYTHON_HOME={}", home.display());

        // Find Python shared library location
        // uv-installed Python has libs in lib/pythonX.Y/config-X.Y-<arch>-linux-gnu/
        let lib_dir = home.join("lib");
        if lib_dir.exists() {
            println!("cargo:rustc-link-search=native={}", lib_dir.display());

            // Also search in lib/pythonX.Y/config-* for the actual shared library
            if let Ok(entries) = std::fs::read_dir(&lib_dir) {
                for entry in entries.filter_map(Result::ok) {
                    let path = entry.path();
                    if path.is_dir()
                        && path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .is_some_and(|n| n.starts_with("python"))
                    {
                        // Found pythonX.Y directory
                        if let Ok(config_entries) = std::fs::read_dir(&path) {
                            for config_entry in config_entries.filter_map(Result::ok) {
                                let config_path = config_entry.path();
                                if config_path.is_dir()
                                    && config_path
                                        .file_name()
                                        .and_then(|n| n.to_str())
                                        .is_some_and(|n| n.starts_with("config-"))
                                {
                                    println!(
                                        "cargo:rustc-link-search=native={}",
                                        config_path.display()
                                    );
                                }
                            }
                        }
                    }
                }
            }

            #[cfg(unix)]
            println!("cargo:rustc-link-arg=-Wl,-rpath,{}", lib_dir.display());
        }
    }

    // Save build configuration for runtime use
    let config = BuildConfig {
        python_version: python.version,
        venv_path,
        python_exe: venv.python_exe,
    };
    write_build_config(&cache_dir, &config);
}

#[derive(serde::Serialize)]
struct BuildConfig {
    python_version: String,
    venv_path:      PathBuf,
    python_exe:     PathBuf,
}

fn write_build_config(cache_dir: &PathBuf, config: &BuildConfig) {
    let config_path = cache_dir.join("build-config.json");
    let json = serde_json::to_string_pretty(config).unwrap();
    fs::create_dir_all(cache_dir).ok();
    fs::write(config_path, json).ok();
}
