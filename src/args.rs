//! clap definitions only.

use clap::{Parser, Subcommand};

/// Give each hat context its own git identity.
///
/// `hat` runs `activate` and `deactivate` and sends the context as JSON on stdin.
#[derive(Debug, Parser)]
#[command(name = "hat-git", version)]
pub struct Args {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Write the context's git config and print the environment change that selects it
    Activate,
    /// Undo activation's side effects. There are none, so this does nothing
    Deactivate,
}
