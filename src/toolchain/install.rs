use std::io::{self, Read};
use std::path::Path;

use anyhow::{bail, Context, Result};
use indicatif::{ProgressBar, ProgressStyle};
use sha2::{Digest, Sha256};

use crate::{paths, platform};

const CRONYXLANG_REPO: &str = "brendancron/CronyxLang";

fn release_base_url(version: &str) -> String {
    format!("https://github.com/{CRONYXLANG_REPO}/releases/download/{version}")
}

fn asset_name(version: &str) -> String {
    format!(
        "cronyxc-{version}-{os}-{arch}.{ext}",
        os = platform::os(),
        arch = platform::arch(),
        ext = platform::archive_ext(),
    )
}

pub fn install(version: &str) -> Result<()> {
    let toolchain_dir = paths::toolchain_dir(version)?;
    let binary_path = paths::compiler_binary(version)?;

    if binary_path.exists() {
        println!(
            "cronyxc {version} is already installed at {}",
            binary_path.display()
        );
        return Ok(());
    }

    println!(
        "Installing cronyxc {version} for {}-{}...",
        platform::os(),
        platform::arch()
    );

    // Fetch checksums
    let checksums_url = format!("{}/checksums.txt", release_base_url(version));
    let checksums = fetch_text(&checksums_url)
        .with_context(|| format!("failed to fetch checksums for cronyxc {version}\n  url: {checksums_url}"))?;

    let asset_name = asset_name(version);
    let expected_hash = parse_checksum(&checksums, &asset_name).with_context(|| {
        format!("could not find checksum for {asset_name} in checksums.txt")
    })?;

    // Download archive
    let asset_url = format!("{}/{}", release_base_url(version), asset_name);
    let archive_bytes = fetch_with_progress(&asset_url, &asset_name)
        .with_context(|| format!("failed to download {asset_url}"))?;

    // Verify checksum
    verify_sha256(&archive_bytes, &expected_hash).context("SHA256 verification failed — the downloaded file may be corrupt or tampered with")?;
    println!("Checksum verified.");

    // Extract binary
    std::fs::create_dir_all(&toolchain_dir)
        .with_context(|| format!("failed to create {}", toolchain_dir.display()))?;

    extract_binary(&archive_bytes, &asset_name, &binary_path)?;

    // Mark executable on Unix
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(&binary_path)
            .with_context(|| format!("failed to read permissions on {}", binary_path.display()))?
            .permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&binary_path, perms)
            .with_context(|| format!("failed to set permissions on {}", binary_path.display()))?;
    }

    println!("Installed cronyxc {version} to {}", binary_path.display());
    Ok(())
}

fn fetch_text(url: &str) -> Result<String> {
    let client = reqwest::blocking::Client::new();
    let response = client
        .get(url)
        .send()
        .with_context(|| format!("GET {url}"))?;

    if !response.status().is_success() {
        bail!("HTTP {} fetching {url}", response.status());
    }

    response.text().context("failed to read response body")
}

fn fetch_with_progress(url: &str, filename: &str) -> Result<Vec<u8>> {
    let client = reqwest::blocking::Client::new();
    let response = client
        .get(url)
        .send()
        .with_context(|| format!("GET {url}"))?;

    if !response.status().is_success() {
        bail!("HTTP {} fetching {url}", response.status());
    }

    let content_length = response.content_length().unwrap_or(0);
    let pb = ProgressBar::new(content_length);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{msg}\n  [{bar:40}] {bytes}/{total_bytes} ({eta})")
            .unwrap()
            .progress_chars("=> "),
    );
    pb.set_message(filename.to_string());

    let mut bytes = Vec::with_capacity(content_length as usize);
    let mut reader = pb.wrap_read(response);
    reader
        .read_to_end(&mut bytes)
        .context("failed to read response body")?;
    pb.finish_and_clear();

    Ok(bytes)
}

/// Parses `sha256sum`-format checksums and returns the hash for `filename`.
///
/// Expected format: `<hash>  <filename>` (two spaces) per line.
fn parse_checksum(checksums: &str, filename: &str) -> Option<String> {
    checksums.lines().find_map(|line| {
        let (hash, name) = line.split_once("  ")?;
        if name.trim() == filename {
            Some(hash.trim().to_string())
        } else {
            None
        }
    })
}

fn verify_sha256(data: &[u8], expected_hex: &str) -> Result<()> {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let computed = hex::encode(hasher.finalize());
    if computed != expected_hex {
        bail!(
            "checksum mismatch\n  expected: {expected_hex}\n  computed: {computed}"
        );
    }
    Ok(())
}

fn extract_binary(archive: &[u8], archive_name: &str, dest: &Path) -> Result<()> {
    if archive_name.ends_with(".tar.gz") {
        extract_from_tar_gz(archive, dest)
    } else if archive_name.ends_with(".zip") {
        extract_from_zip(archive, dest)
    } else {
        bail!("unknown archive format: {archive_name}")
    }
}

fn extract_from_tar_gz(archive: &[u8], dest: &Path) -> Result<()> {
    use flate2::read::GzDecoder;
    use tar::Archive;

    let gz = GzDecoder::new(io::Cursor::new(archive));
    let mut tar = Archive::new(gz);
    let binary_name = platform::compiler_binary_name();

    for entry in tar.entries().context("failed to read tar archive")? {
        let mut entry = entry.context("failed to read tar entry")?;
        let path = entry.path().context("failed to read tar entry path")?.into_owned();

        if path.file_name().map_or(false, |n| n == binary_name) {
            let mut out = std::fs::File::create(dest)
                .with_context(|| format!("failed to create {}", dest.display()))?;
            io::copy(&mut entry, &mut out).context("failed to extract binary")?;
            return Ok(());
        }
    }

    bail!("could not find {binary_name} in archive")
}

fn extract_from_zip(archive: &[u8], dest: &Path) -> Result<()> {
    use zip::ZipArchive;

    let cursor = io::Cursor::new(archive);
    let mut zip = ZipArchive::new(cursor).context("failed to open zip archive")?;
    let binary_name = platform::compiler_binary_name();

    for i in 0..zip.len() {
        let mut file = zip.by_index(i).context("failed to read zip entry")?;
        let entry_path = std::path::PathBuf::from(file.name());

        if entry_path.file_name().map_or(false, |n| n == binary_name) {
            let mut out = std::fs::File::create(dest)
                .with_context(|| format!("failed to create {}", dest.display()))?;
            io::copy(&mut file, &mut out).context("failed to extract binary")?;
            return Ok(());
        }
    }

    bail!("could not find {binary_name} in archive")
}
