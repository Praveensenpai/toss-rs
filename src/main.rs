mod empty;
mod list;
mod remove;
mod restore;
const UPDATE: koushin::UpdateConfig = koushin::UpdateConfig::new(
    "Praveensenpai/toss-rs",
    "toss",
    env!("CARGO_PKG_VERSION"),
    "TOSS_NO_UPDATE_CHECK",
)
.with_preferred_asset(koushin::PreferredAsset::linux_x86_64(
    "toss-x86_64-unknown-linux-gnu.tar.gz",
));
mod trash;
mod ui;

use anyhow::Result;
use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::{generate, Shell};
use std::io;

#[derive(Parser)]
#[command(
    name = "toss",
    version,
    about = "A fast, beautiful TUI trash manager",
    long_about = "toss — FreeDesktop.org compliant trash CLI with a beautiful TUI.\nPut, list, restore, empty, or remove trashed files."
)]
struct Cli {
    /// Print version information
    #[arg(short = 'v', action = clap::ArgAction::Version)]
    version_flag: Option<bool>,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Move files or directories to the trash
    Put {
        /// Files or directories to trash
        #[arg(required = true)]
        files: Vec<String>,
    },
    /// Browse trashed files in a TUI
    List,
    /// Interactively restore trashed files via TUI
    Restore {
        /// Overwrite existing files at original path
        #[arg(long)]
        overwrite: bool,
    },
    /// Empty the trash (optionally only files older than N days)
    Empty {
        /// Delete files older than this many days
        days: Option<u64>,
    },
    /// Remove trashed files matching a glob pattern
    Rm {
        /// Glob pattern, e.g. "*.log"
        pattern: String,
    },
    /// Generate shell autocompletions (bash, zsh, fish, powershell, elvish)
    Completions {
        /// Target shell
        #[arg(value_enum)]
        shell: Shell,
    },
    /// Check GitHub Releases and update toss to the latest version
    Update {
        /// Skip confirmation prompt and install immediately
        #[arg(short = 'y', long)]
        yes: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    if let Some(Command::Update { yes }) = cli.command {
        return koushin::run_update_cli(&UPDATE, yes).map_err(|e| anyhow::anyhow!("{e}"));
    }
    let skip_check = matches!(cli.command, Some(Command::Completions { .. }));
    let update_rx = if skip_check {
        None
    } else {
        koushin::spawn_background_check(&UPDATE)
    };
    let result = match cli.command {
        Some(Command::Put { files }) => trash::put(&files),
        Some(Command::List) => list::run(),
        Some(Command::Restore { overwrite }) => restore::run(overwrite),
        Some(Command::Empty { days }) => empty::run(days),
        Some(Command::Rm { pattern }) => remove::run(&pattern),
        Some(Command::Completions { shell }) => {
            let mut cmd = Cli::command();
            generate(shell, &mut cmd, "toss", &mut io::stdout());
            Ok(())
        }
        Some(Command::Update { .. }) => Ok(()),
        None => list::run(),
    };
    koushin::report_if_ready(&UPDATE, update_rx);
    result
}
