//! Makes the table: what every champion buys against others with no items at all, then rounds in
//! which each one buys against what the round before says the others do, until it stops moving.
//! With a table to begin from, that one takes the place of the first round.
//!
//! Whoever is unknown in a match is played by one of the cast of the lane, so only what those few
//! do changes what the others are up against: they settle among themselves first, and everyone
//! else after them.

use fighters::Sheets;
use gamedata::gear::Gear;

use super::changes::{changes, still_good, Change};
use super::measured::{entries, measured, Entry};
use super::rounds::Rounds;
use super::{lane_name, Typical};
use crate::book::Book;
use crate::effort::Stop;
use crate::judge::{How, Refusal};
use crate::problem::Problem;
use crate::tested::Tested;

/// Rounds the cast gets at most.
pub const ROUNDS: usize = 6;
/// With fewer builds than this share changing from the round before, it is done.
const SETTLED: f64 = 0.08;
/// Rounds the others get at most: only those who changed go on to the next one, as the rest would
/// be asked the very same thing again.
const OTHERS: usize = 4;

/// How the work is going.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Progress {
    /// 0 is the one against bare champions.
    pub round: usize,
    /// Builds that start differently from the round before, or go with other runes, spells or
    /// abilities.
    pub changed: usize,
    /// Builds they are counted among: those of the cast, and at the end all of them.
    pub total: usize,
}

/// How a table is to be made.
#[derive(Clone, Debug)]
pub struct Making<'a> {
    pub threads: usize,
    /// `ROUNDS`, or fewer for a rougher and faster table.
    pub rounds: usize,
    /// The table to begin from: a build of it stays until another is clearly better.
    pub before: Option<&'a Typical>,
    /// What real players have tried, which is all the builds may be made of.
    pub tested: Option<&'a Tested>,
    pub stop: Stop,
}

/// A new table, and what there is to say of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Made {
    pub table: Typical,
    /// Builds that are not those of the table it began from.
    pub changes: Vec<Change>,
    /// Fights the simulator would not run, each once: faults in the sheets of who is in them.
    pub refused: Vec<Refusal>,
}

/// The table of a patch. `gear` is what `sheets` was made from. The same data gives the same
/// table on any number of threads. `rounds` is `ROUNDS`, or fewer for a rougher and faster one.
pub fn generate(
    sheets: &Sheets,
    gear: &Gear,
    tested: Option<&Tested>,
    threads: usize,
    rounds: usize,
    report: &mut dyn FnMut(Progress),
) -> Typical {
    let making = Making {
        threads,
        rounds,
        before: None,
        tested,
        stop: Stop::default(),
    };
    let made = generate_from(sheets, gear, &making, report);
    made.map(|made| made.table).unwrap_or_default()
}

/// `generate` from the table before, telling what changed. The only problem there can be is having
/// been stopped.
pub fn generate_from(
    sheets: &Sheets,
    gear: &Gear,
    making: &Making,
    report: &mut dyn FnMut(Progress),
) -> Result<Made, Problem> {
    let how = How {
        stop: making.stop.clone(),
        ..How::default()
    };
    let refused = how.refused.clone();
    let all = entries(sheets);
    let mut table = measured(sheets, gear, making.threads);
    table.tested = making.tested.cloned();
    if let Some(before) = making.before {
        let kept = still_good(&Book::new(sheets, &table), before, &all);
        table.builds = kept;
    }
    let mut work = Rounds {
        sheets,
        threads: making.threads,
        how,
        table,
        round: 0,
    };
    settle(&mut work, &all, making.rounds, report)?;
    let nothing = Typical::default();
    Ok(Made {
        changes: changes(making.before.unwrap_or(&nothing), &work.table),
        table: work.table,
        refused: refused.list(),
    })
}

fn settle(
    work: &mut Rounds,
    all: &[Entry],
    rounds: usize,
    report: &mut dyn FnMut(Progress),
) -> Result<(), Problem> {
    let new = |entry: &&Entry| work.table.own(&entry.champion, entry.lane).is_none();
    let new: Vec<&Entry> = all.iter().filter(new).collect();
    let changed = work.go(&new, true)?.len();
    work.measure()?;
    work.tell(changed, all.len(), report);

    let stands = |entry: &&Entry| {
        let cast = work.table.cast.get(lane_name(entry.lane));
        let mut cast = cast.into_iter().flatten();
        cast.any(|extra| extra.champion == entry.champion)
    };
    let (cast, mut others): (Vec<&Entry>, Vec<&Entry>) = all.iter().partition(stands);
    for _ in 0..rounds {
        let changed = work.go(&cast, false)?.len();
        work.measure()?;
        work.tell(changed, cast.len(), report);
        if (changed as f64) < SETTLED * cast.len() as f64 {
            break;
        }
    }
    for _ in 0..rounds.min(OTHERS) {
        others = work.go(&others, false)?;
        work.tell(others.len(), all.len(), report);
        if others.is_empty() {
            break;
        }
    }
    work.measure()?;
    work.tie(all)
}
