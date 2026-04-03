use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct CronyxToml {
    pub package: Package,
    pub compiler: Option<Compiler>,
}

#[derive(Deserialize)]
pub struct Package {
    #[allow(dead_code)]
    pub name: String,
    #[allow(dead_code)]
    pub version: String,
    pub entry: Option<String>,
}

#[derive(Deserialize)]
pub struct Compiler {
    pub version: String,
}

impl CronyxToml {
    /// Resolves the entry file path relative to the manifest's directory.
    pub fn entry_file(&self, manifest_dir: &Path) -> PathBuf {
        let entry = self.package.entry.as_deref().unwrap_or("main.cx");
        manifest_dir.join(entry)
    }
}

/// Walks up from the current directory until `cronyx.toml` is found.
pub fn find() -> Option<PathBuf> {
    let start = std::env::current_dir().ok()?;
    let mut dir: &Path = &start;
    loop {
        let candidate = dir.join("cronyx.toml");
        if candidate.exists() {
            return Some(candidate);
        }
        dir = dir.parent()?;
    }
}

pub fn load(path: &Path) -> Result<CronyxToml> {
    let contents = std::fs::read_to_string(path)
        .with_context(|| format!("failed to read {}", path.display()))?;
    toml::from_str(&contents)
        .with_context(|| format!("failed to parse {}", path.display()))
}
