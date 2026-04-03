use anyhow::Result;

use crate::paths;

pub fn list() -> Result<()> {
    let toolchains_dir = paths::toolchains_dir()?;

    if !toolchains_dir.exists() {
        println!("No compiler versions installed.");
        println!("Run `cronyx toolchain install <version>` to install one.");
        return Ok(());
    }

    let mut versions: Vec<String> = std::fs::read_dir(&toolchains_dir)?
        .filter_map(|entry| {
            let entry = entry.ok()?;
            if entry.file_type().ok()?.is_dir() {
                entry.file_name().into_string().ok()
            } else {
                None
            }
        })
        .collect();

    if versions.is_empty() {
        println!("No compiler versions installed.");
        println!("Run `cronyx toolchain install <version>` to install one.");
        return Ok(());
    }

    versions.sort();
    println!("Installed compiler versions:");
    for version in &versions {
        let binary = paths::compiler_binary(version)?;
        if binary.exists() {
            println!("  {version}");
        } else {
            println!("  {version} (incomplete — binary missing, try reinstalling)");
        }
    }

    Ok(())
}
