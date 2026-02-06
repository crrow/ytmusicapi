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

mod cookie;

pub use cookie::CookieAuth;
use reqwest::header::HeaderMap;
use crate::Result;

/// Trait for authentication mechanisms
pub trait Auth: Send + Sync {
    /// Apply authentication headers to the request
    fn apply_headers(&self, headers: &mut HeaderMap) -> Result<()>;

    /// Get raw cookie string if available
    fn cookie(&self) -> Option<&str>;
}
