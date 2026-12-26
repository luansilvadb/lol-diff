//! `coach matches`: does the bag the engine likes best win more matches?

mod report;
mod show;

use std::path::Path;
use std::time::Instant;

use advisor::Catalog;
use coach::matches::{bags, fold, games, moments, Bag, Game};

use super::load::{data, root, typical, write};
use super::options::{options, Options};
use report::Report;

/// Matches looked at when nobody says how many: about a minute of fights.
const MATCHES: usize = 3000;
const THREADS: usize = 6;
/// The minutes the bags of public matches are kept at.
const MINUTES: [f64; 3] = [14.0, 20.0, 26.0];

pub fn run(args: &[String]) -> Result<(), String> {
    let folders = args.iter().take_while(|arg| !arg.starts_with("--"));
    let folders: Vec<&Path> = folders.map(Path::new).collect();
    let usual = Options {
        threads: THREADS,
        ..Options::of(Some(MATCHES))
    };
    let asked = options(args.get(folders.len()..).unwrap_or(&[]), usual, &[])?;
    let data = data()?;
    let typical = typical(&data)?;
    let begun = Instant::now();
    let (all, read) = games(&folders, asked.threads)?;
    let halves = fold(all.len(), asked.matches, asked.seed);
    let taken = (0..).zip(&all);
    let taken: Vec<(u32, &Game)> = taken
        .filter(|(at, _)| halves.fit.contains(at) || halves.hidden.contains(at))
        .collect();
    let sheets = &data.sheets;
    let items: Vec<_> = sheets.items().cloned().collect();
    let catalog = Catalog::new(&items);
    let found = moments(
        (sheets, &typical),
        &taken,
        &MINUTES,
        asked.threads,
        &|moment| bags(sheets, &catalog, moment),
    );
    let refused = found.iter().filter(|one| one.is_err()).count();
    let found: Vec<Bag> = found.into_iter().flatten().flatten().collect();
    println!(
        "{} matches read, {} of them twice, {} broken; {} looked at, {} bags, {refused} moments refused",
        read.games,
        read.repeated,
        read.broken,
        taken.len(),
        found.len()
    );
    let half = |hidden: bool| -> Vec<&Bag> {
        let of = |bag: &&Bag| halves.hidden.contains(&bag.game) == hidden;
        found.iter().filter(of).collect()
    };
    let report = Report::of(
        read,
        taken.len(),
        refused,
        [&half(false), &half(true)],
        &MINUTES,
    );
    show::report(&report);
    write(&root().join("target/auditoria/partidas.json"), &report)?;
    println!("{:.1} s", begun.elapsed().as_secs_f64());
    Ok(())
}
