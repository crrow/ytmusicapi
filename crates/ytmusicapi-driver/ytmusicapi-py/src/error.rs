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

use snafu::Snafu;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Snafu)]
pub enum Error {
    #[snafu(display("{}", truncate_python_error(message)))]
    PythonCall { message: String },
    #[snafu(display("Failed to serialize request: {source}"))]
    SerializeRequest { source: serde_json::Error },
    #[snafu(display("Failed to parse response: {source}"))]
    ParseResponse { source: serde_json::Error },
}

/// Truncate verbose Python errors to something readable.
///
/// Python KeyError messages often embed the entire response JSON, e.g.:
///   `KeyError: "Unable to find 'header' using path [...] on {huge json},
/// exception: 'header'"` We strip the `on {json}` portion and keep just the
/// meaningful part.
fn truncate_python_error(message: &str) -> String {
    // Strip "on {huge json blob}" from KeyError messages
    if let Some(idx) = message.find(" on {") {
        let prefix = &message[..idx];
        // Try to find the exception suffix after the JSON blob
        if let Some(exc_idx) = message.rfind(", exception:") {
            let suffix = &message[exc_idx..];
            return format!("{prefix}{suffix}");
        }
        return prefix.to_string();
    }

    // General truncation for any overly long error
    const MAX_LEN: usize = 500;
    if message.len() > MAX_LEN {
        // Find a safe char boundary
        let end = message
            .char_indices()
            .take_while(|(i, _)| *i < MAX_LEN)
            .last()
            .map_or(0, |(i, c)| i + c.len_utf8());
        format!("{}...", &message[..end])
    } else {
        message.to_string()
    }
}
