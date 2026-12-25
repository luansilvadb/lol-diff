//! Makes the table: what every champion buys against others with no items at all, then rounds in
//! which each one buys against what the round before says the others do, until it stops moving.

use fighters::Sheets;
use gamedata::gear::Gear;

use super::measured::{entries, measured, Entry};
use super::ties::ties;
use super::{lane_name, perks, simple, Build, Typical};
use crate::advise::{question, Question};
use crate::book::Book;
use crate::facts::deadly;
use crate::known::{Match, Seat};
use crate::parallel;

/// Five are enough to settle; the cap is for a patch where they are not.
pub const ROUNDS: usize = 6;
/// With fewer builds than this share starting differently from the round before, it is done.
const SETTLED: f64 = 0.08;
/// What starting differently means: any of this many first purchases.
const START: usize = 3;

/// Line-ups each build is weighed against: two hundred builds, several times over, and none of
/// them has to be exact.
const FEWER: usize = 3;

/// What a champion bought in the round before stands until something is better by more than this
/// share of what it brings. Many builds are worth the same within a few parts in a hundred, and
/// which of them comes first turns with every small thing the others change: without this, nine in
/// ten builds go on changing for ever. Neither of two equals is favoured, only the one there was.
const NOISE: f64 = 0.04;

/// How the work is going.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Progress {
    /// 0 is the one against bare champions.
    pub round: usize,
    /// Builds that start differently from the round before.
    pub changed: usize,
    pub total: usize,
}

/// The round runes and spells are chosen in: by then everyone has items to fight with, and what
/// changes in the items later on hardly touches them.
const PERKS: usize = 1;

/// The question of what a champion buys in a match nobody knows anything of.
fn unknown<'a>(book: &'a Book<'a>, entry: &Entry) -> Option<Question<'a>> {
    let known = Match {
        me: Seat::at(&entry.champion, entry.lane),
        ..Match::default()
    };
    question(book, &known, combat::simulate, FEWER)
}

/// One champion's build, given what everyone bought in the round before.
fn plan(book: &Book, gear: &Gear, entry: &Entry, round: usize) -> Build {
    let Some(asked) = unknown(book, entry) else {
        return Build::default();
    };
    let mut build = Build {
        start: asked.start.into_iter().collect(),
        order: simple::simple(&asked.judge, &asked.cut.kept),
        ..Build::default()
    };
    let before = book.typical.build(&entry.champion, entry.lane);
    if let Some(before) = before.filter(|_| round > 1) {
        if simple::better(&asked.judge, &build.order, &before.order) <= NOISE {
            build.order.clone_from(&before.order);
        }
    }
    if round == PERKS {
        perks::choose(&asked.judge, gear, &mut build);
    } else if let Some(before) = before {
        build.runes.clone_from(&before.runes);
        build.shards.clone_from(&before.shards);
        build.spells.clone_from(&before.spells);
    }
    build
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
    let entries = entries(sheets);
    let mut table = measured(sheets, gear, threads);
    for round in 0..=rounds {
        let book = Book::new(sheets, &table);
        let builds = parallel::map(threads, &entries, |entry| plan(&book, gear, entry, round));
        let mut next = table.clone();
        let mut changed = 0;
        for (entry, build) in entries.iter().zip(builds) {
            let before = table.build(&entry.champion, entry.lane);
            let start = |build: &Build| build.order.iter().take(START).copied().collect::<Vec<_>>();
            changed += usize::from(before.map(start) != Some(start(&build)));
            let lanes = next.builds.entry(entry.champion.clone()).or_default();
            lanes.insert(lane_name(entry.lane).to_string(), build);
        }
        table = next;
        table.deadly = deadly(sheets, &table, threads);
        report(Progress {
            round,
            changed,
            total: entries.len(),
        });
        if round > 0 && (changed as f64) < SETTLED * entries.len() as f64 {
            break;
        }
    }
    table.deadly = deadly(sheets, &table, threads);
    let book = Book::new(sheets, &table);
    let ties = parallel::map(threads, &entries, |entry| {
        let build = book.typical.build(&entry.champion, entry.lane)?;
        let asked = unknown(&book, entry)?;
        Some(ties(&asked.judge, &asked.cut.kept, build, NOISE))
    });
    let mut tied = table.clone();
    for (entry, ties) in entries.iter().zip(ties) {
        let lanes = tied.builds.get_mut(&entry.champion);
        if let Some(build) = lanes.and_then(|lanes| lanes.get_mut(lane_name(entry.lane))) {
            build.ties = ties.unwrap_or_default();
        }
    }
    tied
}
