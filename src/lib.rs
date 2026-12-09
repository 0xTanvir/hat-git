//! `hat-git` gives each hat context its own git identity.
//!
//! It never edits `~/.gitconfig`. `activate` writes a git config file into the context's state
//! directory and asks `hat` to point `GIT_CONFIG_GLOBAL` at it.

use std::io::{self, IsTerminal, Write};

use anyhow::{Context as _, Result, bail};

pub use crate::args::Args;
use crate::args::Command;
use crate::contract::Input;

mod activate;
pub mod args;
pub mod contract;
pub mod gitconfig;
pub mod settings;

/// Runs one `hat-git` invocation.
pub fn run(args: &Args) -> Result<()> {
    match args.command {
        Command::Activate => {
            let output = activate::run(read_input()?)?;
            let mut stdout = io::stdout().lock();
            serde_json::to_writer(&mut stdout, &output)?;
            writeln!(stdout)?;
            Ok(())
        }
        // Activation only writes a file that other shells in the same context may be using, so
        // there is nothing to undo and no reason to read the input.
        Command::Deactivate => Ok(()),
    }
}

fn read_input() -> Result<Input> {
    let stdin = io::stdin();
    if stdin.is_terminal() {
        bail!(
            "expected the context as JSON on stdin; `hat` sends it, and the README shows how to do it by hand"
        );
    }

    let input: Input =
        serde_json::from_reader(stdin.lock()).context("the input on stdin is not valid")?;
    if input.version != contract::VERSION {
        bail!(
            "the input has contract version {}; this hat-git understands version {}",
            input.version,
            contract::VERSION
        );
    }
    Ok(input)
}
