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

use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};
use tracing::{debug, info};

mod build_info;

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
    GetAccountInfo(GetAccountInfoArgs),
    GetLibraryPlaylists(GetLibraryPlaylistsArgs),
    GetPlaylist(GetPlaylistArgs),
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

#[derive(Debug, Clone, Args)]
#[command(flatten_help = true)]
#[command(about = "Get account info for the authenticated user")]
#[command(
    long_about = "Get account info for the authenticated user.\n\nExamples:\n  ytmusicapi \
                  get-account-info"
)]
struct GetAccountInfoArgs {
    #[arg(long, short, help = "Print the raw account menu response JSON.")]
    source: bool,
}

impl GetAccountInfoArgs {
    fn run(self, client: ytmusicapi_py::YTMusic) -> Result<()> {
        let info = client
            .get_account_info(self.source)
            .context("Failed to fetch account info")?;

        let output = serde_json::to_string_pretty(&info).context("Failed to serialize output")?;

        println!("get_account_info {output}");

        Ok(())
    }
}

#[derive(Debug, Clone, Args)]
#[command(flatten_help = true)]
#[command(about = "Get playlists from user's library")]
struct GetLibraryPlaylistsArgs {
    #[arg(
        long,
        short,
        help = "Number of playlists to retrieve (default: 25, use 0 for all)"
    )]
    limit: Option<u32>,
}

impl GetLibraryPlaylistsArgs {
    fn run(self, client: ytmusicapi_py::YTMusic) -> Result<()> {
        let limit = if self.limit == Some(0) {
            None
        } else {
            self.limit
        };
        let playlists = client
            .get_library_playlists(limit)
            .context("Failed to fetch library playlists")?;
        debug!("Found {:?}", playlists);

        Ok(())
    }
}

#[derive(Debug, Clone, Args)]
#[command(flatten_help = true)]
#[command(about = "Get detailed information about a specific playlist")]
struct GetPlaylistArgs {
    #[arg(help = "Playlist ID")]
    playlist_id: String,

    #[arg(
        long,
        short,
        help = "Maximum number of songs to retrieve (use 0 for all)"
    )]
    limit: Option<u32>,
}

impl GetPlaylistArgs {
    fn run(self, client: ytmusicapi_py::YTMusic) -> Result<()> {
        let limit = if self.limit == Some(0) {
            None
        } else {
            self.limit
        };
        let playlist = client
            .get_playlist(&self.playlist_id, limit)
            .context("Failed to fetch playlist")?;

        let output =
            serde_json::to_string_pretty(&playlist).context("Failed to serialize output")?;

        println!("{output}");

        Ok(())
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

    let cookie_path = ytmusicapi_paths::config_dir().join("cookie.txt");
    let cookie = fs::read_to_string(&cookie_path)
        .with_context(|| format!("Failed to read cookie file at {}", cookie_path.display()))?;
    let client = ytmusicapi_py::YTMusic::new(&cookie)
        .context("Failed to initialize YouTube Music client")?;

    let cli = Cli::parse();
    match cli.commands {
        Commands::Hello(_) => {
            HelloArgs::run();
            Ok(())
        }
        Commands::GetAccountInfo(args) => args.run(client),
        Commands::GetLibraryPlaylists(args) => args.run(client),
        Commands::GetPlaylist(args) => args.run(client),
    }?;

    anyhow::Ok(())
}
