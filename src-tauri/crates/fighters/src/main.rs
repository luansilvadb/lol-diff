//! Development commands: what a fighter turned out to be, how a duel goes, and the sweeps that
//! look for sheets and translations gone wrong.

mod cli;

use std::process::ExitCode;

const USAGE: &str = "fighters show <champion> <level> [items...]
fighters duel <champion> <level> [items...] vs <champion> <level> [items...]
fighters left-out [champions | items]
fighters order
fighters sweep
An item is its name or number, with =units for what grows. Files are read from the workspace.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match args.as_slice() {
        ["show", who @ ..] => cli::show(who),
        ["duel", both @ ..] => cli::duel(both),
        ["left-out", which @ ..] => cli::left_out(which),
        ["order"] => cli::order(),
        ["sweep"] => cli::sweep(),
        _ => Err(USAGE.into()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}
