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

use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};

use proc_macro2::{Ident, Span};
use quote::quote;

/// Endpoints that don't require request parameters
/// Their Request type will be a unit struct instead of wrapping a String
const ENDPOINTS_WITHOUT_PARAMS: &[&str] = &[
    "account_info",
    "home",
    "explore",
    "library_playlists",
    "saved_episodes",
    "playlist",
];
/// Endpoints whose request/response types are manually maintained.
const MANUAL_ENDPOINTS: &[&str] = &["search", "search_songs", "user"];

/// How the request type is generated for an endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RequestSource {
    Auto,
    Manual,
}

/// How the response types are generated for an endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ResponseSource {
    AutoFromJson,
    Manual,
}

/// Metadata for a single API endpoint, derived from a JSON test data file.
#[derive(Debug, Clone)]
struct EndpointMeta {
    /// Module name, e.g., "album", "playlist_audio"
    module_name:     String,
    /// Call method suffix, e.g., "playlist_audio" for call_playlist_audio
    call_name:       String,
    /// Python method name, e.g., "get_album", "get_playlist_audio"
    method_name:     String,
    /// PascalCase type prefix, e.g., "Album", "PlaylistAudio"
    type_name:       String,
    /// Path to JSON test data file
    json_path:       PathBuf,
    /// How the request type is generated
    request_source:  RequestSource,
    /// How the response types are generated
    response_source: ResponseSource,
}

impl EndpointMeta {
    /// Parse endpoint metadata from a JSON file path.
    ///
    /// Strips date prefix ("2024_03_get_album" -> "get_album"),
    /// then strips "get_" for the module name ("get_album" -> "album").
    fn from_json_path(json_path: &Path) -> Option<Self> {
        let filename = json_path.file_stem()?.to_str()?;

        let method_name = filename
            .split('_')
            .skip_while(|part| part.parse::<u32>().is_ok())
            .collect::<Vec<_>>()
            .join("_");

        let module_name = method_name
            .strip_prefix("get_")
            .unwrap_or(&method_name)
            .to_string();

        let type_name = to_pascal_case(&module_name);

        Some(Self {
            module_name: module_name.clone(),
            call_name: module_name,
            method_name,
            type_name,
            json_path: json_path.to_path_buf(),
            request_source: RequestSource::Auto,
            response_source: ResponseSource::AutoFromJson,
        })
    }
}

/// Convert snake_case to PascalCase: "account_info" -> "AccountInfo"
fn to_pascal_case(s: &str) -> String {
    s.split('_')
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().collect::<String>() + chars.as_str()
            })
        })
        .collect()
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=YTMUSICAPI_ENV");

    if env::var("YTMUSICAPI_ENV").as_deref() != Ok("dev") {
        println!(
            "cargo:warning=ytmusicapi-types code generation skipped (set YTMUSICAPI_ENV=dev to \
             regenerate)"
        );
        return;
    }

    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let workspace_root = PathBuf::from(&manifest_dir)
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    let out_dir = PathBuf::from(&manifest_dir).join("src");

    // Collect JSON files from both directories
    let mut json_files = Vec::new();

    let python_test_dir = workspace_root
        .join("python")
        .join("ytmusicapi")
        .join("tests")
        .join("data")
        .join("expected_output");
    if python_test_dir.exists() {
        collect_json_files(&python_test_dir, &mut json_files);
    }

    let local_test_dir = workspace_root.join("test").join("data");
    if local_test_dir.exists() {
        collect_json_files(&local_test_dir, &mut json_files);
    }

    // Parse and deduplicate endpoints by module name (BTreeMap keeps sorted order)
    let mut endpoint_map: BTreeMap<String, EndpointMeta> = BTreeMap::new();
    for json_path in &json_files {
        if let Some(meta) = EndpointMeta::from_json_path(json_path) {
            endpoint_map.insert(meta.module_name.clone(), meta);
        }
    }

    let manual = manual_endpoints(&workspace_root, &endpoint_map);

    for module in MANUAL_ENDPOINTS {
        endpoint_map.remove(*module);
    }

    let mut endpoints: Vec<&EndpointMeta> = endpoint_map.values().collect();
    for meta in &manual {
        endpoints.push(meta);
    }

    let quicktype_available = is_quicktype_available();
    if !quicktype_available {
        println!("cargo:warning=quicktype not found; using checked-in generated endpoint files");
    }

    // Generate per-endpoint module files
    for meta in &endpoints {
        generate_endpoint_file(meta, &out_dir, quicktype_available);
    }

    // Generate shared files
    generate_endpoint_rs(&out_dir, &endpoints);
    generate_lib_rs(&out_dir, &endpoints);

    // Tell Cargo to rerun if inputs change
    for json_path in &json_files {
        println!("cargo:rerun-if-changed={}", json_path.display());
    }
}

fn is_quicktype_available() -> bool {
    Command::new("quicktype")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
}

fn collect_json_files(dir: &Path, files: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("json") {
                files.push(path);
            }
        }
    }
}

fn manual_endpoints(
    workspace_root: &Path,
    discovered: &BTreeMap<String, EndpointMeta>,
) -> Vec<EndpointMeta> {
    let test_data_dir = workspace_root.join("test").join("data");

    let mut endpoints = Vec::new();
    for module in MANUAL_ENDPOINTS {
        if *module == "search_songs" {
            let (module_name, type_name, json_name, call_name, method_name) = (
                "search",
                "SearchSongs",
                "search_songs.json",
                "search_songs",
                "search_songs",
            );

            endpoints.push(EndpointMeta {
                module_name:     module_name.to_string(),
                call_name:       call_name.to_string(),
                method_name:     method_name.to_string(),
                type_name:       type_name.to_string(),
                json_path:       test_data_dir.join(json_name),
                request_source:  RequestSource::Manual,
                response_source: ResponseSource::Manual,
            });
            continue;
        }

        if let Some(meta) = discovered.get(*module) {
            let mut meta = meta.clone();
            meta.request_source = RequestSource::Manual;
            meta.response_source = ResponseSource::Manual;
            endpoints.push(meta);
            continue;
        }

        // Fallback for manual endpoints without JSON fixtures.
        let json_name = if test_data_dir.join(format!("get_{module}.json")).exists() {
            format!("get_{module}.json")
        } else {
            format!("{module}.json")
        };
        let method_name = if json_name.starts_with("get_") {
            format!("get_{module}")
        } else {
            module.to_string()
        };

        endpoints.push(EndpointMeta {
            module_name: module.to_string(),
            call_name: module.to_string(),
            method_name,
            type_name: to_pascal_case(module),
            json_path: test_data_dir.join(json_name),
            request_source: RequestSource::Manual,
            response_source: ResponseSource::Manual,
        });
        eprintln!(
            "Warning: manual endpoint '{module}' not found in discovered JSON metadata; using \
             fallback"
        );
    }

    endpoints
}

// ---------------------------------------------------------------------------
// Per-endpoint file generation
// ---------------------------------------------------------------------------

fn generate_endpoint_file(meta: &EndpointMeta, out_dir: &Path, quicktype_available: bool) {
    let endpoint_file = out_dir.join(format!("{}.rs", meta.module_name));

    if meta.request_source == RequestSource::Manual {
        if meta.response_source == ResponseSource::AutoFromJson {
            generate_response_only_file(meta, out_dir, quicktype_available);
        }
        println!("Skipping {} (manual request)", meta.module_name);
        return;
    }

    if is_manually_maintained(&endpoint_file) {
        println!("Skipping {} (manually maintained)", meta.module_name);
        return;
    }

    if !quicktype_available {
        if endpoint_file.exists() {
            println!(
                "Skipping {} (quicktype not available; using checked-in file)",
                meta.module_name
            );
            return;
        }

        panic!(
            "quicktype is required to generate {} but is not installed and no checked-in file \
             exists at {}",
            meta.module_name,
            endpoint_file.display()
        );
    }

    let raw_response = run_quicktype(&meta.json_path, &meta.type_name, out_dir);
    let response_code = strip_quicktype_boilerplate(&raw_response);
    write_endpoint_file(&endpoint_file, meta, &response_code);
    rustfmt(&endpoint_file);

    println!("Generated {}.rs", meta.module_name);
}

/// A file is manually maintained if it exists and does NOT contain the
/// "Auto-generated" marker in its leading comments.
fn is_manually_maintained(path: &Path) -> bool {
    let Ok(content) = fs::read_to_string(path) else {
        return false;
    };
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with("//") {
            if trimmed.contains("Auto-generated") {
                return false;
            }
            continue;
        }
        break;
    }
    true
}

/// Run quicktype to generate Rust response types from a JSON file.
fn run_quicktype(json_path: &Path, type_name: &str, out_dir: &Path) -> String {
    let temp_file = out_dir.join(format!("_quicktype_tmp_{type_name}.rs"));

    let output = Command::new("quicktype")
        .args([
            "--lang",
            "rust",
            "--src-lang",
            "json",
            "--top-level",
            &format!("{type_name}Response"),
            "--density",
            "dense",
            "--visibility",
            "public",
            "--derive-debug",
            "--derive-clone",
            "--derive-partial-eq",
            "--no-enums",
            "-o",
            temp_file.to_str().expect("invalid temp file path"),
            json_path.to_str().expect("invalid JSON path"),
        ])
        .env("NODE_NO_WARNINGS", "1")
        .output()
        .unwrap_or_else(|e| panic!("Failed to execute quicktype: {e}"));

    assert!(
        output.status.success(),
        "quicktype failed for {}: {}",
        json_path.display(),
        String::from_utf8_lossy(&output.stderr)
    );

    let content = fs::read_to_string(&temp_file).unwrap_or_else(|e| {
        panic!(
            "Failed to read quicktype output {}: {e}",
            temp_file.display()
        )
    });
    fs::remove_file(&temp_file).ok();
    content
}

/// Strip quicktype's header comments, example code, and duplicate serde
/// imports.
fn strip_quicktype_boilerplate(raw: &str) -> String {
    raw.lines()
        .skip_while(|line| line.trim().is_empty() || line.trim().starts_with("//"))
        .filter(|line| {
            let trimmed = line.trim();
            !trimmed.starts_with("use serde::") && !trimmed.is_empty()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Write the assembled endpoint module file.
fn write_endpoint_file(path: &Path, meta: &EndpointMeta, response_code: &str) {
    let endpoint_ident = Ident::new(&format!("{}Endpoint", meta.type_name), Span::call_site());
    let request_ident = Ident::new(&format!("{}Request", meta.type_name), Span::call_site());
    let response_ident = Ident::new(&format!("{}Response", meta.type_name), Span::call_site());
    let method_name = &meta.method_name;

    // Check if this endpoint requires parameters
    let needs_params = !ENDPOINTS_WITHOUT_PARAMS.contains(&meta.module_name.as_str());

    let request_def = if needs_params {
        quote! {
            #[derive(Debug, Clone, Serialize, Deserialize, From, Into, Deref, DerefMut, AsRef, Display)]
            pub struct #request_ident(String);
        }
    } else {
        quote! {
            #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
            pub struct #request_ident;
        }
    };

    let code = quote! {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct #endpoint_ident;

        impl Endpoint for #endpoint_ident {
            type Request = #request_ident;
            type Response = #response_ident;
            const FUNCTION_NAME: &'static str = #method_name;
        }

        #request_def
    };

    let mut file =
        File::create(path).unwrap_or_else(|e| panic!("Failed to create {}: {e}", path.display()));

    writeln!(
        file,
        "// Auto-generated by build.rs - do not edit manually\n"
    )
    .unwrap();

    if needs_params {
        writeln!(
            file,
            "use derive_more::{{AsRef, Deref, DerefMut, Display, From, Into}};"
        )
        .unwrap();
    }

    writeln!(file, "use serde::{{Deserialize, Serialize}};").unwrap();
    writeln!(file, "use crate::endpoint::Endpoint;\n").unwrap();
    writeln!(file, "{code}").unwrap();
    writeln!(file, "// Response types generated by quicktype").unwrap();
    writeln!(file, "{response_code}").unwrap();
}

fn generate_response_only_file(meta: &EndpointMeta, out_dir: &Path, quicktype_available: bool) {
    let response_dir = out_dir.join(&meta.module_name);
    let response_file = response_dir.join(format!("{}_gen.rs", meta.module_name));

    if !quicktype_available {
        if response_file.exists() {
            println!(
                "Skipping {}_gen.rs (quicktype not available; using checked-in file)",
                meta.module_name
            );
            return;
        }

        panic!(
            "quicktype is required to generate {} but is not installed and no checked-in file \
             exists at {}",
            meta.module_name,
            response_file.display()
        );
    }

    fs::create_dir_all(&response_dir).unwrap_or_else(|e| {
        panic!(
            "Failed to create response dir {}: {e}",
            response_dir.display()
        )
    });
    let raw_response = run_quicktype(&meta.json_path, &meta.type_name, out_dir);
    let response_code = strip_quicktype_boilerplate(&raw_response);

    let mut file = File::create(&response_file)
        .unwrap_or_else(|e| panic!("Failed to create {}: {e}", response_file.display()));

    writeln!(
        file,
        "// Auto-generated by build.rs - do not edit manually\n"
    )
    .unwrap();
    writeln!(file, "use serde::{{Deserialize, Serialize}};").unwrap();
    writeln!(file, "{response_code}").unwrap();
    drop(file);
    rustfmt(&response_file);
    println!("Generated {}_gen.rs", meta.module_name);
}

// ---------------------------------------------------------------------------
// CallStub trait generation
// ---------------------------------------------------------------------------

/// Generate CallStub trait method implementations for each endpoint
fn generate_call_stub_methods(endpoints: &[&EndpointMeta]) -> Vec<proc_macro2::TokenStream> {
    endpoints
        .iter()
        .map(|info| {
            let method_ident = Ident::new(&info.call_name, Span::call_site());
            let module = Ident::new(&info.module_name, Span::call_site());
            let request_type = Ident::new(&format!("{}Request", info.type_name), Span::call_site());
            let endpoint_type =
                Ident::new(&format!("{}Endpoint", info.type_name), Span::call_site());

            quote! {
                fn #method_ident(&self, request: crate::#module::#request_type)
                    -> std::result::Result<serde_json::Value, Self::Error>
                {
                    let response = self.call_typed::<crate::#module::#endpoint_type>(request)?;
                    ::serde_json::to_value(response).map_err(|e| self.serialize_error(e))
                }
            }
        })
        .collect()
}

/// Generate dispatch match arms for call_endpoint method
fn generate_call_endpoint_dispatch(endpoints: &[&EndpointMeta]) -> Vec<proc_macro2::TokenStream> {
    endpoints
        .iter()
        .map(|info| {
            let variant = Ident::new(&info.type_name, Span::call_site());
            let method_ident = Ident::new(&info.call_name, Span::call_site());
            let module = Ident::new(&info.module_name, Span::call_site());
            let request_type = Ident::new(&format!("{}Request", info.type_name), Span::call_site());

            let needs_params = !ENDPOINTS_WITHOUT_PARAMS.contains(&info.module_name.as_str());

            if needs_params {
                quote! {
                    EndpointType::#variant => {
                        let req = crate::#module::#request_type::from(request.unwrap_or_default());
                        self.#method_ident(req)
                    }
                }
            } else {
                quote! {
                    EndpointType::#variant => {
                        let req = crate::#module::#request_type;
                        self.#method_ident(req)
                    }
                }
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// endpoint.rs generation (trait + enum)
// ---------------------------------------------------------------------------

fn generate_endpoint_rs(out_dir: &Path, endpoints: &[&EndpointMeta]) {
    let endpoint_file = out_dir.join("endpoint.rs");
    let mut file = File::create(&endpoint_file).expect("Failed to create endpoint.rs");

    writeln!(
        file,
        "// Auto-generated by build.rs - do not edit manually\n"
    )
    .unwrap();

    let endpoint_trait = quote! {
        use serde::{{Serialize, de::DeserializeOwned}};
        use strum_macros::{{Display, EnumString, EnumIter, EnumProperty}};
        use strum::EnumProperty;

        /// Trait for defining API endpoints with request/response types
        pub trait Endpoint {
            type Request: Serialize + DeserializeOwned;
            type Response: Serialize + DeserializeOwned;
            const FUNCTION_NAME: &'static str;
        }
    };
    writeln!(file, "{endpoint_trait}\n").unwrap();

    // Generate strum-compatible simple enum variants
    let strum_variants: Vec<_> = endpoints
        .iter()
        .map(|info| {
            let variant = Ident::new(&info.type_name, Span::call_site());
            let fn_name = &info.method_name;
            quote! {
                #[strum(props(function_name = #fn_name))]
                #variant
            }
        })
        .collect();

    let enum_code = quote! {
        /// Endpoint type for string parsing (strum-compatible)
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumString, Display, EnumIter, EnumProperty)]
        pub enum EndpointType {
            #(#strum_variants),*
        }

        impl EndpointType {
            #[must_use]
            pub fn function_name(self) -> &'static str {
                self.get_str("function_name").unwrap_or("unknown_endpoint")
            }
        }
    };

    writeln!(file, "{enum_code}").unwrap();

    // Generate CallStub trait
    let call_stub_methods = generate_call_stub_methods(endpoints);
    let dispatch_arms = generate_call_endpoint_dispatch(endpoints);

    let call_stub_trait = quote! {
        /// Trait providing type-safe endpoint call stubs with dynamic dispatch
        pub trait CallStub {
            /// Associated error type for call operations
            type Error;

            /// Core typed call method - must be implemented by driver
            fn call_typed<E>(&self, request: E::Request)
                -> std::result::Result<E::Response, Self::Error>
            where E: Endpoint;

            /// Serialize error conversion - must be implemented by driver
            fn serialize_error(&self, source: serde_json::Error) -> Self::Error;

            #(#call_stub_methods)*

            /// Dynamic dispatch helper method
            ///
            /// For parameterless endpoints (AccountInfo, Explore, LibraryPlaylists), pass None.
            /// For endpoints requiring parameters, pass Some(request_string).
            fn call_endpoint(&self, endpoint: &EndpointType, request: Option<String>)
                -> std::result::Result<serde_json::Value, Self::Error>
            {
                match endpoint {
                    #(#dispatch_arms),*
                }
            }
        }
    };

    writeln!(file, "\n{call_stub_trait}").unwrap();
    drop(file);
    rustfmt(&endpoint_file);

    println!(
        "Generated endpoint.rs with {} endpoint variants",
        endpoints.len()
    );
}

// ---------------------------------------------------------------------------
// lib.rs generation
// ---------------------------------------------------------------------------

fn generate_lib_rs(out_dir: &Path, endpoints: &[&EndpointMeta]) {
    let lib_file = out_dir.join("lib.rs");
    let mut file = File::create(&lib_file).expect("Failed to create lib.rs");

    writeln!(
        file,
        "// Auto-generated by build.rs - do not edit manually\n"
    )
    .unwrap();
    writeln!(
        file,
        "#![allow(clippy::derive_partial_eq_without_eq, clippy::struct_excessive_bools, \
         clippy::too_many_lines)]\n"
    )
    .unwrap();
    writeln!(file, "pub mod endpoint;\n").unwrap();

    let mut modules: BTreeSet<String> = BTreeSet::new();
    for info in endpoints {
        modules.insert(info.module_name.clone());
    }
    for module_name in &modules {
        let module_ident = Ident::new(module_name, Span::call_site());
        let code = quote! { pub mod #module_ident; };
        writeln!(file, "{code}").unwrap();
    }

    drop(file);
    rustfmt(&lib_file);

    println!("Generated lib.rs with {} modules", endpoints.len());
}

// ---------------------------------------------------------------------------
// Formatting
// ---------------------------------------------------------------------------

/// Run rustfmt on a file using nightly toolchain with project config.
fn rustfmt(file: &Path) {
    let output = Command::new("cargo")
        .arg("+nightly")
        .arg("fmt")
        .arg("--")
        .arg(file)
        .output();

    match output {
        Ok(output) if output.status.success() => {}
        Ok(output) => {
            eprintln!(
                "Warning: rustfmt failed for {}: {}",
                file.display(),
                String::from_utf8_lossy(&output.stderr)
            );
        }
        Err(e) => {
            eprintln!("Warning: Failed to run rustfmt on {}: {e}", file.display());
        }
    }
}
