//! `gamedata-publisher`: wiring of the command line to the library.

mod cli;
mod run;

use std::process::ExitCode;

#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    match run::run() {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(if matches!(e, gamedata_publisher::Error::Usage(_)) { 2 } else { 1 })
        }
    }
}
