# Embedded Python Runtime Design

**Date**: 2026-02-03
**Status**: Approved
**Goal**: Enable users to use ytmusicapi crate without installing Python

## Background

Current implementation requires users to have Python and ytmusicapi installed on their system. This creates friction for Rust developers who want a simple `cargo add ytmusicapi` experience.

**Current Problem**:
- PyO3 links to system Python at compile time (version varies)
- Runtime attempts to download Python and modify sys.path (doesn't work)
- Users need to manually install Python + ytmusicapi

**Desired State**:
- `cargo add ytmusicapi` → works immediately
- No Python installation required
- Self-contained binary

## Solution Overview

**Approach**: Embed Python runtime + ytmusicapi at build time

```
Build Time (build.rs):
  1. Use uv to download Python 3.10 standalone
  2. Install ytmusicapi==1.11.5 into Python's site-packages
  3. Package as .tar.gz
  4. Embed with include_bytes!

Compile Time:
  PyO3 links to the embedded Python (via PYO3_PYTHON)

Runtime:
  1. First call: Extract embedded Python to data_dir()
  2. Set PYTHONHOME environment variable
  3. PyO3 auto-initialize uses embedded Python
  4. User API works transparently
```

## Architecture

### File Structure

```
ytmusicapi-sys/
├── build.rs                 # NEW: Download & package Python
├── Cargo.toml              # Update: Add build dependencies
├── src/
│   ├── lib.rs              # MODIFY: Use embedded runtime
│   ├── runtime.rs          # NEW: Extract & initialize
│   └── convert.rs          # KEEP: Unchanged
└── python-bundle/          # BUILD OUTPUT (gitignore)
    └── python-3.10-{platform}.tar.gz
```

### Component Responsibilities

**build.rs**:
- Detect target platform (aarch64-apple-darwin, x86_64-unknown-linux-gnu)
- Reuse `ytmusicapi-uv` to download Python via uv
- Install ytmusicapi: `python -m pip install ytmusicapi==1.11.5`
- Create tar.gz bundle in $OUT_DIR
- Generate SHA256 hash for integrity check
- Set PYO3_PYTHON for PyO3 compilation

**runtime.rs**:
- `ensure_embedded_python() -> Result<PathBuf>`: Extract bundle on first call
- Check disk space (need 100MB)
- Verify bundle integrity (SHA256)
- Extract to `data_dir()/embedded-python-3.10/`
- Set PYTHONHOME environment variable
- Handle concurrent initialization (OnceLock)

**lib.rs**:
- Replace `ytmusicapi_uv::ensure_python_env()` with `runtime::ensure_embedded_python()`
- Keep existing YTMusic API unchanged

## Build Time Details

### Platform Detection

```rust
// build.rs
let target = env::var("TARGET").unwrap();
let (python_platform, archive_ext) = match target.as_str() {
    "aarch64-apple-darwin" => ("macos-arm64", "tar.gz"),
    "x86_64-unknown-linux-gnu" => ("linux-x64", "tar.gz"),
    _ => panic!("Unsupported platform: {}", target),
};
```

### Python Download via uv

```rust
// Reuse ytmusicapi-uv logic in build.rs context
let runtime = tokio::runtime::Runtime::new()?;
runtime.block_on(async {
    let python = uv_python::PythonInstallation::find_or_download(
        Some(&PythonRequest::parse("3.10")),
        EnvironmentPreference::Any,
        PythonPreference::Managed,
        PythonDownloads::Automatic,
        &client_builder,
        &cache,
        // ... other params
    ).await?;

    Ok(python.into_interpreter())
})?
```

### Package Installation

```rust
let python_exe = python_dir.join("bin/python");

// Install pip
Command::new(&python_exe)
    .args(["-m", "ensurepip", "--upgrade"])
    .status()?;

// Install ytmusicapi
Command::new(&python_exe)
    .args(["-m", "pip", "install", "ytmusicapi==1.11.5"])
    .status()?;
```

### Bundling

```rust
use flate2::write::GzEncoder;
use tar::Builder;

let bundle_path = out_dir.join("python-bundle.tar.gz");
let gz = GzEncoder::new(File::create(&bundle_path)?, Compression::best());
let mut tar = Builder::new(gz);

tar.append_dir_all("python", &python_dir)?;
tar.finish()?;

// Generate hash
let hash = sha256_file(&bundle_path)?;
println!("cargo:rustc-env=PYTHON_BUNDLE_SHA256={}", hash);

// Tell PyO3 to use this Python
println!("cargo:rustc-env=PYO3_PYTHON={}", python_exe.display());
```

## Runtime Details

### First-Time Extraction

```rust
// runtime.rs
static PYTHON_BUNDLE: &[u8] = include_bytes!(concat!(
    env!("OUT_DIR"),
    "/python-bundle.tar.gz"
));

pub fn ensure_embedded_python() -> Result<PathBuf> {
    static RUNTIME_DIR: OnceLock<PathBuf> = OnceLock::new();

    RUNTIME_DIR.get_or_try_init(|| {
        let dir = data_dir().join("embedded-python-3.10");

        if !dir.exists() {
            check_disk_space(&dir, 100 * 1024 * 1024)?;
            verify_bundle_integrity()?;
            extract_tarball(PYTHON_BUNDLE, &dir)?;
        }

        // Set PYTHONHOME for PyO3
        std::env::set_var("PYTHONHOME", &dir);

        Ok(dir)
    }).cloned()
}
```

### Integration with YTMusic

```rust
// lib.rs
impl YTMusic {
    pub fn from_cookie_file(path: impl AsRef<Path>) -> Result<Self, String> {
        // Ensure Python is ready
        runtime::ensure_embedded_python()
            .map_err(|e| format!("Failed to initialize Python: {}", e))?;

        Python::attach(|py| {
            // Rest of the code unchanged
            let ytmusic_module = py.import("ytmusicapi")?;
            // ...
        })
    }
}
```

## Error Handling

### Scenarios

1. **Insufficient disk space**:
   ```
   Error: Failed to extract Python runtime
   Cause: Insufficient disk space (need 100MB, available: 50MB)
   ```

2. **Corrupted bundle**:
   ```
   Error: Python bundle integrity check failed
   Cause: SHA256 mismatch (expected: abc123, got: def456)
   Action: This indicates a build system issue or corrupted download
   ```

3. **Permission denied**:
   ```
   Error: Cannot write to data directory
   Cause: Permission denied: /Users/ryan/Library/Application Support/ytmusicapi
   Action: Fallback to temp directory
   ```

4. **Concurrent extraction**:
   - Use `OnceLock` for in-process synchronization
   - Use file lock for cross-process synchronization

### User-Friendly Messages

```rust
pub enum RuntimeError {
    DiskSpaceLow { available: u64, required: u64 },
    PermissionDenied { path: PathBuf },
    CorruptedBundle { expected: String, actual: String },
    ExtractionFailed { reason: String },
}

impl Display for RuntimeError {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::DiskSpaceLow { available, required } => write!(
                f,
                "Insufficient disk space: need {}MB, available {}MB",
                required / 1024 / 1024,
                available / 1024 / 1024
            ),
            // ... other variants with helpful messages
        }
    }
}
```

## Testing Strategy

### Build-Time Tests

```rust
// In build.rs or separate test
#[test]
fn verify_python_works() {
    let python_exe = /* path from build */;

    // Test Python runs
    let output = Command::new(&python_exe)
        .args(["-c", "import sys; print(sys.version)"])
        .output()
        .unwrap();
    assert!(output.status.success());

    // Test ytmusicapi installed
    let output = Command::new(&python_exe)
        .args(["-c", "import ytmusicapi; print(ytmusicapi.__version__)"])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "1.11.5");
}
```

### Runtime Tests

```rust
#[test]
fn test_extract_embedded_python() {
    let temp = TempDir::new().unwrap();
    ytmusicapi_paths::set_custom_data_dir(temp.path());

    let python_dir = ensure_embedded_python().unwrap();

    assert!(python_dir.exists());
    assert!(python_dir.join("bin/python").exists());
    assert!(python_dir.join("lib/python3.10/site-packages/ytmusicapi").exists());
}

#[test]
fn test_concurrent_initialization() {
    let temp = TempDir::new().unwrap();
    ytmusicapi_paths::set_custom_data_dir(temp.path());

    // Spawn multiple threads trying to initialize
    let handles: Vec<_> = (0..10)
        .map(|_| {
            std::thread::spawn(|| ensure_embedded_python())
        })
        .collect();

    // All should succeed and return same path
    let results: Vec<_> = handles.into_iter()
        .map(|h| h.join().unwrap().unwrap())
        .collect();

    assert!(results.windows(2).all(|w| w[0] == w[1]));
}
```

### Integration Tests

```rust
#[test]
fn test_ytmusic_api_works() {
    use serde_json::json;

    // This should work without any manual setup
    let yt = YTMusic::from_cookie(json!({
        "User-Agent": "test"
    })).unwrap();

    // Verify we can call methods (may fail without real auth, but shouldn't crash)
    let result = yt.call_method("search", json!(["test"]));
    // Check it fails gracefully, not with "module not found"
}
```

### CI Configuration

```yaml
# .github/workflows/test.yml
strategy:
  matrix:
    include:
      - os: macos-latest
        target: aarch64-apple-darwin
      - os: ubuntu-latest
        target: x86_64-unknown-linux-gnu

steps:
  - name: Build
    run: cargo build --release --target ${{ matrix.target }}

  - name: Test
    run: cargo test --release --target ${{ matrix.target }}

  - name: Check binary size
    run: |
      size=$(ls -lh target/${{ matrix.target }}/release/libytmusicapi_sys.* | awk '{print $5}')
      echo "Binary size: $size"
      # Should be < 30MB
```

## Performance Expectations

- **First run extraction**: < 5 seconds
- **Subsequent startups**: < 100ms (cached)
- **Binary size**: 20-30MB compressed
- **Extracted size**: 40-60MB on disk
- **Build time**: 2-5 minutes first time, cached afterwards

## Implementation Phases

### Phase 1: Refactor ytmusicapi-uv (2-3 hours)
- Extract download logic into reusable functions
- Add `build_time` feature flag
- Test in isolation

### Phase 2: Implement build.rs (3-4 hours)
- Integrate uv download
- Install ytmusicapi
- Create tar.gz bundle
- Generate SHA256
- Configure PYO3_PYTHON

### Phase 3: Runtime extraction (2-3 hours)
- Implement `runtime.rs`
- Modify `lib.rs` to use embedded Python
- Error handling and recovery

### Phase 4: Testing & Polish (3-4 hours)
- Unit tests for all components
- Integration tests
- CI configuration
- Documentation updates

**Total estimated time**: 10-14 hours

## Platform Support

- ✅ macOS (aarch64-apple-darwin) - Apple Silicon
- ✅ Linux (x86_64-unknown-linux-gnu) - Linux x64
- ❌ Windows - Not in scope for initial implementation
- ❌ macOS (x86_64-apple-darwin) - Intel Mac - Can add later if needed

## License Compliance

### Embedded Dependencies

1. **Python 3.10**:
   - License: Python Software Foundation License (PSF-2.0)
   - Compatible with Apache 2.0: ✅ Yes
   - Action: Include Python license in LICENSE-THIRD-PARTY

2. **ytmusicapi 1.11.5**:
   - License: MIT
   - Compatible with Apache 2.0: ✅ Yes
   - Action: Include ytmusicapi license in LICENSE-THIRD-PARTY

### README Disclosure

```markdown
## Embedded Dependencies

This crate embeds the following software:

- **Python 3.10**: Licensed under PSF License 2.0
- **ytmusicapi 1.11.5**: Licensed under MIT License

See [LICENSE-THIRD-PARTY](LICENSE-THIRD-PARTY) for full license texts.
```

## Alternatives Considered

### Alternative 1: PyO3 abi3 + Dynamic Linking
**Rejected**: Still requires user to install Python, doesn't meet "zero setup" goal.

### Alternative 2: PyOxidizer
**Rejected**: More complex tooling, harder to maintain, larger binaries (30-50MB).

### Alternative 3: Pure Rust Rewrite
**Rejected**: Massive effort, ytmusicapi has 50+ API methods and reverse-engineered logic.

### Alternative 4: Python Package via maturin
**Rejected**: Target audience is Rust developers, not Python developers.

## Risks and Mitigations

| Risk | Impact | Mitigation |
|------|--------|------------|
| Large binary size (25-30MB) | High | Acceptable for CLI tools; document clearly |
| Build time increase (2-5 min first build) | Medium | Caching; only happens once per platform |
| Python version conflicts | Low | Use isolated embedded Python, no system interaction |
| License compliance issues | High | Audit and document all licenses |
| Platform-specific bugs | Medium | Comprehensive CI testing on all platforms |

## Success Criteria

- [ ] User can `cargo add ytmusicapi` without installing Python
- [ ] First API call succeeds within 5 seconds (extraction time)
- [ ] Subsequent calls work instantly
- [ ] Binary size < 30MB
- [ ] Tests pass on macOS (arm64) and Linux (x64)
- [ ] Clear error messages for all failure modes
- [ ] Documentation includes license disclosures

## Future Enhancements

1. **Windows Support**: Add x86_64-pc-windows-msvc target
2. **Lazy Extraction**: Only extract on first actual Python call
3. **Compression Optimization**: Use better compression for smaller binaries
4. **Version Management**: Support multiple ytmusicapi versions
5. **Pure Rust Gradual Migration**: Replace Python calls with Rust implementations over time
