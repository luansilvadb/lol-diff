//! `gamedata-publisher`: one run from the command line.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::SystemTime;

use gamedata_builder::source::{DirSource, HttpSource, Source};
use gamedata_publisher::{rollback, run, Done, Robot, Site};

const USAGE: &str = "Builds, checks and publishes the database of LoL Diff.

gamedata-publisher --site <folder> --work <folder> [options]

  --site <folder>    the published tree, which is also the robot's memory
  --work <folder>    scratch space; problem.md and news.md are left in it when the owner has to
                     hear of something
  --code <id>        identifies the code: a new one builds again
  --inputs <folder>  read recorded answers instead of the network
  --force yes        build again, and let pass what is only very different from what is published
  --rollback yes     publish the release before the current one again";

fn told(folder: &Path, done: &Done) -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", done.log);
    std::fs::create_dir_all(folder)?;
    for (name, text) in [("problem.md", done.problem.clone().unwrap_or_default()), ("news.md", done.news.join("\n"))] {
        let path = folder.join(name);
        let _ = std::fs::remove_file(&path);
        if !text.is_empty() {
            println!("{text}");
            // Names come from the game's files: as code they are only text.
            std::fs::write(path, format!("```\n{}\n```\n", text.replace('`', "'")))?;
        }
    }
    Ok(())
}

fn start() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let pairs = args.chunks(2).map(|pair| Some((pair.first()?.as_str(), pair.get(1)?.as_str())));
    let options: HashMap<&str, &str> = pairs.collect::<Option<_>>().ok_or(USAGE)?;
    const KNOWN: [&str; 6] = ["--site", "--work", "--code", "--inputs", "--force", "--rollback"];
    if options.keys().any(|name| !KNOWN.contains(name)) {
        return Err(USAGE.into());
    }
    let folder = |name: &str| options.get(name).map(PathBuf::from).ok_or(USAGE);
    let (site, work) = (Site::new(folder("--site")?), folder("--work")?);
    if options.contains_key("--rollback") {
        return told(&work, &rollback(&site, SystemTime::now())?);
    }
    let source: Box<dyn Source> = match options.get("--inputs") {
        Some(folder) => Box::new(DirSource::new(*folder)),
        None => Box::new(HttpSource::new()?),
    };
    let done = run(&Robot {
        site,
        work: work.join("database"),
        source: source.as_ref(),
        code: options.get("--code").copied().unwrap_or_default().into(),
        force: options.contains_key("--force"),
        now: SystemTime::now(),
        // A step quotes what a source gave: on a line of its own it could pass as a command to GitHub.
        progress: &|step| println!("{}", step.replace(char::is_control, " ")),
    })?;
    told(&work, &done)
}

fn main() -> ExitCode {
    match start() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
