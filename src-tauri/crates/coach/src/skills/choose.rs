//! The order worth most over the fights of each level: everything the ranks change is asked once,
//! and orders are sums of those answers.

use std::collections::{BTreeMap, BTreeSet};

use advisor::{worth_of, Situation};

use super::ask::{levels, walk, Answers};
use super::orders::Course;
use super::rules::{Ranks, KEYS};
use crate::judge::MatchJudge;
use crate::tested::Allowed;

/// A plain order, one key after the other, is what a person can keep in mind: one that goes back
/// and forth is only told when it brings more than this, the price of a potion.
const PLAIN: f64 = worth_of(50.0);

/// An order from here on, by places in `KEYS`, and what it is worth.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Ordered {
    pub keys: Vec<usize>,
    pub value: f64,
    /// What it has to be ahead by for how rare the two abilities it finishes are.
    pub doubt: f64,
}

impl Ordered {
    /// What it is chosen by.
    pub fn score(&self) -> f64 {
        self.value - self.doubt
    }
}

pub(crate) fn letters(keys: &[usize]) -> String {
    keys.iter().filter_map(|&key| KEYS.get(key)).collect()
}

pub(crate) struct Weighed {
    pub best: Ordered,
    /// The best plain order that takes another key to its last rank first.
    pub other: Option<Ordered>,
    /// What the worst plain order is worth, tried or not: how much there is to choose does not
    /// depend on what people do.
    pub worst: f64,
    /// Questions asked.
    pub calls: usize,
    /// Every plain order that may be told.
    plain: Vec<Ordered>,
}

impl Weighed {
    /// What a plain order is chosen by.
    pub fn of(&self, order: &str) -> Option<f64> {
        let mut all = self.plain.iter();
        all.find(|one| letters(&one.keys) == order)
            .map(Ordered::score)
    }
}

/// The best of all legal orders, worked out from the last point back.
fn best_of_all(course: &Course, states: &[BTreeSet<Ranks>], answers: &Answers) -> Ordered {
    let mut later: BTreeMap<Ranks, Ordered> = BTreeMap::new();
    let start = BTreeSet::from([course.from]);
    let befores = std::iter::once(&start).chain(states);
    let steps: Vec<(usize, &BTreeSet<Ranks>)> = befores.take(states.len()).enumerate().collect();
    for (at, before) in steps.into_iter().rev() {
        let level = course.level(at);
        // Points spent together count once, when the last of them is.
        let counts = course.levels.get(at + 1) != Some(&level);
        let mut now = BTreeMap::new();
        for &ranks in before {
            let mut best: Option<Ordered> = None;
            for key in course.open(ranks, at) {
                let next = course.after(ranks, at, key);
                let rest = later.get(&next).cloned().unwrap_or_default();
                let own = if counts { answers.of(level, next) } else { 0.0 };
                let value = own + rest.value;
                if best.as_ref().is_none_or(|best| value > best.value) {
                    let keys = [&[key], rest.keys.as_slice()].concat();
                    best = Some(Ordered {
                        keys,
                        value,
                        doubt: 0.0,
                    });
                }
            }
            now.insert(ranks, best.unwrap_or_default());
        }
        later = now;
    }
    later.remove(&course.from).unwrap_or_default()
}

/// `every`: whether all legal orders are looked at, or only the plain ones. Where it is known what
/// real players have tried, that is all there is to choose from, and it is always plain. `items` are
/// what the first ability has to go with, besides the keystone.
pub(crate) fn choose(
    judge: &MatchJudge,
    course: &Course,
    situation: &Situation,
    items: &[u32],
    (every, threads): (bool, usize),
) -> Weighed {
    let spans = levels(judge, situation);
    let plain = course.plain();
    let mut wanted: BTreeSet<(u8, Ranks)> = BTreeSet::new();
    for keys in &plain {
        wanted.extend(walk(course, keys));
    }
    let allowed = Allowed::to_me(judge);
    let tried = allowed
        .keys()
        .and_then(|keys| course.tried(keys, &plain))
        .map(|tried| course.going(tried.into_iter().collect(), &allowed, items));
    let states = if every && tried.is_none() {
        course.states()
    } else {
        None
    };
    for (at, all) in states.iter().flatten().enumerate() {
        wanted.extend(all.iter().map(|&ranks| (course.level(at), ranks)));
    }
    let lived: BTreeSet<u8> = spans.iter().map(|(level, _)| *level).collect();
    wanted.retain(|(level, _)| lived.contains(level));
    let answers = Answers::ask(judge, &spans, wanted, threads);
    let mut valued: Vec<Ordered> = plain
        .into_iter()
        .map(|keys| Ordered {
            value: answers.sum(course, &keys),
            keys,
            doubt: 0.0,
        })
        .collect();
    // A stable sort: equal ones stay in the order of their keys.
    valued.sort_by(|a, b| b.value.total_cmp(&a.value));
    let worst = valued.last().map_or(0.0, |last| last.value);
    if let Some(tried) = tried {
        valued.retain(|one| tried.contains(&one.keys));
        for one in &mut valued {
            let pair = course.first_two(&one.keys);
            one.doubt = pair.map_or(0.0, |pair| allowed.abilities_cost(pair));
        }
        valued.sort_by(|a, b| b.score().total_cmp(&a.score()));
    }
    let mut best = valued.first().cloned().unwrap_or_default();
    let mixed = states.map(|states| best_of_all(course, &states, &answers));
    if let Some(mixed) = mixed.filter(|mixed| mixed.value > best.value + PLAIN) {
        best = mixed;
    }
    let first_full = |keys: &[usize]| course.filled(keys).first().copied();
    let full = first_full(&best.keys);
    let other = valued
        .iter()
        .find(|one| first_full(&one.keys) != full)
        .filter(|_| !best.keys.is_empty())
        .cloned();
    Weighed {
        best,
        other,
        worst,
        calls: answers.calls,
        plain: valued,
    }
}
