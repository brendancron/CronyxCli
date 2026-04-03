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
