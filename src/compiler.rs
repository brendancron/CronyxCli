use std::path::PathBuf;

use anyhow::{bail, Result};

use crate::{paths, platform};

/// Resolves the `cronyxc` binary to use, applying version constraints from the manifest.
///
/// Resolution order:
///   1. `~/.cronyx/toolchains/<version>/cronyxc`  (if a version is required)
///   2. `cronyxc` on PATH  (with a warning if the version mismatches)
///   3. Any version installed under `~/.cronyx/toolchains/`  (if no version is required)
///   4. Error with install hint
pub fn resolve(required_version: Option<&str>) -> Result<PathBuf> {
    let binary_name = platform::compiler_binary_name();

    if let Some(version) = required_version {
        // Prefer the exact toolchain version
        let toolchain_binary = paths::compiler_binary(version)?;
        if toolchain_binary.exists() {
            return Ok(toolchain_binary);
        }

        // Fall back to PATH, warn if version differs
        if let Ok(path_binary) = which::which(binary_name) {
            let found = query_version(&path_binary);
            let found_display = found.as_deref().unwrap_or("unknown version");
            // Strip leading 'v' from both sides before comparing
            let required_bare = version.trim_start_matches('v');
            let found_bare = found_display.trim_start_matches('v');
            if required_bare != found_bare {
                eprintln!(
                    "warning: cronyx.toml requires cronyxc {version}, but found {found_display} on PATH"
                );
            }
            return Ok(path_binary);
        }

        bail!(
            "cronyxc {version} is not installed\nhint: run `cronyx toolchain install {version}`"
        );
    }

    // No version constraint — PATH first
    if let Ok(path_binary) = which::which(binary_name) {
        return Ok(path_binary);
    }

    // Then latest installed toolchain
    if let Ok(toolchains) = paths::toolchains_dir() {
        if let Ok(entries) = std::fs::read_dir(&toolchains) {
            let mut versions: Vec<String> = entries
                .filter_map(|e| e.ok())
                .filter_map(|e| {
                    if e.file_type().ok()?.is_dir() {
                        e.file_name().into_string().ok()
                    } else {
                        None
                    }
                })
                .collect();
            versions.sort();
            if let Some(latest) = versions.last() {
                let binary = toolchains.join(latest).join(binary_name);
                if binary.exists() {
                    return Ok(binary);
                }
            }
        }
    }

    bail!(
        "cronyxc not found\nhint: run `cronyx toolchain install <version>` to install the compiler"
    )
}

/// Runs `cronyxc --version` and extracts the version string from the output.
fn query_version(binary: &std::path::Path) -> Option<String> {
    let output = std::process::Command::new(binary)
        .arg("--version")
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout).to_string()
        + &String::from_utf8_lossy(&output.stderr);
    // Find the first token that looks like a version (digits or leading 'v')
    text.split_whitespace()
        .find(|s| {
            let s = s.trim_start_matches('v');
            s.chars().next().map_or(false, |c| c.is_ascii_digit())
        })
        .map(|s| s.to_string())
}
