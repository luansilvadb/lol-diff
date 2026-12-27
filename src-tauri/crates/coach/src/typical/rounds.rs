//! One round after another of everyone buying against what the round before says the others do.

use fighters::Sheets;

use super::generate::Progress;
use super::measured::Entry;
use super::perks::loadout;
use super::plan::{bare, differ, plan, styled, NOISE};
use super::ties::ties;
use super::{lane_name, Build, Typical};
use crate::book::Book;
use crate::facts::deadly_by;
use crate::judge::How;
use crate::parallel;
use crate::problem::Problem;
use crate::skills::finished_first;

pub(super) struct Rounds<'a> {
    pub sheets: &'a Sheets,
    pub threads: usize,
    pub how: How,
    pub table: Typical,
    pub round: usize,
}

impl Rounds<'_> {
    /// One more round for `who`. Gives back those whose build changed.
    pub fn go<'e>(&mut self, who: &[&'e Entry], first: bool) -> Result<Vec<&'e Entry>, Problem> {
        let book = Book::new(self.sheets, &self.table);
        let how = &self.how;
        let builds = parallel::map(self.threads, who, |entry| match first {
            true => bare(&book, entry, how),
            false => plan(&book, entry, how),
        });
        let builds = self.how.stop.unless(builds)?;
        let mut next = self.table.clone();
        let mut changed = Vec::new();
        for (entry, build) in who.iter().zip(builds) {
            let before = self.table.own(&entry.champion, entry.lane);
            if before.is_none_or(|before| differ(before, &build)) {
                changed.push(*entry);
            }
            let lanes = next.builds.entry(entry.champion.clone()).or_default();
            lanes.insert(lane_name(entry.lane).to_string(), build);
        }
        self.table = next;
        Ok(changed)
    }

    /// Fights are as deadly as what people hold by now makes them.
    pub fn measure(&mut self) -> Result<(), Problem> {
        let deadly = deadly_by(self.sheets, &self.table, self.threads, &self.how);
        self.table.deadly = self.how.stop.unless(deadly)?;
        Ok(())
    }

    pub fn tell(&mut self, changed: usize, total: usize, report: &mut dyn FnMut(Progress)) {
        report(Progress {
            round: self.round,
            changed,
            total,
        });
        self.round += 1;
    }

    /// Fills in the builds that are as good as those of the table.
    pub fn tie(&mut self, entries: &[Entry]) -> Result<(), Problem> {
        let book = Book::new(self.sheets, &self.table);
        let how = &self.how;
        let found = parallel::map(self.threads, entries, |entry| {
            let build = book.typical.build(&entry.champion, entry.lane)?;
            let first = finished_first(&build.skills);
            let asked = styled(&book, entry, how, &loadout(build), first)?;
            Some(ties(&asked, build, NOISE))
        });
        let found = self.how.stop.unless(found)?;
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
        Ok(())
    }
}
