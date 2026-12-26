//! Pages made better one piece at a time.

use std::collections::BTreeMap;

use super::others;
use super::page::{put, Loadout, Solo, Trees};
use super::trial::{Known, Trial, Value};

/// Changes in a place that are worth a second look, where a first one was had at all of them.
const HOPEFUL: usize = 3;

/// The changes in each place that were the best ones in a coarser look, and those it did not see.
fn hopeful(near: Vec<(usize, Loadout)>, before: &Known) -> Vec<(usize, Loadout)> {
    let seen = |one: &Loadout| before.get(one).map(Value::total);
    let mut by_place: BTreeMap<usize, Vec<f64>> = BTreeMap::new();
    for (place, one) in &near {
        by_place.entry(*place).or_default().extend(seen(one));
    }
    for values in by_place.values_mut() {
        values.sort_by(|a, b| b.total_cmp(a));
    }
    let least = |place: &usize| by_place.get(place)?.get(HOPEFUL - 1).copied();
    let stays = |(place, one): &(usize, Loadout)| match (seen(one), least(place)) {
        (Some(value), Some(least)) => value >= least,
        _ => true,
    };
    near.into_iter().filter(stays).collect()
}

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
/// `before` is what is known from a coarser look: the changes it liked least are not tried.
/// With `whole`, shards and spells as well as runes.
pub(super) fn improve(
    trial: &mut Trial,
    (trees, solo, before): (&Trees, &Solo, &Known),
    from: Loadout,
    rounds: usize,
    whole: bool,
) -> Loadout {
    let spells = others(trial.judge.me.lane);
    let spells = whole.then_some(spells.as_slice());
    let mut at = from;
    for _ in 0..rounds {
        let near = hopeful(trees.near(&at, solo, spells), before);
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
                1..=3 => put(
                    &mut together.runes,
                    place,
                    one.runes.iter().skip(place).take(1),
                ),
                4 => put(&mut together.runes, 4, one.runes.iter().skip(4)),
                5..=7 => {
                    let place = place - 5;
                    put(
                        &mut together.shards,
                        place,
                        one.shards.iter().skip(place).take(1),
                    );
                }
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
