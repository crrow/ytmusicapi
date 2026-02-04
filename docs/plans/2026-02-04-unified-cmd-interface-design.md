# Unified CMD Interface Design

**Date**: 2026-02-04
**Status**: Approved
**Author**: Claude & Ryan

## Overview

Refactor `ytmusicapi-cmd` to use a unified `call` command that leverages the new generic `client.call::<E>()` method, eliminating code duplication across endpoint implementations.

## Goals

- Consolidate all endpoint calls under a single `call` command
- Use the generic `client.call::<E>()` method for all endpoints
- Maintain user-friendly CLI with positional arguments and flags
- Make adding new endpoints trivial (3 steps instead of full implementation)

## CLI Design

### Command Structure

```bash
ytmusicapi call <endpoint> [OPTIONS]

# Examples
ytmusicapi call account-info
ytmusicapi call library-playlists --limit 50
ytmusicapi call playlist <PLAYLIST_ID> --limit 100
```

### Code Architecture

```rust
// Top-level commands
enum Commands {
    Hello(HelloArgs),      // Keep test command
    Call(CallCommand),     // New unified call command
}

// Call command with nested endpoint subcommands
struct CallCommand {
    #[command(subcommand)]
    endpoint: EndpointCommands,
}

// All endpoints as subcommands
enum EndpointCommands {
    AccountInfo(AccountInfoArgs),
    LibraryPlaylists(LibraryPlaylistsArgs),
    Playlist(PlaylistArgs),
    // Future endpoints added here
}
```

## Implementation Pattern

### Unified Trait

```rust
trait EndpointRunner {
    type Endpoint: ytmusicapi_types::endpoint::Endpoint;

    fn build_request(self) -> <Self::Endpoint as Endpoint>::Request;

    fn run(self, client: &YTMusic) -> anyhow::Result<Value> {
        let request = self.build_request();
        let response = client.call::<Self::Endpoint>(request)?;
        serde_json::to_value(response)
            .context("Failed to serialize response to JSON")
    }
}
```

### Per-Endpoint Implementation

Each endpoint only needs to implement `build_request()`:

**AccountInfo:**
```rust
#[derive(Debug, Clone, Args)]
#[command(about = "Get account info for the authenticated user")]
struct AccountInfoArgs {
    // No parameters needed
}

impl EndpointRunner for AccountInfoArgs {
    type Endpoint = AccountInfoEndpoint;

    fn build_request(self) -> AccountInfoRequest {
        "".into()
    }
}
```

**LibraryPlaylists:**
```rust
#[derive(Debug, Clone, Args)]
#[command(about = "Get playlists from user's library")]
struct LibraryPlaylistsArgs {
    #[arg(long, short, help = "Number of playlists (0 for all)")]
    limit: Option<u32>,
}

impl EndpointRunner for LibraryPlaylistsArgs {
    type Endpoint = LibraryPlaylistsEndpoint;

    fn build_request(self) -> LibraryPlaylistsRequest {
        self.limit.map(|l| l.to_string()).unwrap_or_default().into()
    }
}
```

**Playlist:**
```rust
#[derive(Debug, Clone, Args)]
#[command(about = "Get detailed playlist information")]
struct PlaylistArgs {
    #[arg(help = "Playlist ID")]
    playlist_id: String,

    #[arg(long, short, help = "Max songs (0 for all)")]
    limit: Option<u32>,
}

impl EndpointRunner for PlaylistArgs {
    type Endpoint = PlaylistEndpoint;

    fn build_request(self) -> PlaylistRequest {
        self.playlist_id.into()
    }
}
```

### Main Dispatch

```rust
match cli.commands {
    Commands::Hello(_) => {
        println!("Hello, world!");
        Ok(())
    }
    Commands::Call(call_cmd) => {
        let result = match call_cmd.endpoint {
            EndpointCommands::AccountInfo(args) => args.run(&client),
            EndpointCommands::LibraryPlaylists(args) => args.run(&client),
            EndpointCommands::Playlist(args) => args.run(&client),
        }?;

        let output = serde_json::to_string_pretty(&result)
            .context("Failed to format output")?;
        println!("{}", output);

        Ok(())
    }
}
```

## Error Handling

Unified error handling through `anyhow`:

```rust
impl From<ytmusicapi_py::Error> for anyhow::Error {
    fn from(err: ytmusicapi_py::Error) -> Self {
        anyhow::anyhow!("YTMusic API error: {}", err)
    }
}
```

## Benefits

### Code Reduction

**Before (per endpoint):**
```rust
impl GetPlaylistArgs {
    fn run(self, client: YTMusic) -> Result<()> {
        let playlist = client.get_playlist(&self.playlist_id, limit)?;
        let output = serde_json::to_string_pretty(&playlist)?;
        println!("{output}");
        Ok(())
    }
}
```

**After (per endpoint):**
```rust
impl EndpointRunner for PlaylistArgs {
    type Endpoint = PlaylistEndpoint;
    fn build_request(self) -> PlaylistRequest {
        self.playlist_id.into()
    }
    // run() method provided automatically!
}
```

### Extensibility

Adding a new endpoint requires only 3 steps:

1. Add variant to `EndpointCommands` enum
2. Define `XxxArgs` struct with clap attributes
3. Implement `EndpointRunner` trait (only `build_request()`)

No need to:
- Write custom `run()` logic
- Handle serialization/deserialization
- Manage error conversion
- Format output

## Migration Plan

1. Add `EndpointRunner` trait
2. Add `CallCommand` and `EndpointCommands` structs
3. Migrate existing endpoints one by one:
   - AccountInfo
   - LibraryPlaylists
   - Playlist
4. Update main dispatch logic
5. Remove old `GetAccountInfo`, `GetLibraryPlaylists`, `GetPlaylist` commands
6. Test all endpoints

## Testing Strategy

Verify each endpoint works:
```bash
ytmusicapi call account-info
ytmusicapi call library-playlists --limit 10
ytmusicapi call playlist <TEST_PLAYLIST_ID>
```

Compare output with old commands to ensure compatibility.

## Future Enhancements

- Add `--raw` flag for all endpoints to show unparsed JSON
- Add `--format` flag for different output formats (json, yaml, table)
- Auto-generate endpoint list from `ytmusicapi-types` modules
