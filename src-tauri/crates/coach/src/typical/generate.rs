//! Makes the table: what every champion buys against others with no items at all, then rounds in
//! which each one buys against what the round before says the others do, until it stops moving.
//!
//! Whoever is unknown in a match is played by one of the cast of the lane, so only what those few
//! do changes what the others are up against: they settle among themselves first, and everyone
//! else after them.

use std::collections::BTreeSet;

use fighters::Sheets;
use gamedata::gear::Gear;

use super::measured::{entries, measured, Entry};
use super::plan::{bare, differ, plan, unknown, NOISE};
use super::ties::ties;
use super::{lane_name, Build, Typical};
use crate::book::Book;
use crate::facts::deadly;
use crate::parallel;
use crate::perks::Trees;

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

struct Rounds<'a> {
    sheets: &'a Sheets,
    trees: Trees,
    threads: usize,
    table: Typical,
    round: usize,
}

impl Rounds<'_> {
    /// One more round for `who`. Gives back those whose build changed.
    fn go<'e>(&mut self, who: &[&'e Entry], first: bool) -> Vec<&'e Entry> {
        let book = Book::new(self.sheets, &self.table);
        let trees = &self.trees;
        let builds = parallel::map(self.threads, who, |entry| match first {
            true => bare(&book, entry),
            false => plan(&book, trees, entry),
        });
        let mut next = self.table.clone();
        let mut changed = Vec::new();
        for (entry, build) in who.iter().zip(builds) {
            let before = self.table.build(&entry.champion, entry.lane);
            if before.is_none_or(|before| differ(before, &build)) {
                changed.push(*entry);
            }
            let lanes = next.builds.entry(entry.champion.clone()).or_default();
            lanes.insert(lane_name(entry.lane).to_string(), build);
        }
        self.table = next;
        changed
    }

    /// Fights are as deadly as what people hold by now makes them.
    fn measure(&mut self) {
        self.table.deadly = deadly(self.sheets, &self.table, self.threads);
    }

    fn tell(&mut self, changed: usize, total: usize, report: &mut dyn FnMut(Progress)) {
        report(Progress {
            round: self.round,
            changed,
            total,
        });
        self.round += 1;
    }

    /// Fills in the builds that are as good as those of the table.
    fn tie(&mut self, entries: &[Entry]) {
        let book = Book::new(self.sheets, &self.table);
        let found = parallel::map(self.threads, entries, |entry| {
            let build = book.typical.build(&entry.champion, entry.lane)?;
            let asked = unknown(&book, entry)?;
            Some(ties(&asked.judge, &asked.cut.kept, build, NOISE))
        });
        let mut tied = self.table.clone();
        for (entry, ties) in entries.iter().zip(found) {
            let lanes = tied.builds.get_mut(&entry.champion);
            let build: Option<&mut Build> =
                lanes.and_then(|lanes| lanes.get_mut(lane_name(entry.lane)));
            if let Some(build) = build {
                build.ties = ties.unwrap_or_default();
            }
        }
        self.table = tied;
    }
}

/// The table of a patch. `gear` is what `sheets` was made from. The same data gives the same
/// table on any number of threads. `rounds` is `ROUNDS`, or fewer for a rougher and faster one.
pub fn generate(
    sheets: &Sheets,
    gear: &Gear,
    threads: usize,
    rounds: usize,
    report: &mut dyn FnMut(Progress),
) -> Typical {
    let all = entries(sheets);
    let mut work = Rounds {
        sheets,
        trees: Trees::new(sheets),
        threads,
        table: measured(sheets, gear, threads),
        round: 0,
    };
    let everyone: Vec<&Entry> = all.iter().collect();
    let changed = work.go(&everyone, true).len();
    work.measure();
    work.tell(changed, all.len(), report);

    let mut names: BTreeSet<(&str, String)> = BTreeSet::new();
    for (lane, extras) in &work.table.cast.clone() {
        for entry in &all {
            let here = lane_name(entry.lane) == lane.as_str();
            if here && extras.iter().any(|extra| extra.champion == entry.champion) {
                names.insert((lane_name(entry.lane), entry.champion.clone()));
            }
        }
    }
    let (cast, mut others): (Vec<&Entry>, Vec<&Entry>) = everyone
        .into_iter()
        .partition(|entry| names.contains(&(lane_name(entry.lane), entry.champion.clone())));
    for _ in 0..rounds {
        let changed = work.go(&cast, false).len();
        work.measure();
        work.tell(changed, cast.len(), report);
        if (changed as f64) < SETTLED * cast.len() as f64 {
            break;
        }
    }
    for _ in 0..rounds.min(OTHERS) {
        others = work.go(&others, false);
        work.tell(others.len(), all.len(), report);
        if others.is_empty() {
            break;
        }
    }
    work.measure();
    work.tie(&all);
    work.table
}
