//! `gamedata-builder`: wiring of the command line to the library.

mod cli;

use std::process::ExitCode;

use gamedata_builder::database::{build_database, Options};
use gamedata_builder::source::{DirSource, HttpSource, Recording, Source};
use gamedata_builder::{draft, js, output, typical, Result};

#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn run() -> Result<()> {
    let Some(args) = cli::parse(std::env::args_os().skip(1))? else {
        println!("{}", cli::USAGE);
        return Ok(());
    };
    let mut source: Box<dyn Source> = match &args.inputs {
        Some(folder) => Box::new(DirSource::new(folder)),
        None => Box::new(HttpSource::new()?),
    };
    if let Some(folder) = &args.record {
        source = Box::new(Recording::new(source, folder));
    }
    let progress = |step: &str| println!("{step}");
    let make = |files: &typical::Sources| typical::make(files, typical::threads(), &progress);
    let pairs = |files: &typical::Sources, usual: &[u8]| draft::make(files, usual, typical::threads());
    let options = Options { out: &args.out, icons: args.icons, typical: &make, draft: &pairs };
    let report = build_database(source.as_ref(), &options, &progress)?;
    if let Some(file) = &args.icon_list {
        output::write_file(file, js::stringify(&report.icon_files)?.as_bytes())?;
    }
    let meta = &report.meta;
    let failed = report.failures.len();
    println!("Database ready: patch {}, {} champions, {} items, {failed} failed downloads.", meta.version, meta.champions, meta.items);
    for failure in &report.failures {
        println!("  {failure}");
    }
    for warning in &report.warnings {
        println!("  warning: {warning}");
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
