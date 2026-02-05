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

use anyhow::Context;
use clap::Args;
use serde_json::Value;

#[derive(Debug, Clone, Args)]
#[command(about = "Call ytmusicapi endpoints")]
pub struct CallCommand {
    /// Python method name (e.g., get_playlist, get_account_info)
    pub function_name: String,
    /// Positional arguments passed to the method
    pub function_args: Vec<String>,
}

impl CallCommand {
    pub fn run(self, client: &ytmusicapi_py::YTMusic) -> anyhow::Result<Value> {
        let args: Vec<Value> = self
            .function_args
            .iter()
            .map(|arg| serde_json::from_str(arg).unwrap_or_else(|_| Value::String(arg.clone())))
            .collect();

        client
            .call_raw(&self.function_name, Value::Array(args))
            .with_context(|| format!("Failed to call '{}'", self.function_name))
    }
}
