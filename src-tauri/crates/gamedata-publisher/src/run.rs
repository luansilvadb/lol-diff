//! One run: the real clock, network and engine, and the summary at the end.

use std::io::Write;
use std::path::PathBuf;
use std::time::SystemTime;

use gamedata_publisher::commands::{approve, check, prove, rollback, Ids};
use gamedata_publisher::engine::RustEngine;
use gamedata_publisher::limits::RETRY_PAUSE;
use gamedata_publisher::net::{HttpNetwork, Network, RecordedNetwork, Retrying};
use gamedata_publisher::report::{markdown, text, Report};
use gamedata_publisher::site::Site;
use gamedata_publisher::typical::Coach;
use gamedata_publisher::{Env, Error, Result};

use crate::cli::{self, Args, Command};

// Where GitHub Actions takes the summary of a job from.
fn summarize(report: &Report) -> Result<()> {
    println!("{}", text(report));
    let Some(path) = std::env::var_os("GITHUB_STEP_SUMMARY").map(PathBuf::from) else { return Ok(()) };
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(&path).map_err(Error::io(&path))?;
    file.write_all(markdown(report).as_bytes()).map_err(Error::io(&path))
}

fn execute(args: Args) -> Result<u8> {
    if args.command == Command::Prove {
        println!("{}", prove(&args.asked)?);
        return Ok(0);
    }
    let network: Box<dyn Network> = match &args.inputs {
        Some(folder) => Box::new(RecordedNetwork::new(folder)),
        None => Box::new(Retrying::new(HttpNetwork::new(args.record.as_deref())?, RETRY_PAUSE)),
    };
    let env = Env {
        site: Site::new(args.site),
        work: args.work.unwrap_or_default(),
        network: network.as_ref(),
        engine: &RustEngine,
        table: &Coach,
        now: SystemTime::now(),
        // A step quotes the version a source gave: on a line of its own it could pass as a
        // command to GitHub Actions.
        progress: &|step| println!("{}", step.replace(char::is_control, " ")),
    };
    let report = match args.command {
        Command::Check => {
            let builder = args.builder_id.unwrap_or_default();
            let ids = Ids { table: args.table_id.unwrap_or_else(|| builder.clone()), builder, checker: args.checker_id };
            check(&env, &ids)?
        }
        Command::Approve => approve(&env)?,
        Command::Rollback => rollback(&env, args.release)?,
        Command::Prove => return Err(Error::Usage("prove takes no site".into())),
    };
    summarize(&report)?;
    Ok(report.exit_code())
}

/// The exit code of the run.
pub fn run() -> Result<u8> {
    match cli::parse(std::env::args_os().skip(1))? {
        Some(args) => execute(args),
        None => {
            println!("{}", cli::USAGE);
            Ok(0)
        }
    }
}
