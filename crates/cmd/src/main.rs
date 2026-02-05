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

use std::fs;

use anyhow::Context;
use clap::{Parser, Subcommand};
use tracing::info;

mod build_info;
mod commands;

#[derive(Debug, Parser)]
#[clap(
    name = "ytmusicapi",
    about = "ytmusicapi-cmd",
    author = build_info::AUTHOR,
    version = build_info::FULL_VERSION
)]
struct Cli {
    #[command(subcommand)]
    commands: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    Call(commands::call::CallCommand),
    Search(commands::search::SearchCommand),
}

fn main() -> anyhow::Result<()> {
    let _guards = ytmusicapi_common_telemetry::logging::init_global_logging(
        "ytmusicapi",
        &ytmusicapi_common_telemetry::logging::LoggingOptions::builder()
            .dir(ytmusicapi_paths::logs_dir().to_string_lossy().to_string())
            .append_stdout(true)
            .level("ytmusicapi=debug".to_string())
            .build(),
        &ytmusicapi_common_telemetry::logging::TracingOptions::default(),
        None,
    );
    info!("Starting ytmusicapi-cmd...");

    let cli = Cli::parse();
    match cli.commands {
        Commands::Call(call_cmd) => {
            let cookie_path = ytmusicapi_paths::config_dir().join("cookie.txt");
            let cookie = fs::read_to_string(&cookie_path).with_context(|| {
                format!("Failed to read cookie file at {}", cookie_path.display())
            })?;
            let client = ytmusicapi_py::YTMusic::new(&cookie)
                .context("Failed to initialize YouTube Music client")?;

            let result = call_cmd.run(&client)?;
            let output =
                serde_json::to_string_pretty(&result).context("Failed to format output")?;
            println!("{output}");

            Ok(())
        }
        Commands::Search(search_cmd) => {
            let cookie_path = ytmusicapi_paths::config_dir().join("cookie.txt");
            let cookie = fs::read_to_string(&cookie_path).with_context(|| {
                format!("Failed to read cookie file at {}", cookie_path.display())
            })?;
            let client = ytmusicapi_py::YTMusic::new(&cookie)
                .context("Failed to initialize YouTube Music client")?;

            let result = search_cmd.run(&client)?;
            let output =
                serde_json::to_string_pretty(&result).context("Failed to format output")?;
            println!("{output}");

            Ok(())
        }
    }
}
