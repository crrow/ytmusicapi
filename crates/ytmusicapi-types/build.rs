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
    collections::BTreeSet,
    env,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};

use proc_macro2::{Ident, Span};
use quote::quote;

fn main() {
    // Get project root (workspace root)
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let workspace_root = PathBuf::from(&manifest_dir)
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();

    // Output directory for generated types
    let out_dir = PathBuf::from(&manifest_dir).join("src");

    // Collect JSON files from both directories
    let mut json_files = Vec::new();

    // Python test data directory
    let python_test_dir = workspace_root
        .join("python")
        .join("ytmusicapi")
        .join("tests")
        .join("data")
        .join("expected_output");
    if python_test_dir.exists() {
        collect_json_files(&python_test_dir, &mut json_files);
    }

    // Local test data directory
    let local_test_dir = workspace_root.join("test").join("data");
    if local_test_dir.exists() {
        collect_json_files(&local_test_dir, &mut json_files);
    }

    // Track all generated modules
    let mut modules = BTreeSet::new();

    // Generate types for each JSON file
    for json_path in &json_files {
        if let Some(api_name) = process_json_file(json_path, &out_dir) {
            modules.insert(api_name);
        }
    }

    // Generate lib.rs
    generate_lib_rs(&out_dir, &modules);

    // Tell Cargo to rerun if JSON files change
    for json_path in &json_files {
        println!("cargo:rerun-if-changed={}", json_path.display());
    }
    println!("cargo:rerun-if-changed=build.rs");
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

fn process_json_file(json_path: &Path, out_dir: &Path) -> Option<String> {
    let filename = json_path.file_stem()?.to_str()?;

    // Extract method name by removing date prefix (e.g., "2024_03_get_album" ->
    // "get_album")
    let method_name = filename
        .split('_')
        .skip_while(|part| part.parse::<u32>().is_ok())
        .collect::<Vec<_>>()
        .join("_");

    // Remove "get_" prefix (e.g., "get_album" -> "album")
    let api_name = method_name.strip_prefix("get_").unwrap_or(&method_name);

    // Convert snake_case to PascalCase for type name
    let type_name: String = api_name
        .split('_')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            }
        })
        .collect();

    // Generate single endpoint file
    generate_endpoint_file(out_dir, api_name, &method_name, &type_name, json_path)?;

    Some(api_name.to_string())
}

fn generate_endpoint_file(
    out_dir: &Path,
    api_name: &str,
    method_name: &str,
    type_name: &str,
    json_path: &Path,
) -> Option<()> {
    let endpoint_file = out_dir.join(format!("{}.rs", api_name));

    // Check if file exists and is manually maintained
    if endpoint_file.exists() {
        if let Ok(content) = fs::read_to_string(&endpoint_file) {
            let mut is_auto_generated = false;

            for line in content.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if trimmed.starts_with("//") {
                    if trimmed.contains("Auto-generated") {
                        is_auto_generated = true;
                        break;
                    }
                    continue;
                }
                break;
            }

            if !is_auto_generated {
                println!("Skipping {} (manually maintained)", api_name);
                return Some(());
            }
        }
    }

    // Generate Response to temporary file using quicktype
    let temp_response_file = out_dir.join(format!("{}_temp_response.rs", api_name));
    let output = Command::new("quicktype")
        .args([
            "--lang",
            "rust",
            "--src-lang",
            "json",
            "--top-level",
            &format!("{}Response", type_name),
            "--density",
            "dense",
            "--visibility",
            "public",
            "--derive-debug",
            "--derive-clone",
            "--derive-partial-eq",
            "--no-enums",
            "-o",
            temp_response_file.to_str()?,
            json_path.to_str()?,
        ])
        .env("NODE_NO_WARNINGS", "1")
        .output()
        .ok()?;

    if !output.status.success() {
        eprintln!(
            "Warning: Failed to generate response for {}: {}",
            api_name,
            String::from_utf8_lossy(&output.stderr)
        );
        return None;
    }

    // Read the generated response content
    let response_content = fs::read_to_string(&temp_response_file).ok()?;

    // Remove the temporary file
    fs::remove_file(&temp_response_file).ok();

    // Generate the complete endpoint file
    let request_type = Ident::new(&format!("{}Request", type_name), Span::call_site());
    let response_type = Ident::new(&format!("{}Response", type_name), Span::call_site());

    let mut file = File::create(&endpoint_file).ok()?;

    // Write header and imports
    writeln!(file, "\n").ok()?;
    writeln!(
        file,
        "use derive_more::{{AsRef, Deref, DerefMut, Display, From, Into}};"
    )
    .ok()?;
    writeln!(file, "use serde::{{Deserialize, Serialize}};").ok()?;
    writeln!(file, "use crate::endpoint::Endpoint;\n").ok()?;

    // Write Endpoint structure first, then Request type
    let endpoint_type = Ident::new(&format!("{}Endpoint", type_name), Span::call_site());

    let endpoint_code = quote! {
        /// Endpoint configuration
        pub struct #endpoint_type;

        impl Endpoint for #endpoint_type {
            type Request = #request_type;
            type Response = #response_type;

            const FUNCTION_NAME: &'static str = #method_name;
        }

        /// Request type for this endpoint
        #[derive(Debug, Clone, Serialize, Deserialize, From, Into, Deref, DerefMut, AsRef, Display)]
        pub struct #request_type(String);
    };

    writeln!(file, "{}", endpoint_code).ok()?;

    // Write Response types (from quicktype)
    // Skip the quicktype header comments, example code, and duplicate imports
    let response_lines: Vec<&str> = response_content
        .lines()
        .skip_while(|line| {
            line.trim().is_empty()
                || line.trim().starts_with("//")
                || line.trim().starts_with("// ")
        })
        .filter(|line| {
            // Skip duplicate serde imports and empty lines at the start
            let trimmed = line.trim();
            !trimmed.starts_with("use serde::") && !trimmed.is_empty()
        })
        .collect();

    write!(file, "// Response types generated by quicktype from JSON\n").ok()?;
    for line in response_lines {
        writeln!(file, "{}", line).ok()?;
    }

    drop(file);

    // Format the generated file
    rustfmt(&endpoint_file);

    println!("Generated {}.rs", api_name);
    Some(())
}

fn generate_lib_rs(out_dir: &Path, modules: &BTreeSet<String>) {
    let lib_file = out_dir.join("lib.rs");
    let mut file = File::create(&lib_file).expect("Failed to create lib.rs");

    writeln!(
        file,
        "// Auto-generated by build.rs - do not edit manually\n"
    )
    .unwrap();

    // First, export the endpoint module (manually maintained)
    writeln!(file, "pub mod endpoint;").unwrap();
    writeln!(file).unwrap(); // blank line

    // Generate module declarations with proper formatting
    for module_name in modules {
        let module_ident = Ident::new(module_name, Span::call_site());
        let code = quote! { pub mod #module_ident; };
        writeln!(file, "{}", code).unwrap();
    }

    drop(file); // Close file before formatting

    // Format the generated file
    rustfmt(&lib_file);

    println!("Generated lib.rs with {} modules", modules.len());
}

/// Run rustfmt on a file using nightly toolchain with project config
fn rustfmt(file: &Path) {
    // Use cargo fmt with nightly toolchain to respect rustfmt.toml config
    // cargo fmt will automatically find and use the rustfmt.toml in project root
    let output = Command::new("cargo")
        .arg("+nightly")
        .arg("fmt")
        .arg("--")
        .arg(file)
        .output();

    match output {
        Ok(output) if output.status.success() => {
            // Successfully formatted
        }
        Ok(output) => {
            eprintln!(
                "Warning: rustfmt failed for {}: {}",
                file.display(),
                String::from_utf8_lossy(&output.stderr)
            );
        }
        Err(e) => {
            eprintln!(
                "Warning: Failed to run rustfmt on {}: {}",
                file.display(),
                e
            );
        }
    }
}
