//! Reads a draft off the table: what each of the others changes for a pick, and what those who
//! have yet to pick may still do to it.

use advisor::Lane;

use super::answers::worst;
use super::apart::{plus, Apart};
use super::note::{Note, Part};
use super::seats::{Draft, Seated};
use super::table::{DraftTable, Scenes};
use crate::known::LANES;

/// The most seconds a minute a pick may bring among usual people, however strong the simulator
/// finds it. In real matches no champion is far better than the others: a great strength is a sheet
/// played better than people play it, and left alone it comes first in every draft whoever the
/// others are. A little more than what nine known picks change together (2.5, one with another).
const STRONGEST: f64 = 3.0;

/// Goes as it is while small, and never past the limit.
fn limited(strength: Scenes) -> Scenes {
    let whole: f64 = strength.iter().sum();
    let kept = STRONGEST * (whole / STRONGEST).tanh();
    // Every scene gives up the same share of it.
    let share = if whole.abs() > f64::EPSILON {
        kept / whole
    } else {
        1.0
    };
    strength.map(|one| one * share)
}

pub(super) struct Reader<'a> {
    table: &'a DraftTable,
    draft: &'a Draft,
    /// Read from the lane the picks asked about are measured in.
    pub apart: Apart<'a>,
    /// That lane is the one of the draft.
    at_home: bool,
    /// With whether they are an ally.
    known: Vec<(bool, String, Seated)>,
}

impl<'a> Reader<'a> {
    pub fn new(table: &'a DraftTable, draft: &'a Draft, lane: Lane) -> Reader<'a> {
        let allies = draft
            .allies(table)
            .into_iter()
            .map(|(id, at)| (true, id, at));
        let enemies = draft
            .enemies(table)
            .into_iter()
            .map(|(id, at)| (false, id, at));
        Reader {
            table,
            draft,
            apart: Apart::new(table, lane),
            at_home: lane == draft.lane,
            known: allies.chain(enemies).collect(),
        }
    }

    /// Somebody out of their lane is as much better or worse than usual as in their own, but
    /// nobody knows how that lane would go.
    fn part(&self, me: usize, (ally, champion, at): &(bool, String, Seated)) -> Part {
        let lane = self.table.picks[at.row].lane();
        let everyone = self.apart.everyone(*ally, me, lane);
        let found = everyone.into_iter().find(|(row, ..)| *row == at.row);
        let mut scenes = found.map_or(Scenes::default(), |(_, _, scenes)| scenes);
        if !self.at_home || lane != at.lane {
            scenes[0] = 0.0;
        }
        Part {
            champion: champion.clone(),
            ally: *ally,
            scenes,
        }
    }

    /// Every seat but mine: whether an ally has it, and its lane.
    fn seats(&self) -> impl Iterator<Item = (bool, Lane)> + '_ {
        let all = [true, false]
            .into_iter()
            .flat_map(|ally| LANES.map(|lane| (ally, lane)));
        all.filter(|&(ally, lane)| !ally || lane != self.draft.lane)
    }

    /// How much of what the others can change is known, 0 to 1, and what the worst answers of
    /// whoever has yet to pick take from the pick.
    fn open(&self, me: usize) -> (f64, f64) {
        let (mut open, mut all, mut answers) = (0.0, 0.0, 0.0);
        for (ally, lane) in self.seats() {
            let everyone = self.apart.everyone(ally, me, lane).into_iter();
            let everyone = everyone.map(|(at, share, scenes)| (at, scenes.iter().sum(), share));
            let everyone: Vec<(usize, f64, f64)> = everyone.collect();
            let spread = everyone
                .iter()
                .map(|(_, seconds, share)| share * seconds * seconds);
            let spread: f64 = spread.sum();
            all += spread;
            let mut known = self.known.iter();
            if known.any(|(side, _, at)| *side == ally && at.lane == lane) {
                continue;
            }
            open += spread;
            if !ally {
                let free = |at: usize| self.draft.is_free(&self.table.picks[at].champion);
                let left = everyone.into_iter().filter(|&(at, ..)| free(at));
                answers += worst(left.map(|(_, seconds, share)| (seconds, share)).collect());
            }
        }
        (if all > 0.0 { 1.0 - open / all } else { 0.0 }, answers)
    }

    /// The first to pick is answered by all five, the last by nobody.
    fn answered(&self) -> f64 {
        let enemies = self.known.iter().filter(|(ally, ..)| !ally).count();
        1.0 - enemies as f64 / LANES.len() as f64
    }

    pub fn notes(&self, wanted: impl Iterator<Item = usize>) -> Vec<Note> {
        let answered = self.answered();
        let usual = self
            .apart
            .picks
            .iter()
            .map(|&(at, share)| share * self.open(at).1);
        let usual: f64 = if answered > 0.0 { usual.sum() } else { 0.0 };
        let note = |me: usize| {
            let strength = limited(self.apart.strength(me));
            let parts: Vec<Part> = self.known.iter().map(|one| self.part(me, one)).collect();
            let scenes = parts
                .iter()
                .fold(strength, |sum, part| plus(sum, 1.0, part.scenes));
            let (certainty, answers) = self.open(me);
            let answers = answered * (answers - usual);
            Note {
                champion: self.table.picks[me].champion.clone(),
                seconds: scenes.iter().sum::<f64>() + answers,
                scenes,
                strength,
                parts,
                answers,
                certainty,
            }
        };
        wanted.map(note).collect()
    }
}
