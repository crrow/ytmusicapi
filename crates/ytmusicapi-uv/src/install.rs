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

use std::path::{Path, PathBuf};

use crate::{download, extract, platform, version};

pub fn install_uv(version: &str, install_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let target = platform::target_triple();
    let url = download::build_release_url(version, target);

    let mut download_result = download::download(&url)?;
    match download_result {
        download::DownloadResult::Zip(ref reader) => {
            let mut archive = download::Archive::Zip(reader.clone());
            extract::extract_uv(&mut archive, install_dir)?;
        }
        download::DownloadResult::TarGz(ref mut response) => {
            let mut archive = download::Archive::TarGz(response);
            extract::extract_uv(&mut archive, install_dir)?;
        }
    }
    Ok(())
}

pub fn uv_exists(path: &Path) -> Option<PathBuf> {
    let candidates = [
        path.join("uv"),
        path.join("uv.exe"),
        path.join("bin").join("uv"),
        path.join("bin").join("uv.exe"),
    ];

    candidates.iter().find(|p| p.exists()).cloned()
}

pub fn find_or_download_uv(cache_dir: PathBuf) -> Result<PathBuf, Box<dyn std::error::Error>> {
    // 1. Check system PATH
    if let Ok(path) = which::which("uv") {
        return Ok(path);
    }

    // 2. Check cache directory
    let uv_cache = cache_dir.join("uv");
    if let Some(cached) = uv_exists(&uv_cache) {
        return Ok(cached);
    }

    // 3. Fetch latest version and download
    let latest_version = version::fetch_latest_uv_version()?;
    let version = version::normalize_version(&latest_version);

    eprintln!("Downloading uv {}...", version);
    install_uv(&version, &uv_cache)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        if let Some(uv_path) = uv_exists(&uv_cache) {
            let mut perms = std::fs::metadata(&uv_path)?.permissions();
            perms.set_mode(0o755);
            std::fs::set_permissions(&uv_path, perms)?;
        }
    }

    uv_exists(&uv_cache).ok_or_else(|| "uv binary not found after download".into())
}
