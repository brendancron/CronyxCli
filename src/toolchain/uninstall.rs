use anyhow::{bail, Context, Result};

use crate::paths;

pub fn uninstall(version: &str) -> Result<()> {
    let toolchain_dir = paths::toolchain_dir(version)?;

    if !toolchain_dir.exists() {
        bail!("cronyxc {version} is not installed");
    }

    std::fs::remove_dir_all(&toolchain_dir)
        .with_context(|| format!("failed to remove {}", toolchain_dir.display()))?;

    println!("Uninstalled cronyxc {version}.");
    Ok(())
}
