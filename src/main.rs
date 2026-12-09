use std::process::ExitCode;

use clap::Parser;
use hat_git::Args;

fn main() -> ExitCode {
    // `hat` reads this tool's stdout as JSON and passes its stderr to the terminal, so every
    // message for a person goes to stderr.
    let args = Args::parse();

    match hat_git::run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("hat-git: {err}");
            for cause in err.chain().skip(1) {
                eprintln!("  caused by: {cause}");
            }
            ExitCode::FAILURE
        }
    }
}
