//! clap definitions only.

use clap::{Parser, Subcommand};

/// Give each hat its own git identity.
///
/// `hat` runs `activate` and `deactivate` and sends the hat as JSON on stdin. `describe`
/// tells `hat tool` and `hat doctor` which keys `[tools.git]` takes.
#[derive(Debug, Parser)]
#[command(name = "hat-git", version)]
pub struct Args {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Write the hat's git config and print the environment change that selects it
    Activate,
    /// Undo activation's side effects. There are none, so this does nothing
    Deactivate,
    /// Print the settings [tools.git] takes, as JSON
    Describe,
}
