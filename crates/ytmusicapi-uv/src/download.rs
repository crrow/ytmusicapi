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

use std::io::Cursor;

use reqwest::blocking::get;

pub enum Archive<'a> {
    Zip(Cursor<Vec<u8>>),
    TarGz(&'a mut reqwest::blocking::Response),
}

pub fn build_release_url(version: &str, target: &str) -> String {
    let ext = if target.contains("windows") {
        "zip"
    } else {
        "tar.gz"
    };

    format!(
        "https://github.com/astral-sh/uv/releases/download/{v}/uv-{target}.{ext}",
        v = version
    )
}

pub fn download(url: &str) -> Result<DownloadResult, Box<dyn std::error::Error>> {
    let response = get(url)?.error_for_status()?;
    if url.ends_with(".zip") {
        let bytes = response.bytes()?.to_vec();
        Ok(DownloadResult::Zip(Cursor::new(bytes)))
    } else {
        Ok(DownloadResult::TarGz(response))
    }
}

pub enum DownloadResult {
    Zip(Cursor<Vec<u8>>),
    TarGz(reqwest::blocking::Response),
}
