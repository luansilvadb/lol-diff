//! Pages made better one piece at a time.

use std::collections::BTreeMap;

use super::others;
use super::page::{Loadout, Solo, Trees};
use super::trial::{Trial, Value};

/// The best of `all`: the first in order among equals.
fn best(trial: &Trial, all: impl Iterator<Item = Loadout>) -> Option<Loadout> {
    let valued = all.map(|one| (trial.value(&one).total(), one));
    let found = valued.reduce(|a, b| {
        let first = a.0.total_cmp(&b.0).reverse().then(a.1.cmp(&b.1));
        if first.is_le() {
            a
        } else {
            b
        }
    });
    found.map(|(_, one)| one)
}

/// Changes one thing at a time while that helps. The changes that help in different places are
/// also tried together.
/// With `whole`, shards and spells as well as runes.
pub(super) fn improve(
    trial: &mut Trial,
    (trees, solo): (&Trees, &Solo),
    from: Loadout,
    rounds: usize,
    whole: bool,
) -> Loadout {
    let spells = others(trial.judge.me.lane);
    let spells = whole.then_some(spells.as_slice());
    let mut at = from;
    for _ in 0..rounds {
        let near = trees.near(&at, solo, spells);
        let all: Vec<Loadout> = near.iter().map(|(_, one)| one.clone()).collect();
        trial.learn(&[all.as_slice(), std::slice::from_ref(&at)].concat());
        let now = trial.value(&at).total();
        let mut helps: BTreeMap<usize, (f64, &Loadout)> = BTreeMap::new();
        for (place, one) in &near {
            let value = trial.value(one).total();
            let least = helps.get(place).map_or(now, |(best, _)| *best);
            if value > least {
                helps.insert(*place, (value, one));
            }
        }
        if helps.is_empty() {
            break;
        }
        let mut together = at.clone();
        for (&place, (_, one)) in &helps {
            match place {
                1..=3 => together.runes[place] = one.runes[place],
                4 => together.runes[4..].copy_from_slice(&one.runes[4..]),
                5..=7 => together.shards[place - 5] = one.shards[place - 5],
                _ => together.spells.clone_from(&one.spells),
            }
        }
        trial.learn(std::slice::from_ref(&together));
        let singles = helps.values().map(|(_, one)| (*one).clone());
        let Some(next) = best(trial, singles.chain([together])) else {
            break;
        };
        at = next;
    }
    at
}

/// The best page of each keystone, best first.
pub(super) fn by_keystone(trial: &Trial, all: Vec<Loadout>) -> Vec<Loadout> {
    let mut each: BTreeMap<Option<u32>, Vec<Loadout>> = BTreeMap::new();
    for one in all {
        each.entry(one.keystone()).or_default().push(one);
    }
    let bests = each
        .into_values()
        .filter_map(|all| best(trial, all.into_iter()));
    sorted(trial, bests.collect())
}

pub(super) fn sorted(trial: &Trial, mut all: Vec<Loadout>) -> Vec<Loadout> {
    let value = |one: &Loadout| -> Value { trial.value(one) };
    all.sort_by(|a, b| {
        let by_value = value(b).total().total_cmp(&value(a).total());
        by_value.then(a.cmp(b))
    });
    all
}
