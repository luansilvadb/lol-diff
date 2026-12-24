//! The command line.

use std::ffi::OsString;
use std::path::PathBuf;

use gamedata_publisher::{Error, Result};

pub const USAGE: &str = "Builds, checks and publishes the database of LoL Diff.

gamedata-publisher <command> --site <folder> [options]

  check      look at the sources; build, judge and publish when they changed
  approve    publish the held build (never one that is broken)
  rollback   publish a new release with the files of an older one

  --site <folder>      the published tree, which is also the robot's memory
  --work <folder>      scratch space (check, approve)
  --engine <script>    the engine check script (check, approve)
  --node <program>     what runs it (default: node)
  --builder-id <id>    identifies the builder's code; a new one builds again (check)
  --checker-id <id>    identifies the checks; new ones look again at a held build (check)
  --inputs <folder>    read recorded answers instead of the network (check)
  --record <folder>    keep a copy of every answer read, for --inputs (check)
  --release <number>   the release to go back to (rollback; default: the previous one)
  --help               show this text

Exit code: 0 done, 1 failed, 2 wrong usage, 3 new data held, 4 sources unreachable for too long.";

#[derive(Clone, Copy, PartialEq)]
pub enum Command {
    Check,
    Approve,
    Rollback,
}

pub struct Args {
    pub command: Command,
    pub site: PathBuf,
    pub work: Option<PathBuf>,
    pub engine: Option<PathBuf>,
    pub node: PathBuf,
    pub builder_id: Option<String>,
    pub checker_id: String,
    pub inputs: Option<PathBuf>,
    pub record: Option<PathBuf>,
    pub release: Option<u32>,
}

fn usage(message: impl Into<String>) -> Error {
    Error::Usage(message.into())
}

/// None when the help was asked for.
pub fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Option<Args>> {
    let command = match args.next().as_ref().and_then(|a| a.to_str()) {
        Some("check") => Command::Check,
        Some("approve") => Command::Approve,
        Some("rollback") => Command::Rollback,
        Some("--help" | "-h") => return Ok(None),
        _ => return Err(usage("the command is check, approve or rollback (see --help)")),
    };
    let mut options = std::collections::HashMap::new();
    while let Some(name) = args.next() {
        let name = name.to_string_lossy().into_owned();
        if name == "--help" || name == "-h" {
            return Ok(None);
        }
        const KNOWN: [&str; 9] = [
            "--site", "--work", "--engine", "--node", "--builder-id", "--checker-id", "--inputs", "--record", "--release",
        ];
        if !KNOWN.contains(&name.as_str()) {
            return Err(usage(format!("unknown argument {name} (see --help)")));
        }
        let value = args.next().filter(|value| !value.to_string_lossy().starts_with("--"));
        options.insert(name.clone(), value.ok_or_else(|| usage(format!("{name} needs a value")))?);
    }
    let text = |options: &std::collections::HashMap<String, OsString>, name: &str| {
        options.get(name).map(|value| value.to_string_lossy().into_owned())
    };
    let release = match text(&options, "--release") {
        Some(number) => Some(number.parse().map_err(|_| usage(format!("--release {number} is not a number")))?),
        None => None,
    };
    let path = |name: &str| options.get(name).map(PathBuf::from);
    let args = Args {
        command,
        site: path("--site").ok_or_else(|| usage("--site <folder> is required"))?,
        work: path("--work"),
        engine: path("--engine"),
        node: path("--node").unwrap_or_else(|| "node".into()),
        builder_id: text(&options, "--builder-id"),
        checker_id: text(&options, "--checker-id").unwrap_or_default(),
        inputs: path("--inputs"),
        record: path("--record"),
        release,
    };
    if args.command != Command::Rollback && (args.work.is_none() || args.engine.is_none()) {
        return Err(usage("--work <folder> and --engine <script> are required"));
    }
    if args.command == Command::Check && args.builder_id.is_none() {
        return Err(usage("--builder-id <id> is required"));
    }
    Ok(Some(args))
}
