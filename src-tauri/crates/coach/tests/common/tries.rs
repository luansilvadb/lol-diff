//! Matches played by nobody, to say what was tried with a champion and what was not.

use std::collections::BTreeMap;

use advisor::Apart;
use coach::tested::{count, Counted, Tried, ALL};
use coach::{try_advise, try_advise_perks, Answer, Effort, Match, PerkAdvice, Seat, Typical};
use gamedata::gear::Category;

use super::{effort, Draw, World, LANES};

/// Matches of each champion here, and those that had each thing that was tried.
const MATCHES: u32 = 10_000;
pub const OFTEN: u32 = 5_000;

fn of(world: &World, kinds: &[Category]) -> Vec<u32> {
    let items = world.gear.items.iter();
    let ids = items.filter(|item| kinds.contains(&item.category));
    ids.map(|item| item.id).collect()
}

pub fn finished(world: &World) -> Vec<u32> {
    of(world, &[Category::Legendary, Category::Epic])
}

/// Boots but the basic ones and those that no shop sells.
pub fn boots(world: &World) -> Vec<u32> {
    of(world, &[Category::Boots])
}

/// Everything there is, at any place.
pub fn all(world: &World) -> Tried {
    Tried {
        items: finished(world),
        first: finished(world),
        second: finished(world),
        unworn: Vec::new(),
        runes: world.gear.runes.iter().map(|rune| rune.id).collect(),
        spells: world.gear.spells.iter().map(|spell| spell.id).collect(),
        apart: Apart::default(),
    }
}

/// What was tried with one champion, in whatever lane it is played.
pub fn tested(champion: &str, tried: Tried) -> BTreeMap<String, BTreeMap<String, Tried>> {
    let lanes = BTreeMap::from([(ALL.to_string(), tried)]);
    BTreeMap::from([(champion.to_string(), lanes)])
}

/// All of `ids` but `out`.
pub fn but(ids: &[u32], out: &[u32]) -> Vec<u32> {
    let left = ids.iter().filter(|id| !out.contains(id));
    left.copied().collect()
}

fn times(ids: &[u32], often: &dyn Fn(u32) -> u32) -> BTreeMap<u32, u32> {
    ids.iter().map(|&id| (id, often(id))).collect()
}

/// `who` was played in every lane with `tried`, each in `often` of its matches, and somebody else
/// with all there is but `new`.
pub fn played(
    world: &World,
    who: &str,
    tried: &Tried,
    new: &[u32],
    often: &dyn Fn(u32) -> u32,
) -> Typical {
    let (all, boots) = (all(world), boots(world));
    let matches = |tried: &Tried, often: &dyn Fn(u32) -> u32| {
        let items = [&tried.items[..], &but(&boots, &tried.unworn)].concat();
        let places = [&tried.first, &tried.second].map(|ids| times(ids, often));
        let [first, second] = places;
        let [runes, spells] = [&tried.runes, &tried.spells].map(|ids| times(ids, often));
        (MATCHES, times(&items, often), runes, spells, first, second)
    };
    let others = Tried {
        items: but(&all.items, new),
        ..all.clone()
    };
    let lanes = LANES.iter().map(|(_, lane)| format!("{who}|{lane}"));
    let pairs = lanes
        .clone()
        .map(|lane| (lane, together(tried, &boots, often)));
    let counted = lanes.map(|lane| (lane, matches(tried, often)));
    let mut counted: Counted = counted.collect();
    counted.insert("Somebody|TOP".to_string(), matches(&others, &|_| OFTEN));
    Typical {
        tested: Some(count(&counted, &pairs.collect(), &all.items, &boots)),
        ..Typical::default()
    }
}

/// Every two items met in as many matches as chance alone brings them together in, but for those
/// of `tried.apart`, which never did.
fn together(tried: &Tried, boots: &[u32], often: &dyn Fn(u32) -> u32) -> BTreeMap<String, u32> {
    let all = [&tried.items[..], &but(boots, &tried.unworn)].concat();
    let pairs = all.iter().flat_map(|&a| {
        let others = all.iter().filter(move |&&b| a != b);
        others.map(move |&b| (a.min(b), a.max(b)))
    });
    let met = pairs.filter(|pair| !tried.apart.0.contains(pair));
    let met = met.map(|(a, b)| (format!("i{a}+i{b}"), often(a) * often(b) / MATCHES));
    let each = all.iter().map(|&id| (format!("i{id}"), often(id)));
    let matches = [("n".to_string(), MATCHES)];
    met.chain(each).chain(matches).collect()
}

/// Pairs of two items each, whichever way round they come.
pub fn apart(pairs: &[(u32, u32)]) -> Apart {
    let pairs = pairs.iter().map(|&(a, b)| (a.min(b), a.max(b)));
    Apart(pairs.collect())
}

/// Little work, and enough to choose by.
pub fn little() -> Effort {
    let mut effort = effort();
    effort.lineups = 1;
    effort.planner.budget = 200;
    effort
}

pub fn buys(world: &World, table: &Typical, known: &Match) -> Answer {
    try_advise(&world.sheets, table, known, &little()).expect("a sheet")
}

pub fn brings(world: &World, table: &Typical, known: &Match) -> PerkAdvice {
    try_advise_perks(&world.sheets, table, known, &little()).expect("a sheet")
}

/// Whoever comes out in a lane, before a match nobody knows anything of.
pub fn drawn(world: &World, seed: u64, lane: usize) -> (String, Match) {
    let (lane, name) = LANES[lane];
    let all = super::played(world, name, |_| true);
    let who = Draw::new(seed).from(&all).clone();
    let known = Match {
        me: Seat::at(&who, lane),
        ..Match::default()
    };
    (who, known)
}

/// The finished items of an order.
pub fn large(world: &World, order: &[u32]) -> Vec<u32> {
    let finished = finished(world);
    let order = order.iter().filter(|id| finished.contains(id));
    order.copied().collect()
}

pub fn often(_: u32) -> u32 {
    OFTEN
}

fn from(world: &World, item: u32) -> &[u32] {
    let sheet = world.gear.items.iter().find(|sheet| sheet.id == item);
    sheet.map_or(&[], |sheet| &sheet.from)
}

/// The cheap part that `item` begins with.
pub fn part(world: &World, item: u32) -> u32 {
    let parts = std::iter::successors(Some(item), |&id| from(world, id).first().copied());
    parts.last().expect("the item itself")
}

fn uses(world: &World, item: u32, part: u32) -> bool {
    let mut parts = from(world, item).iter();
    parts.any(|&one| one == part || uses(world, one, part))
}

/// All of `ids` that are made of `part`, however deep.
pub fn made(world: &World, ids: &[u32], part: u32) -> Vec<u32> {
    let made = ids.iter().copied().filter(|&id| uses(world, id, part));
    made.collect()
}
