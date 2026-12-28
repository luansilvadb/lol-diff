//! The table itself.

use std::collections::BTreeMap;

use advisor::{Apart, Lane};
use serde::{Deserialize, Serialize};

use super::choices::Choices;
use super::keys::Keys;
use super::lanes::ByLane;
use super::outset::Outset;
use super::usage::Usage;
use crate::typical::lane_name;

/// The name all the lanes of a champion go by together.
pub const ALL: &str = "ALL";

/// What it takes to call something tried.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Enough {
    /// Matches of the champion in the lane that had it, and how many that is in 100 of them.
    pub matches: u32,
    pub percent: f64,
    /// A lane with fewer matches than this goes by all those of the champion.
    pub lane: u32,
    /// An item in fewer matches than this, of all champions together, is new.
    pub known: u32,
    /// Two things do not go together when they met in less than so many in 100 of the matches that
    /// chance alone would bring them together in, and when chance would leave them so few less than
    /// `chance` times in 100.
    pub together: f64,
    pub chance: f64,
}

impl Default for Enough {
    fn default() -> Self {
        Enough {
            matches: 30,
            percent: 1.0,
            lane: 1500,
            known: 3000,
            together: 25.0,
            chance: 1.0,
        }
    }
}

impl Enough {
    /// Whether so many `times` in `matches` make something tried.
    pub(super) fn often(&self, times: u32, matches: u32) -> bool {
        let share = 100.0 * f64::from(times) >= self.percent * f64::from(matches);
        times >= self.matches && share
    }
}

/// What was tried with a champion in a lane, by id. A list that is empty in `first`, `second`,
/// `unworn` or `apart` refuses nothing: a table older than they are has none.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "Vec<Vec<u32>>", into = "Vec<Vec<u32>>")]
pub struct Tried {
    /// Finished items, whatever their place in the build.
    pub items: Vec<u32>,
    /// Those of them that were the first one of a match, and the second.
    pub first: Vec<u32>,
    pub second: Vec<u32>,
    /// Keystones and the others.
    pub runes: Vec<u32>,
    pub spells: Vec<u32>,
    /// Boots that were not tried. They are fewer than those that were, and a pair that is new to
    /// everyone is none of them.
    pub unworn: Vec<u32>,
    /// Pairs of items, boots among them, that whoever builds one of leaves out the other. None in
    /// `ALL`: of two items that belong to two lanes it would say the same.
    pub apart: Apart,
}

/// Lists of ids before those of `apart`.
const LISTS: usize = 7;

/// As it is written, there being hundreds, each item goes in one list only: those of later places,
/// runes, spells, items tried first and never second, both, second and never first, and boots.
/// Each list after these is an item and all that do not go with it.
impl From<Vec<Vec<u32>>> for Tried {
    fn from(lists: Vec<Vec<u32>>) -> Tried {
        let all = |parts: &[usize]| {
            let parts = parts.iter().filter_map(|&part| lists.get(part));
            let mut all: Vec<u32> = parts.flatten().copied().collect();
            all.sort_unstable();
            all
        };
        let apart = lists
            .iter()
            .skip(LISTS)
            .filter_map(|list| list.split_first());
        let apart = apart.flat_map(|(&one, others)| others.iter().map(move |&other| (one, other)));
        Tried {
            items: all(&[0, 3, 4, 5]),
            first: all(&[3, 4]),
            second: all(&[4, 5]),
            runes: all(&[1]),
            spells: all(&[2]),
            unworn: all(&[6]),
            apart: Apart(apart.collect()),
        }
    }
}

impl From<Tried> for Vec<Vec<u32>> {
    fn from(one: Tried) -> Vec<Vec<u32>> {
        let part = |first: bool, second: bool| -> Vec<u32> {
            let items = one.items.iter().copied();
            let tried = |id: &u32| (one.first.contains(id), one.second.contains(id));
            items.filter(|id| tried(id) == (first, second)).collect()
        };
        let [later, first] = [part(false, false), part(true, false)];
        let [both, second] = [part(true, true), part(false, true)];
        let mut lists = vec![
            later, one.runes, one.spells, first, both, second, one.unworn,
        ];
        for (one, other) in one.apart.0 {
            match lists.get_mut(LISTS..).and_then(<[_]>::last_mut) {
                Some(list) if list.first() == Some(&one) => list.push(other),
                _ => lists.push(vec![one, other]),
            }
        }
        lists
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tested {
    /// Players it was counted from, ten a match.
    pub players: u32,
    pub enough: Enough,
    /// Finished items that hardly anybody had bought yet, with any champion.
    pub new: Vec<u32>,
    pub champions: ByLane<Tried>,
    /// What goes with each keystone and with each ability finished first, by lane and never in
    /// `ALL`. Empty in a table older than they are, which refuses none.
    pub choices: ByLane<Choices>,
    /// The orders of the abilities, by the same names. Empty in a table older than they are, which
    /// refuses none.
    pub skills: ByLane<Keys>,
    /// What to begin a match with, by the same names and as empty in an older one.
    pub outset: ByLane<Outset>,
    /// How often each of these was tried, by the same names. Empty in an older one, which holds
    /// nothing against the rarer of two.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub usage: ByLane<Usage>,
}

fn here<'t, T>(all: &'t ByLane<T>, champion: &str, lane: Lane) -> Option<&'t T> {
    let lanes = all.get(champion)?;
    lanes.get(lane_name(lane)).or_else(|| lanes.get(ALL))
}

impl Tested {
    /// What was tried with a champion here. `None` for one that nobody had played yet.
    pub fn tried(&self, champion: &str, lane: Lane) -> Option<&Tried> {
        here(&self.champions, champion, lane)
    }

    /// What goes with its keystone and with the ability it finishes first.
    pub fn choices(&self, champion: &str, lane: Lane) -> Option<&Choices> {
        here(&self.choices, champion, lane)
    }

    /// The same of the order of its abilities.
    pub fn keys(&self, champion: &str, lane: Lane) -> Option<&Keys> {
        here(&self.skills, champion, lane)
    }

    /// The same of what it begins a match with.
    pub fn outset(&self, champion: &str, lane: Lane) -> Option<&Outset> {
        here(&self.outset, champion, lane)
    }

    /// Whether an item is new to everyone. One that came after the count is in no list at all.
    pub fn is_new(&self, item: u32) -> bool {
        let mut all = self.champions.values().flat_map(BTreeMap::values);
        self.new.contains(&item) || !all.any(|tried| tried.items.contains(&item))
    }
}
