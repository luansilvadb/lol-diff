//! `coach fights`: does the simulator know who comes out ahead of a real fight?

mod channels;
mod map;
mod show;

use std::path::Path;
use std::time::Instant;

use coach::clashes::{bouts, deal, groups, models, places, Reading, There};
use combat::Tuning;

use super::load::{data, root, typical, write};
use super::names::Names;
use super::options::{options, Options};

pub use show::{table, told};

/// Fights in which only one side had something, before anything is said of it.
const LEAST: usize = 300;

/// Matches looked at by `--channels`, unless told otherwise: every fight is fought fifteen times.
const SAMPLE: usize = 1500;

/// All of them unless told otherwise: it takes seconds.
pub fn run(folder: &str, args: &[String]) -> Result<(), String> {
    let by_channel = args.iter().any(|arg| arg == "--channels");
    let usual = Options::of(by_channel.then_some(SAMPLE));
    let asked = options(args, usual, &["--near", "--where", "--channels"])?;
    let near = asked.has("--near");
    let data = data()?;
    let typical = typical(&data)?;
    let begun = Instant::now();
    let [taken, _] = deal(Path::new(folder), asked.matches, asked.seed, asked.threads)?;
    let reading = Reading {
        folder: Path::new(folder),
        there: if near { There::Near } else { There::Fought },
        takes: &|game| taken.contains(&game),
        threads: asked.threads,
    };
    if by_channel {
        channels::run((&data.sheets, &typical), &reading, taken.len())?;
        eprintln!("{:.1} s", begun.elapsed().as_secs_f64());
        return Ok(());
    }
    let (bouts, read) = bouts((&data.sheets, &typical), &reading, &Tuning::default())?;
    told(&read, bouts.len(), taken.len());
    let said = models(&bouts);
    let found = groups(&bouts, &said);
    table(&found);
    show::surprise(&found);
    show::falls(&found);
    show::calibrated(&bouts, &said);
    let folder = root().join("target/auditoria");
    let name = if near { "lutas-perto" } else { "lutas" };
    write(&folder.join(format!("{name}.json")), &found)?;
    if asked.has("--where") {
        let names = Names::new(&data.sheets)?;
        let class = |id: &str| -> Vec<String> {
            let sheet = data.sheets.champions().find(|sheet| sheet.id == id);
            // The first is what the champion is; the second, what it can also be.
            sheet
                .and_then(|sheet| sheet.tags.first().cloned())
                .into_iter()
                .collect()
        };
        let all = places(&bouts, &said, &class, LEAST, asked.threads);
        map::show(&all, &names);
        write(&folder.join(format!("{name}-mapa.json")), &all)?;
    }
    eprintln!("{:.1} s", begun.elapsed().as_secs_f64());
    Ok(())
}
