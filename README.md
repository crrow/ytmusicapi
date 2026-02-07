# ytmusicapi-rs

Rust wrappers and tooling around the Python [`ytmusicapi`](https://github.com/sigma67/ytmusicapi) project.

This repository is focused on a **Python-backed implementation** (`ytmusicapi-py` + `ytmusicapi-sys`).
Native-driver work has been dropped from the current public release scope.

## Project Status

- Scope: Python wrapper first (public crate direction)
- Typed endpoint models: generated in `ytmusicapi-types`
- CLI: available in `ytmusicapi-cmd`
- Endpoint validation progress: about 51% currently validated (`docs/ENDPOINTS_STATUS.md`, last updated 2026-02-05)
- This is an LLM-assisted ("vibe-coded") project. Some endpoints may appear to work in manual runs, but do not yet have comprehensive automated test coverage.

## Architecture

- `crates/ytmusicapi-sys`: low-level bridge to Python `ytmusicapi`
- `crates/ytmusicapi-driver/ytmusicapi-py`: typed Rust client on top of `ytmusicapi-sys`
- `crates/ytmusicapi-types`: generated request/response endpoint types
- `crates/cmd`: command-line tool for endpoint calls

## Why This Project

There is already good Rust work in this area, especially [`youtui-rs`](https://github.com/idrees/youtui-rs).
But some APIs I need are still missing there.

Python `ytmusicapi` currently has the most complete endpoint coverage.
So I chose a practical path: reuse Python's implementation and wrap it in Rust, instead of rebuilding and maintaining another full parser from scratch.

## Python Runtime Management

This project does not require you to pre-install a specific Python manually.
`ytmusicapi-sys` manages the runtime in two phases:

1. Build time:
- `build.rs` uses `uv` to ensure a Python runtime and virtualenv exist.
- It installs `ytmusicapi` into that virtualenv.
- It writes runtime metadata to the cache directory.

2. Runtime:
- On first call, the crate checks cached metadata and validates the virtualenv.
- If missing or version-mismatched, it re-creates the virtualenv and reinstalls `ytmusicapi`.
- It configures embedded Python (`PYTHONHOME` and `sys.path`) from `pyvenv.cfg` and detected `site-packages`.

Cache location:
- Uses `dirs::cache_dir()/ytmusicapi`
- macOS example: `~/Library/Caches/ytmusicapi`
- Linux example: `~/.cache/ytmusicapi`

Useful env vars:
- `YTMUSICAPI_SKIP_SETUP=1`: skip auto setup in build script
- `YTMUSICAPI_PYTHON_VERSION=3.11`: preferred Python version during build setup
- `YTMUSICAPI_PYTHONPATH=/custom/path`: prepend extra import path at runtime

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
