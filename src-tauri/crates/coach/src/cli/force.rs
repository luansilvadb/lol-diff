//! `coach force`: how strong each champion is by the engine alone, and whether real matches agree.

use std::path::{Path, PathBuf};
use std::time::Instant;

use coach::draft::measure::Played;
use coach::force::{check, proven, real, Arena, Force, Interval, Measure, Real, Verdict};

use super::drafts::matches;
use super::load::{damage_types, data, read, root, threads, typical, write};
use super::options::{options, Options};

/// What a fight is counted by, chosen before the hidden matches were looked at.
const KEPT: Measure = Measure::Won;
/// Enough to tell a champion from the usual one by a fight or two in 100.
const MATCHES: usize = 200;
/// Only the matches the measure may be chosen by: the list stays as it is.
const OPEN: &str = "--open";

/// The same fights by every measure, for the choice.
fn all_measures() -> PathBuf {
    root().join("target/auditoria/forca.json")
}

/// The list kept with the code, or the one `LOLDIFF_FORCE` names.
fn kept() -> PathBuf {
    let named = std::env::var_os("LOLDIFF_FORCE").map(PathBuf::from);
    named.unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("data/force.json"))
}

fn usual(matches: usize) -> Options {
    Options {
        threads: threads(4),
        ..Options::of(Some(matches))
    }
}

fn make(output: &str, args: &[String]) -> Result<(), String> {
    let options = options(args, usual(MATCHES), &[])?;
    let data = data()?;
    let typical = typical(&data)?;
    let begun = Instant::now();
    let arena = Arena::new(&data.sheets, &typical, options.threads)?;
    let drawn = arena.drawn(options.matches.unwrap_or(MATCHES), options.seed);
    let tally = arena.count(&drawn)?;
    let force = tally.told(KEPT);
    write(Path::new(output), &force)?;
    let every = Measure::ALL.map(|measure| (measure.name(), tally.told(measure)));
    write(&all_measures(), &every)?;
    for (lane, of) in &force.lanes {
        let mut all: Vec<_> = of.champions.iter().collect();
        all.sort_by(|a, b| b.1.mean.total_cmp(&a.1.mean));
        let told = all.iter().take(5);
        let told: Vec<String> = told
            .map(|(id, own)| format!("{id} {:+.1} ±{:.1}", own.mean, own.margin))
            .collect();
        println!("{lane}: {}", told.join(", "));
    }
    let seconds = begun.elapsed().as_secs_f64();
    println!(
        "{} fights in {seconds:.0} s, {} threads",
        force.fights, options.threads
    );
    println!("no lane is proven until `coach force --check <matches>`");
    Ok(())
}

fn told(one: Interval) -> String {
    format!("{:+.2} ({:+.2} to {:+.2})", one.worth, one.low, one.high)
}

fn show<'v>(found: impl IntoIterator<Item = (&'v String, &'v Verdict)>) {
    println!("| lane | champions | reliable | correlation | top quarter won | bottom quarter won | proven |");
    println!("|---|---|---|---|---|---|---|");
    for (lane, one) in found {
        let [together, top, bottom] = [one.together, one.top, one.bottom].map(told);
        let (known, champions, proven) = (one.reliable, one.champions, one.proven());
        println!(
            "| {lane} | {champions} | {known:.2} | {together} | {top} | {bottom} | {proven} |"
        );
    }
}

fn half(played: &[Played], draw: u64, hidden: bool) -> Result<Real, String> {
    let types = damage_types()?;
    let these = played.iter().filter(|one| one.is_hidden(draw) == hidden);
    let these: Vec<&Played> = these.collect();
    println!("{} matches", these.len());
    Ok(real(&these, &|id| types.get(id).copied()))
}

/// What each measure would say of the matches it may be chosen by.
fn open(played: &[Played], draw: u64) -> Result<(), String> {
    let every: Vec<(String, Force)> = read(&all_measures())?;
    let won = half(played, draw, false)?;
    for (name, force) in &every {
        println!("\n{name}");
        show(&check(force, &won));
    }
    write(
        &root().join("target/auditoria/forca-real-aberta.json"),
        &won,
    )
}

fn judge(file: &str, args: &[String]) -> Result<(), String> {
    let options = options(args, usual(0), &[OPEN])?;
    let played = matches(file)?;
    if options.has(OPEN) {
        return open(&played, options.seed);
    }
    let force: Force = read(&kept())?;
    let won = half(&played, options.seed, true)?;
    let found = check(&force, &won);
    show(&found);
    write(
        &root().join("target/auditoria/forca-real-escondida.json"),
        &won,
    )?;
    write(&kept(), &proven(force, &found))
}

pub fn run(first: &str, rest: &[String]) -> Result<(), String> {
    match (first, rest) {
        ("--check", [file, rest @ ..]) => judge(file, rest),
        ("--check", []) => Err("--check needs a file of matches".to_string()),
        _ => make(first, rest),
    }
}
