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

mod download;
mod extract;
mod install;
mod manager;
mod platform;
mod version;

pub use manager::{PythonInstallation, UvManager, VenvInfo};

#[derive(Debug)]
pub struct UvError(pub String);

impl std::fmt::Display for UvError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for UvError {}

impl From<Box<dyn std::error::Error>> for UvError {
    fn from(e: Box<dyn std::error::Error>) -> Self {
        UvError(e.to_string())
    }
}

impl From<String> for UvError {
    fn from(e: String) -> Self {
        UvError(e)
    }
}

pub type Result<T> = std::result::Result<T, UvError>;
