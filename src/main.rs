use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};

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
        Commands::Run { .. } => {
            eprintln!("error: `cronyx run` is not yet implemented");
            std::process::exit(1);
        }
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
