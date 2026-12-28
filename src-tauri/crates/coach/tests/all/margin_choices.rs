//! What is taken one at a time has to be further ahead the rarer it is: here the rune page and the
//! spells, and what the other modules of the margin measure it with.
//!
//! Each time one other choice is made the common one: the answer goes to it in a near tie, and stays
//! with the rare one where that one is clearly ahead.

use std::collections::BTreeMap;

use coach::tested::{Outset, Tried, Usage, ALL};
use coach::{Lane, Match, Seat, Typical};

use crate::common::tries::{all, brings, often, played};
use crate::common::{shipped, world, World};

/// In nearly every match of those counted; whatever is not listed is in one in a hundred.
pub(crate) const USUAL: u32 = 990;
pub(crate) const RARE: u32 = 10;

/// `table` where how often each thing was tried with `who` is `usage`.
pub(crate) fn telling(table: &Typical, who: &str, usage: Usage) -> Typical {
    let lanes = BTreeMap::from([(ALL.to_string(), usage)]);
    let mut table = table.clone();
    if let Some(tested) = &mut table.tested {
        tested.usage = BTreeMap::from([(who.to_string(), lanes)]);
    }
    table
}

pub(crate) fn usual(ids: &[u32]) -> BTreeMap<u32, u32> {
    ids.iter().map(|&id| (id, USUAL)).collect()
}

/// `tried` with `who`, among the matches the app comes with: without their casts there is nobody to
/// fight, and every choice is worth the same.
pub(crate) fn table(world: &World, who: &str, tried: &Tried) -> Typical {
    let mut table = shipped();
    table.tested = played(world, who, tried, &[], &often).tested;
    table
}

pub(crate) fn alone(who: &str, lane: Lane) -> Match {
    Match {
        me: Seat::at(who, lane),
        ..Match::default()
    }
}

/// How many times the rare one the fights prefer stayed, and how many it gave way.
#[derive(Default)]
pub(crate) struct Told {
    pub rare: u32,
    pub common: u32,
}

impl Told {
    /// `now` is told with `common` made by nearly everybody: it is that one, or still `free`.
    pub fn check<T: PartialEq + std::fmt::Debug>(&mut self, [free, common, now]: [T; 3]) {
        if now == common {
            self.common += 1;
        } else {
            assert_eq!(
                now, free,
                "neither the common one nor what the fights prefer"
            );
            self.rare += 1;
        }
    }

    pub fn both(&self) {
        let Told { rare, common } = self;
        assert!(
            *common > 0,
            "no near tie went to the common one, {rare} kept"
        );
        assert!(
            *rare > 0,
            "no clear lead beat the common one, {common} given way"
        );
    }
}

#[test]
fn a_keystone_hardly_anybody_brings_has_to_be_far_enough_ahead() {
    let Some(world) = world() else { return };
    let mut told = Told::default();
    // The next best keystone is hardly behind for the two marksmen, and far behind in the top.
    for (who, lane) in [
        ("Jinx", Lane::Bottom),
        ("Vayne", Lane::Bottom),
        ("Teemo", Lane::Top),
        ("Kennen", Lane::Top),
    ] {
        let known = alone(who, lane);
        let table = table(world, who, &all(world));
        let free = brings(world, &table, &known);
        let mine = free.page.runes[0];
        let common = free.second.expect("another keystone").0.runes[0];
        let usage = Usage {
            keystones: usual(&[common]),
            ..Usage::default()
        };
        let now = brings(world, &telling(&table, who, usage), &known);
        told.check([mine, common, now.page.runes[0]]);
        // The keystones unknown and the spells told: the discount runs, with nothing to hold here.
        let usage = Usage {
            spells: usual(&free.page.spells),
            ..Usage::default()
        };
        let silent = brings(world, &telling(&table, who, usage), &known);
        assert_eq!(
            silent.page.runes[0], mine,
            "{who}: nothing is known of them"
        );
    }
    told.both();
}

#[test]
fn spells_hardly_anybody_takes_have_to_be_far_enough_ahead() {
    let Some(world) = world() else { return };
    let mut told = Told::default();
    // Teleport is far ahead of Ignite in the top lane; Barrier and Heal are hardly apart.
    for (who, lane, others) in [
        ("Aatrox", Lane::Top, [12, 14]),
        ("Jinx", Lane::Bottom, [21, 7]),
    ] {
        let known = alone(who, lane);
        let mut tried = all(world);
        tried.spells = vec![4, others[0], others[1]];
        let table = table(world, who, &tried);
        let page = brings(world, &table, &known).page;
        let free = page.spells;
        let other = others.into_iter().find(|id| !free.contains(id));
        let common = vec![4, other.expect("one of the two is left")];
        let usage = Usage {
            spells: usual(&common),
            ..Usage::default()
        };
        let now = brings(world, &telling(&table, who, usage), &known);
        told.check([free.clone(), common, now.page.spells]);
        let usage = Usage {
            keystones: usual(&page.runes[..1]),
            ..Usage::default()
        };
        let silent = brings(world, &telling(&table, who, usage), &known);
        assert_eq!(silent.page.spells, free, "{who}: nothing is known of them");
    }
    told.both();
}

/// `who` was seen to take no shards but these.
fn taking(world: &World, who: &str, shards: &[[u32; 3]]) -> Typical {
    let mut table = table(world, who, &all(world));
    let outset = Outset {
        items: world.gear.items.iter().map(|item| item.id).collect(),
        shards: shards.to_vec(),
    };
    if let Some(tested) = &mut table.tested {
        let lanes = BTreeMap::from([(ALL.to_string(), outset)]);
        tested.outset.insert(who.to_string(), lanes);
    }
    table
}

fn code(shards: [u32; 3]) -> u32 {
    shards.iter().fold(0, |sum, id| 100 * sum + id - 5000)
}

#[test]
fn shards_hardly_anybody_takes_have_to_be_far_enough_ahead() {
    let Some(world) = world() else { return };
    let mut told = Told::default();
    // For Riven, health in the place of health by level is hardly worse, and haste in the place of
    // adaptive force is far worse.
    let usual_one = [5008, 5008, 5001];
    let known = alone("Riven", Lane::Top);
    for other in [[5008, 5008, 5011], [5007, 5008, 5001]] {
        let table = taking(world, "Riven", &[usual_one, other]);
        let page = brings(world, &table, &known).page;
        let free = page.shards;
        let common = if free == usual_one { other } else { usual_one };
        let usage = Usage {
            shards: BTreeMap::from([(code(common), USUAL)]),
            ..Usage::default()
        };
        let now = brings(world, &telling(&table, "Riven", usage), &known);
        told.check([free.clone(), common.to_vec(), now.page.shards]);
        let usage = Usage {
            keystones: usual(&page.runes[..1]),
            ..Usage::default()
        };
        let silent = brings(world, &telling(&table, "Riven", usage), &known);
        assert_eq!(silent.page.shards, free, "nothing is known of them");
    }
    told.both();
}
