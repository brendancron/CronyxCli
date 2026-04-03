use std::path::PathBuf;

use anyhow::{Context, Result};

pub fn home_dir() -> Result<PathBuf> {
    dirs::home_dir().context("could not determine home directory")
}

pub fn cronyx_dir() -> Result<PathBuf> {
    Ok(home_dir()?.join(".cronyx"))
}

pub fn toolchains_dir() -> Result<PathBuf> {
    Ok(cronyx_dir()?.join("toolchains"))
}

pub fn toolchain_dir(version: &str) -> Result<PathBuf> {
    Ok(toolchains_dir()?.join(version))
}

pub fn compiler_binary(version: &str) -> Result<PathBuf> {
    Ok(toolchain_dir(version)?.join(crate::platform::compiler_binary_name()))
}
