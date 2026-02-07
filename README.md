# ytmusicapi-rs

Rust wrappers and tooling around the Python [`ytmusicapi`](https://github.com/sigma67/ytmusicapi) project.

This repository is focused on a **Python-backed implementation** (`ytmusicapi-py` + `ytmusicapi-sys`).
Native-driver work has been dropped from the current public release scope.

## Project Status

- Scope: Python wrapper first (public crate direction)
- Typed endpoint models: generated in `ytmusicapi-types`
- CLI: available in `ytmusicapi-cmd`
- Endpoint validation progress: about 51% currently validated (`docs/ENDPOINTS_STATUS.md`, last updated 2026-02-05)

## Architecture

- `crates/ytmusicapi-sys`: low-level bridge to Python `ytmusicapi`
- `crates/ytmusicapi-driver/ytmusicapi-py`: typed Rust client on top of `ytmusicapi-sys`
- `crates/ytmusicapi-types`: generated request/response endpoint types
- `crates/cmd`: command-line tool for endpoint calls

## Quick Start

Prerequisites:

- Rust toolchain (see `rust-toolchain.toml`)
- A valid YouTube Music cookie string

Build:

```bash
cargo build -p ytmusicapi-cmd
```

Create cookie file:

```bash
mkdir -p ~/.config/ytmusicapi
printf '%s' 'YOUR_COOKIE_STRING' > ~/.config/ytmusicapi/cookie.txt
```

Call endpoint from CLI:

```bash
cargo run -p ytmusicapi-cmd -- call get_artist "UCmMUZbaYdNH0bEd1PAlAqsA"
```

Use as library:

```rust
use ytmusicapi_py::YTMusic;
use ytmusicapi_types::artist::ArtistEndpoint;

let client = YTMusic::new(cookie)?;
let artist = client.call::<ArtistEndpoint>("UCmMUZbaYdNH0bEd1PAlAqsA".into())?;
```

## Public Release Focus

Before publishing broadly, the remaining work is mainly around:

- endpoint coverage and fixture quality
- API stability and semver policy
- release packaging/docs cleanup

## License

Apache-2.0
