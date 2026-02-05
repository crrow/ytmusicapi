# build.rs Refactor Design

## Problem

`crates/ytmusicapi-types/build.rs` has several issues:

1. **Duplicated logic** — snake_case to PascalCase conversion appears in both `process_json_file` and `generate_endpoint_rs`
2. **Pointless name round-tripping** — strips `get_` prefix for module name, then adds `Get` back for enum variants
3. **Inconsistent error handling** — mixes `Option` returns, `.unwrap()`, `.ok()?`, and `eprintln!` + silent skip
4. **Oversized function** — `generate_endpoint_file` (~140 lines) mixes unrelated concerns
5. **strum import error** — generated `endpoint.rs` imports from `strum` but the `derive` feature is not enabled; should use `strum_macros` instead

## Design

### Core Data Structure

Introduce `EndpointInfo` to centralize endpoint metadata:

```rust
struct EndpointInfo {
    module_name: String,   // "album", "playlist"
    method_name: String,   // "get_album", "get_playlist"
    type_name: String,     // "Album", "Playlist"
    json_path: PathBuf,
}
```

### Helper Functions

- `to_pascal_case(&str) -> String` — single source of truth for snake_case to PascalCase conversion
- `EndpointInfo::from_json_path(path) -> Option<EndpointInfo>` — unifies filename parsing, date stripping, `get_` removal, and PascalCase conversion

### Generated `endpoint.rs` Changes

- Enum variants drop `Get` prefix: `GetAlbum` becomes `Album`
- Use `strum_macros::EnumProperty` to store function name mapping
- Import derives from `strum_macros` instead of `strum`
- Remove unused `needs_auth` default method from `Endpoint` trait
- Remove `#[strum(serialize_all = "snake_case")]`

Example output:

```rust
use serde::{de::DeserializeOwned, Serialize};
use strum_macros::{Display, EnumIter, EnumProperty, EnumString};

pub trait Endpoint {
    type Request: Serialize + DeserializeOwned;
    type Response: DeserializeOwned;
    const FUNCTION_NAME: &'static str;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumString, Display, EnumIter, EnumProperty)]
pub enum EndpointType {
    #[strum(props(function_name = "get_account_info"))]
    AccountInfo,
    #[strum(props(function_name = "get_explore"))]
    Explore,
    // ...
}
```

### Error Handling

Build script failures should be loud, not silent. Change from `Option<()>` returns with `.ok()?` to explicit `.expect()` / panic on failure. If quicktype fails or file IO fails, the build should fail.

### `generate_endpoint_file` Decomposition

Split into focused functions:

- `is_manually_maintained(path) -> bool` — check for "Auto-generated" comment
- `run_quicktype(json_path, type_name) -> String` — invoke quicktype CLI, panic on failure
- `write_endpoint_file(path, info, response_code)` — assemble and write the file

The orchestrator becomes:

```rust
fn generate_endpoint_file(info: &EndpointInfo, out_dir: &Path) {
    let endpoint_file = out_dir.join(format!("{}.rs", info.module_name));
    if is_manually_maintained(&endpoint_file) {
        return;
    }
    let response_code = run_quicktype(&info.json_path, &info.type_name);
    write_endpoint_file(&endpoint_file, info, &response_code);
    rustfmt(&endpoint_file);
}
```

### Unchanged

- Single file structure (no module split)
- `quote`/`proc_macro2` retained for code generation
- JSON collection from both `python/` and `test/` directories
- rustfmt invocation with nightly toolchain
- Manual maintenance detection via "Auto-generated" comment
