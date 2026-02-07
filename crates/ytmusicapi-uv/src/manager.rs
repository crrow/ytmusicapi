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

use crate::install::find_or_download_uv;
use crate::Result;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct PythonInstallation {
    pub version: String,
    pub executable: PathBuf,
}

#[derive(Debug, Clone)]
pub struct VenvInfo {
    pub path: PathBuf,
    pub python_exe: PathBuf,
}

pub struct UvManager {
    uv_exe: PathBuf,
    #[allow(dead_code)]
    cache_dir: PathBuf,
}

impl UvManager {
    /// Initialize UV manager (find or download uv)
    pub fn new(cache_dir: PathBuf) -> Result<Self> {
        let uv_exe = find_or_download_uv(cache_dir.clone())?;
        Ok(Self { uv_exe, cache_dir })
    }

    /// Ensure Python is installed via uv
    pub fn ensure_python(&self, version: &str) -> Result<PythonInstallation> {
        // Check if already installed
        let list_output = Command::new(&self.uv_exe)
            .args(["python", "list"])
            .output()
            .map_err(|e| format!("Failed to list Python versions: {}", e))?;

        let installed_versions = String::from_utf8_lossy(&list_output.stdout);

        if installed_versions.contains(version) {
            // Find the executable
            let find_output = Command::new(&self.uv_exe)
                .args(["python", "find", version])
                .output()
                .map_err(|e| format!("Failed to find Python {}: {}", version, e))?;

            if find_output.status.success() {
                let exe_path = String::from_utf8_lossy(&find_output.stdout)
                    .trim()
                    .to_string();
                return Ok(PythonInstallation {
                    version: version.to_string(),
                    executable: PathBuf::from(exe_path),
                });
            }
        }

        // Install Python
        eprintln!("Installing Python {}...", version);
        let install = Command::new(&self.uv_exe)
            .args(["python", "install", version])
            .output()
            .map_err(|e| format!("Failed to install Python {}: {}", version, e))?;

        if !install.status.success() {
            return Err(format!(
                "Failed to install Python {}: {}",
                version,
                String::from_utf8_lossy(&install.stderr)
            )
            .into());
        }

        // Find the executable after installation
        let find_output = Command::new(&self.uv_exe)
            .args(["python", "find", version])
            .output()
            .map_err(|e| format!("Failed to find Python {} after install: {}", version, e))?;

        if !find_output.status.success() {
            return Err(format!(
                "Failed to find Python {} after installation",
                version
            )
            .into());
        }

        let exe_path = String::from_utf8_lossy(&find_output.stdout)
            .trim()
            .to_string();

        Ok(PythonInstallation {
            version: version.to_string(),
            executable: PathBuf::from(exe_path),
        })
    }

    /// Create or reuse virtual environment
    pub fn create_venv(&self, venv_path: &Path, python: &PythonInstallation) -> Result<VenvInfo> {
        // Check if venv already exists and is valid
        let python_exe = if cfg!(windows) {
            venv_path.join("Scripts").join("python.exe")
        } else {
            venv_path.join("bin").join("python")
        };

        if python_exe.exists() {
            return Ok(VenvInfo {
                path: venv_path.to_path_buf(),
                python_exe,
            });
        }

        // Create new venv
        eprintln!("Creating virtual environment at {}...", venv_path.display());
        let create = Command::new(&self.uv_exe)
            .args(["venv", "--python"])
            .arg(&python.executable)
            .arg(venv_path)
            .output()
            .map_err(|e| format!("Failed to create venv: {}", e))?;

        if !create.status.success() {
            return Err(format!(
                "Failed to create venv: {}",
                String::from_utf8_lossy(&create.stderr)
            )
            .into());
        }

        Ok(VenvInfo {
            path: venv_path.to_path_buf(),
            python_exe,
        })
    }

    /// Install package to venv
    pub fn install_package(&self, venv: &VenvInfo, package: &str) -> Result<()> {
        eprintln!("Installing {} into venv...", package);
        let install = Command::new(&self.uv_exe)
            .args(["pip", "install", "--python"])
            .arg(&venv.python_exe)
            .arg(package)
            .output()
            .map_err(|e| format!("Failed to install {}: {}", package, e))?;

        if !install.status.success() {
            return Err(format!(
                "Failed to install {}: {}",
                package,
                String::from_utf8_lossy(&install.stderr)
            )
            .into());
        }

        Ok(())
    }

    /// Check if package is installed
    pub fn is_package_installed(&self, venv: &VenvInfo, package: &str) -> Result<bool> {
        let check = Command::new(&venv.python_exe)
            .args(["-c", &format!("import {}", package)])
            .output()
            .map_err(|e| format!("Failed to check package: {}", e))?;

        Ok(check.status.success())
    }
}
