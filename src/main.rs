use std::path::PathBuf;

use anyhow::{anyhow, Context, Result};
use clap::{Parser, Subcommand};

mod compiler;
mod manifest;
mod paths;
mod platform;
mod toolchain;

#[derive(Parser)]
#[command(name = "cronyx", version, about = "The Cronyx language toolchain manager")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Manage installed compiler versions
    Toolchain {
        #[command(subcommand)]
        command: ToolchainCommands,
    },
    /// Run a Cronyx project or file
    Run {
        /// Path to a .cx file (bypasses cronyx.toml discovery)
        file: Option<PathBuf>,
        /// Arguments forwarded to the program
        #[arg(last = true)]
        args: Vec<String>,
    },
    /// Build a Cronyx project without running it
    Build {
        #[arg(long, default_value = "build")]
        outdir: PathBuf,
    },
    /// Scaffold a new Cronyx project
    New { name: String },
    /// Print the CLI version
    Version,
}

#[derive(Subcommand)]
enum ToolchainCommands {
    /// Download and install a compiler version
    Install { version: String },
    /// List installed compiler versions
    List,
    /// Remove an installed compiler version
    Uninstall { version: String },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Toolchain { command } => match command {
            ToolchainCommands::Install { version } => toolchain::install(&version),
            ToolchainCommands::List => toolchain::list(),
            ToolchainCommands::Uninstall { version } => toolchain::uninstall(&version),
        },
        Commands::Run { file, args } => cmd_run(file, args),
        Commands::Build { .. } => {
            eprintln!("error: `cronyx build` is not yet implemented");
            std::process::exit(1);
        }
        Commands::New { .. } => {
            eprintln!("error: `cronyx new` is not yet implemented");
            std::process::exit(1);
        }
        Commands::Version => {
            println!("cronyx {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
    }
}

fn cmd_run(file: Option<PathBuf>, args: Vec<String>) -> Result<()> {
    let (entry_file, required_version) = if let Some(path) = file {
        // File mode — bypass manifest discovery
        (path, None)
    } else {
        // Manifest mode — walk up from CWD
        let manifest_path = manifest::find().ok_or_else(|| {
            anyhow!(
                "no cronyx.toml found in current directory or any parent\n\
                 hint: run `cronyx new <name>` to create a new project, \
                 or `cronyx run <file.cx>` to run a file directly"
            )
        })?;
        let manifest = manifest::load(&manifest_path)?;
        let manifest_dir = manifest_path.parent().unwrap();
        let entry = manifest.entry_file(manifest_dir);
        let version = manifest.compiler.map(|c| c.version);
        (entry, version)
    };

    let compiler = compiler::resolve(required_version.as_deref())?;

    let status = std::process::Command::new(&compiler)
        .arg(&entry_file)
        .args(&args)
        .status()
        .with_context(|| format!("failed to run {}", compiler.display()))?;

    std::process::exit(status.code().unwrap_or(1));
}
