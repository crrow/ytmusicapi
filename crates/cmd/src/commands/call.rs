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

use anyhow::{Context, bail};
use clap::Args;
use serde_json::Value;
use strum::IntoEnumIterator;
use ytmusicapi_types::endpoint::{CallStub, EndpointType};

#[derive(Debug, Clone, Args)]
#[command(about = "Call ytmusicapi endpoints", long_about = None)]
pub struct CallCommand {
    /// Endpoint name (e.g., AccountInfo, get_account_info)
    ///
    /// Run without arguments to see available endpoints
    pub function_name: Option<String>,
    /// Return raw API response (bypasses type-safe parsing)
    #[arg(long, default_value_t = false)]
    pub raw:           bool,
    /// Positional arguments passed to the method (JSON or strings)
    pub function_args: Vec<String>,
}

impl CallCommand {
    pub fn run(self, client: &ytmusicapi_py::YTMusic) -> anyhow::Result<Value> {
        // If no endpoint provided, show available endpoints
        let Some(fn_name) = self.function_name else {
            print_available_endpoints();
            return Ok(Value::Null);
        };

        let args: Vec<Value> = self
            .function_args
            .iter()
            .map(|arg| serde_json::from_str(arg).unwrap_or_else(|_| Value::String(arg.clone())))
            .collect();

        if self.raw {
            // Use call_raw for raw API response
            let raw_args = Value::Array(args);
            client
                .call_raw(&fn_name, &raw_args)
                .with_context(|| format!("Failed to call '{fn_name}'"))
        } else {
            let endpoint = resolve_endpoint(&fn_name)?;
            let fn_name = endpoint.function_name();

            // Use dynamic dispatch with type-safe call
            let request_opt = args.first().and_then(|v| v.as_str()).map(String::from);

            client
                .call_endpoint(&endpoint, request_opt)
                .with_context(|| format!("Failed to call '{fn_name}'"))
        }
    }
}

/// Print available endpoints to stdout
fn print_available_endpoints() {
    println!("Available endpoints:\n");

    for ep in EndpointType::iter() {
        println!("  {} ({})", ep, ep.function_name());
    }

    println!("\nUsage:");
    println!("  ytmusicapi call <ENDPOINT> [ARGS]...");
    println!("  ytmusicapi call <ENDPOINT> --raw [ARGS]...");
    println!("\nExamples:");
    println!("  ytmusicapi call AccountInfo");
    println!(
        "  ytmusicapi call Playlist '{{\"playlistId\":\"PLrAXtmErZgOeiKm4sgNOknGvNjby9efdf\"}}'"
    );
}

/// Resolve user input to an `EndpointType`.
///
/// Accepts either:
/// - Variant name: "AccountInfo", "Playlist"
/// - Python function name: "get_account_info", "get_playlist"
fn resolve_endpoint(input: &str) -> anyhow::Result<EndpointType> {
    // Try parsing as variant name (EnumString)
    if let Ok(ep) = input.parse::<EndpointType>() {
        return Ok(ep);
    }

    // Try matching by function_name property
    for ep in EndpointType::iter() {
        if ep.function_name() == input {
            return Ok(ep);
        }
    }

    // Build helpful error message
    let available: Vec<String> = EndpointType::iter()
        .map(|ep| format!("  {} ({})", ep, ep.function_name()))
        .collect();

    bail!(
        "Unknown endpoint '{}'\n\nAvailable endpoints:\n{}",
        input,
        available.join("\n")
    );
}
