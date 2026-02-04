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

use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-env-changed=PYO3_PYTHON");

    let python_exe = env::var("PYO3_PYTHON")
        .map(PathBuf::from)
        .ok()
        .and_then(|p| p.canonicalize().ok())
        .or_else(|| which("python3"))
        .or_else(|| which("python"));

    let Some(exe) = python_exe else {
        panic!("No Python found. Set PYO3_PYTHON or ensure python3 is in PATH.");
    };

    // Record PYTHON_HOME for runtime PYTHONHOME setup (needed for uv-managed
    // Python)
    if let Some(home) = exe.parent().and_then(|bin| bin.parent()) {
        println!("cargo:rustc-env=PYTHON_HOME={}", home.display());

        // For uv-managed Python, add lib directory to rustc link search path
        // This ensures libpython3.X.so can be found at runtime
        let lib_dir = home.join("lib");
        if lib_dir.exists() {
            println!("cargo:rustc-link-search=native={}", lib_dir.display());
            println!("cargo:rustc-link-arg=-Wl,-rpath,{}", lib_dir.display());
        }
    }

    // Install ytmusicapi if not already present
    let check = Command::new(&exe)
        .args(["-c", "import ytmusicapi"])
        .output();

    match check {
        Ok(output) if output.status.success() => {}
        _ => {
            println!("cargo:warning=Installing ytmusicapi...");
            let install = Command::new(&exe)
                .args([
                    "-m",
                    "pip",
                    "install",
                    "--break-system-packages",
                    "ytmusicapi",
                ])
                .output()
                .expect("failed to run pip");
            if !install.status.success() {
                let stderr = String::from_utf8_lossy(&install.stderr);
                panic!("Failed to install ytmusicapi: {stderr}");
            }
        }
    }
}

fn which(name: &str) -> Option<PathBuf> {
    env::var_os("PATH").and_then(|paths| {
        env::split_paths(&paths).find_map(|dir| {
            let full = dir.join(name);
            full.is_file().then_some(full)
        })
    })
}
