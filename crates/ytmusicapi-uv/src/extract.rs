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

use crate::download::Archive;
use flate2::read::GzDecoder;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use zip::ZipArchive;

pub fn extract_uv<'a>(
    archive: &mut Archive<'a>,
    install_dir: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(install_dir)?;

    match archive {
        Archive::Zip(reader) => extract_zip(reader, install_dir),
        Archive::TarGz(response) => extract_targz(*response, install_dir),
    }
}

fn extract_zip(
    reader: &std::io::Cursor<Vec<u8>>,
    install_dir: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut zip = ZipArchive::new(reader.clone())?;
    if let Ok(mut file) = zip.by_name("uv.exe") {
        let out_path = install_dir.join("uv.exe");
        let mut out = std::fs::File::create(out_path)?;
        std::io::copy(&mut file, &mut out)?;
    } else {
        return Err(format!(
            "uv.exe not found in zip archive for install dir {}",
            install_dir.display()
        )
        .into());
    }
    Ok(())
}

fn extract_targz(
    response: &mut reqwest::blocking::Response,
    install_dir: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let decoder = GzDecoder::new(response);
    let mut archive = tar::Archive::new(decoder);
    let mut found = false;
    for entry in archive.entries()? {
        let mut entry = entry?;
        if let Ok(path) = entry.path() {
            if let Some(file_name) = path.file_name() {
                if file_name == "uv" {
                    let out_path = install_dir.join("uv");
                    let mut out = std::fs::File::create(&out_path)?;
                    std::io::copy(&mut entry, &mut out)?;
                    #[cfg(unix)]
                    std::fs::set_permissions(&out_path, std::fs::Permissions::from_mode(0o755))?;
                    found = true;
                    break;
                }
            }
        }
    }
    if !found {
        return Err(format!(
            "uv not found in tar.gz archive for install dir {}",
            install_dir.display()
        )
        .into());
    }
    Ok(())
}
