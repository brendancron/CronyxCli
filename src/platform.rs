/// Canonical OS name used in release asset filenames.
pub fn os() -> &'static str {
    match std::env::consts::OS {
        "macos" => "macos",
        "linux" => "linux",
        "windows" => "windows",
        other => panic!("unsupported OS: {other}"),
    }
}

/// Canonical architecture name used in release asset filenames.
pub fn arch() -> &'static str {
    match std::env::consts::ARCH {
        "aarch64" => "arm64",
        "x86_64" => "x86_64",
        other => panic!("unsupported architecture: {other}"),
    }
}

/// Archive extension for the current platform.
pub fn archive_ext() -> &'static str {
    if cfg!(target_os = "windows") {
        "zip"
    } else {
        "tar.gz"
    }
}

/// Compiler binary name for the current platform.
pub fn compiler_binary_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "cronyxc.exe"
    } else {
        "cronyxc"
    }
}

/// Rust target triple used in CronyxLang release asset filenames.
///
/// e.g. "aarch64-apple-darwin", "x86_64-pc-windows-msvc"
pub fn compiler_target_triple() -> &'static str {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => "aarch64-apple-darwin",
        ("macos", "x86_64") => "x86_64-apple-darwin",
        ("linux", "x86_64") => "x86_64-unknown-linux-gnu",
        ("linux", "aarch64") => "aarch64-unknown-linux-gnu",
        ("windows", "x86_64") => "x86_64-pc-windows-msvc",
        (os, arch) => panic!("unsupported platform: {os}-{arch}"),
    }
}
