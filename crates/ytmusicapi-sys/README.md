# ytmusicapi-sys

Rust bindings to the Python [ytmusicapi](https://github.com/sigma67/ytmusicapi) library with **zero Python installation required**.

## Features

- ✅ **No Python Required**: Python runtime and ytmusicapi are embedded at build time
- ✅ **Zero Setup**: Just `cargo add ytmusicapi-sys` and it works
- ✅ **Cross-Platform**: Supports macOS (aarch64) and Linux (x86_64)
- ✅ **Type-Safe**: Rust bindings with serde_json integration

## Quick Start

```rust
use ytmusicapi_sys::YTMusic;
use serde_json::json;

// Create client with cookie authentication
let yt = YTMusic::from_cookie_file("headers_auth.json")?;

// Search for music
let results = yt.call_method("search", json!(["Oasis Wonderwall"]))?;
println!("Search results: {}", results);
```

## How It Works

1. **Build Time**: Uses `uv` to download Python 3.10 and install ytmusicapi
2. **Packaging**: Bundles Python + ytmusicapi into a tar.gz (embedded in binary)
3. **Runtime**: Extracts Python on first use to `~/.local/share/ytmusicapi/`
4. **Execution**: PyO3 provides seamless Rust ↔ Python interop

## Binary Size

- Compressed (in binary): ~20-25MB
- Extracted (on disk): ~40-60MB
- First-run extraction: ~3-5 seconds

## Embedded Dependencies

This crate embeds the following software:

- **Python 3.10**: Licensed under PSF License 2.0
- **ytmusicapi 1.11.5**: Licensed under MIT License

See LICENSE-THIRD-PARTY for full license texts.

## Platform Support

- ✅ macOS (aarch64-apple-darwin)
- ✅ Linux (x86_64-unknown-linux-gnu)
- ❌ Windows (not yet supported)

## Build Requirements

- Rust 1.70+ (edition 2024)
- Internet connection (to download Python during first build)

## License

Apache 2.0
