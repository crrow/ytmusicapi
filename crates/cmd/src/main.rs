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
use clap::{Args, Parser, Subcommand};
use serde_json::Value;
use tracing::info;
use ytmusicapi_types::endpoint::Endpoint;

mod build_info;
mod commands;

/// Trait for running endpoints through the unified call interface
trait EndpointRunner {
    type Endpoint: Endpoint;

    fn build_request(self) -> <Self::Endpoint as Endpoint>::Request;

    fn run(self, client: &ytmusicapi_py::YTMusic) -> anyhow::Result<Value>
    where
        Self: Sized,
        <Self::Endpoint as Endpoint>::Response: serde::Serialize,
    {
        let request = self.build_request();
        let response = client
            .call::<Self::Endpoint>(request)
            .context("Failed to call endpoint")?;
        serde_json::to_value(response).context("Failed to serialize response to JSON")
    }
}

#[derive(Debug, Parser)]
#[clap(
name = "ytmusicapi",
about= "ytmusicapi-cmd",
author = build_info::AUTHOR,
version = build_info::FULL_VERSION)]
struct Cli {
    #[command(subcommand)]
    commands: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    Hello(HelloArgs),
    Call(CallCommand),
}

#[derive(Debug, Clone, Args)]
#[command(about = "Call ytmusicapi endpoints")]
struct CallCommand {
    #[command(subcommand)]
    endpoint: EndpointCommands,
}

#[derive(Debug, Clone, Subcommand)]
enum EndpointCommands {
    AccountInfo(AccountInfoArgs),
    LibraryPlaylists(LibraryPlaylistsArgs),
    Playlist(PlaylistArgs),
}

// New unified endpoint Args structs

#[derive(Debug, Clone, Args)]
#[command(about = "Get account info for the authenticated user")]
struct AccountInfoArgs {
    // No parameters needed
}

impl EndpointRunner for AccountInfoArgs {
    type Endpoint = ytmusicapi_types::account_info::AccountInfoEndpoint;

    fn build_request(self) -> ytmusicapi_types::account_info::AccountInfoRequest {
        String::new().into()
    }
}

#[derive(Debug, Clone, Args)]
#[command(about = "Get playlists from user's library")]
struct LibraryPlaylistsArgs {
    #[arg(long, short, help = "Number of playlists (0 for all)")]
    limit: Option<u32>,
}

impl EndpointRunner for LibraryPlaylistsArgs {
    type Endpoint = ytmusicapi_types::library_playlists::LibraryPlaylistsEndpoint;

    fn build_request(self) -> ytmusicapi_types::library_playlists::LibraryPlaylistsRequest {
        self.limit.map(|l| l.to_string()).unwrap_or_default().into()
    }
}

#[derive(Debug, Clone, Args)]
#[command(about = "Get detailed playlist information")]
struct PlaylistArgs {
    #[arg(help = "Playlist ID")]
    playlist_id: String,

    #[arg(long, short, help = "Max songs (0 for all)")]
    limit: Option<u32>,
}

impl EndpointRunner for PlaylistArgs {
    type Endpoint = ytmusicapi_types::playlist::PlaylistEndpoint;

    fn build_request(self) -> ytmusicapi_types::playlist::PlaylistRequest {
        self.playlist_id.into()
    }
}

#[derive(Debug, Clone, Args)]
#[command(flatten_help = true)]
#[command(about = "Print hello")]
#[command(long_about = "Print hello.\n\nExamples:\n  ytmusicapi hello")]
struct HelloArgs {}

impl HelloArgs {
    fn run() {
        println!("Hello, world!");
    }
}

fn main() -> anyhow::Result<()> {
    // Initialize tracing subscriber
    let _guards = ytmusicapi_common_telemetry::logging::init_global_logging(
        "ytmusicapi",
        &ytmusicapi_common_telemetry::logging::LoggingOptions::builder()
            .dir(ytmusicapi_paths::logs_dir().to_string_lossy().to_string())
            .append_stdout(true) // Always output to stdout for easier debugging
            .level("ytmusicapi=debug".to_string()) // Set debug level to see instrument logs
            .build(),
        &ytmusicapi_common_telemetry::logging::TracingOptions::default(),
        None,
    );
    info!("Starting ytmusicapi-cmd...");

    let cli = Cli::parse();
    match cli.commands {
        Commands::Hello(_) => {
            HelloArgs::run();
            anyhow::Ok(())
        }
        Commands::Call(call_cmd) => {
            // Initialize client only when needed
            let cookie_path = ytmusicapi_paths::config_dir().join("cookie.txt");
            let cookie = fs::read_to_string(&cookie_path).with_context(|| {
                format!("Failed to read cookie file at {}", cookie_path.display())
            })?;
            let client = ytmusicapi_py::YTMusic::new(&cookie)
                .context("Failed to initialize YouTube Music client")?;

            let result = match call_cmd.endpoint {
                EndpointCommands::AccountInfo(args) => args.run(&client),
                EndpointCommands::LibraryPlaylists(args) => args.run(&client),
                EndpointCommands::Playlist(args) => args.run(&client),
            }?;

            let output =
                serde_json::to_string_pretty(&result).context("Failed to format output")?;
            println!("{}", output);

            Ok(())
        }
    }?;

    anyhow::Ok(())
}
