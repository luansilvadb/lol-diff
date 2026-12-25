//! Where the simulator goes wrong: for every item, champion and class, how the fights in which
//! only one side has it end, against how the simulator says they do.
//!
//! Gold, levels and numbers are taken out of both first, for each size of fight apart: whoever
//! holds a finished item is richer, and wins for that too. What is left is what having it did, and
//! what the simulator thinks it did.

use std::collections::BTreeMap;

use serde::Serialize;

use super::against::{against, Sample};
use super::beyond::beyond;
use super::bout::{Bout, Held};
use super::models::Judged;
use super::score::{mean, Score};
use crate::known::LANES;
use crate::parallel;

/// One thing that some have and others do not.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Thing {
    Item(u32),
    Champion(String),
    Class(String),
}

/// How the fights went for the only side that had it, in parts of 1 over what gold, levels and
/// numbers say.
#[derive(Clone, Debug, Serialize)]
pub struct Place {
    pub thing: Thing,
    pub real: Score,
    pub simulated: Score,
    /// Real less simulated: far below 0, the simulator makes too much of it.
    pub off: Score,
    /// The same over what others in the same lane, with as many finished things, are off by:
    /// supports buy other items than marksmen, and lose other fights.
    pub in_lane: Option<Score>,
    /// The same over the same champion with as many finished things but not this one: what is left
    /// is the item's own. Champions and classes have none.
    pub in_hand: Option<Score>,
}

/// Somebody in a fight, and what it came to for their side.
struct Seen<'a> {
    game: u32,
    who: &'a Held,
    lane: usize,
    /// Real and simulated.
    ended: [f64; 2],
    /// What the other side has too, which tells nothing.
    shared: Vec<Thing>,
}

impl Seen<'_> {
    fn off(&self) -> f64 {
        self.ended[0] - self.ended[1]
    }
}

/// Finished things held, as far as it is worth telling them apart.
fn holds(one: &Held) -> usize {
    one.items.len().min(5)
}

fn things(one: &Held, classes: &dyn Fn(&str) -> Vec<String>) -> Vec<Thing> {
    let items = one.items.iter().map(|&id| Thing::Item(id));
    let classes = classes(&one.champion).into_iter().map(Thing::Class);
    items
        .chain(classes)
        .chain([Thing::Champion(one.champion.clone())])
        .collect()
}

/// Everything one side alone had in at least `least` fights, what the simulator makes most too much
/// of first. `classes` tells the classes of a champion.
pub fn places(
    bouts: &[Bout],
    said: &[Judged],
    classes: &dyn Fn(&str) -> Vec<String>,
    least: usize,
    threads: usize,
) -> Vec<Place> {
    let mut all: Vec<Seen> = Vec::new();
    let mut of: BTreeMap<Thing, Vec<usize>> = BTreeMap::new();
    for (bout, beyond) in bouts.iter().zip(beyond(bouts, said)) {
        let side = |side: usize| -> Vec<Thing> {
            let there = bout.people[side].iter();
            there.flat_map(|one| things(one, classes)).collect()
        };
        let had = [side(0), side(1)];
        for side in 0..2 {
            let mut told: Vec<Thing> = Vec::new();
            for who in &bout.people[side] {
                let (own, shared): (Vec<Thing>, Vec<Thing>) = things(who, classes)
                    .into_iter()
                    .partition(|thing| !had[1 - side].contains(thing));
                // Two of a kind on one side are one fight all the same.
                for thing in own
                    .into_iter()
                    .filter(|thing| !told.contains(thing))
                    .collect::<Vec<_>>()
                {
                    of.entry(thing.clone()).or_default().push(all.len());
                    told.push(thing);
                }
                all.push(Seen {
                    game: bout.game,
                    who,
                    lane: LANES
                        .iter()
                        .position(|&l| l == who.lane)
                        .unwrap_or_default(),
                    ended: beyond.map(|value| if side == 0 { value } else { -value }),
                    shared,
                });
            }
        }
    }
    let mut champions: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    let mut lanes: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (at, one) in all.iter().enumerate() {
        champions.entry(&one.who.champion).or_default().push(at);
        lanes.entry(one.lane).or_default().push(at);
    }
    let told: Vec<(Thing, Vec<usize>)> = of
        .into_iter()
        .filter(|(_, seen)| seen.len() >= least)
        .collect();
    let one = |(thing, seen): &(Thing, Vec<usize>)| {
        let over = |figure: &dyn Fn(&Seen) -> f64| {
            mean(seen.iter().map(|&at| (all[at].game, figure(&all[at]))))
        };
        let item = matches!(thing, Thing::Item(_));
        let has = |at: usize| seen.binary_search(&at).is_ok();
        // Whoever holds it while the other side does too is neither with nor without.
        let counts = |at: &usize| has(*at) || !all[*at].shared.contains(thing);
        let in_lane: Vec<Sample<(usize, usize)>> = lanes
            .values()
            .flatten()
            .copied()
            .filter(counts)
            .map(|at| Sample {
                game: all[at].game,
                key: (all[at].lane, if item { holds(all[at].who) } else { 0 }),
                figure: all[at].off(),
                has: has(at),
            })
            .collect();
        let holders: std::collections::BTreeSet<&str> = seen
            .iter()
            .map(|&at| all[at].who.champion.as_str())
            .collect();
        let in_hand: Vec<Sample<(&str, usize, usize)>> = holders
            .iter()
            .filter_map(|champion| champions.get(champion))
            .flatten()
            .copied()
            .filter(counts)
            .map(|at| Sample {
                game: all[at].game,
                key: (
                    all[at].who.champion.as_str(),
                    all[at].lane,
                    holds(all[at].who),
                ),
                figure: all[at].off(),
                has: has(at),
            })
            .collect();
        Place {
            real: over(&|one| one.ended[0]),
            simulated: over(&|one| one.ended[1]),
            off: over(&|one| one.off()),
            in_lane: against(&in_lane),
            in_hand: if item { against(&in_hand) } else { None },
            thing: thing.clone(),
        }
    };
    let mut out: Vec<Place> = parallel::map(threads, &told, one);
    let place = |one: &Place| one.in_lane.unwrap_or(one.off).mean;
    out.sort_by(|a, b| place(a).total_cmp(&place(b)));
    out
}
