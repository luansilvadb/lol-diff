//! Optional data the published records had and the new ones lack. A source that arrives empty, or
//! with a field renamed, reads without error, and the database built from it looks sound.

use std::collections::HashMap;
use std::hash::Hash;

use gamedata::cdn::codes;
use gamedata::{Champion, Item};

use super::{Database, Reasons};
use crate::limits::MAX_COVERAGE_LOST;

/// Records named per kind of data; the others are only counted.
const NAMED: usize = 3;

/// A kind of optional data and whether a record carries it.
type Kind<T> = (&'static str, fn(&T) -> bool);

// Without a source for them, the archetypes are the tags in capitals.
fn own_archetypes(champion: &Champion) -> bool {
    let mirror = champion.tags.iter().map(|tag| tag.to_uppercase());
    !champion.archetypes.is_empty() && !champion.archetypes.iter().cloned().eq(mirror)
}

// A field renamed at the source reads as zeros: those lack the data as much as nothing does.
fn scaling(champion: &Champion) -> bool {
    champion.scaling.as_ref().is_some_and(|s| {
        let counts = [s.attack, s.on_hit, s.attack_speed, s.crit, s.crit_chance];
        s.ap > 0.0 || s.ad > 0.0 || counts.iter().any(|&count| count > 0)
    })
}

const CHAMPIONS: [Kind<Champion>; 4] = [
    ("positionRates", |c| c.position_rates.iter().flat_map(|rates| rates.values()).any(|&rate| rate > 0.0)),
    ("scaling", scaling),
    ("secondary positions", |c| c.positions.len() > 1),
    ("archetypes", own_archetypes),
];

const ITEMS: [Kind<Item>; 2] = [
    ("effects", |item| item.effects.as_ref().is_some_and(|effects| !effects.is_empty())),
    ("effect values", |item| item.features.values.as_ref().is_some_and(|values| !values.is_empty())),
];

// Only records on both sides count: one that is gone is for the rules about removals.
fn lost<T, K: Eq + Hash>(
    what: &str,
    kinds: &[Kind<T>],
    (published, candidate): (&[T], &[T]),
    id: fn(&T) -> K,
    name: fn(&T) -> &str,
    reasons: &mut Reasons,
) {
    let now: HashMap<K, &T> = candidate.iter().map(|record| (id(record), record)).collect();
    for &(kind, has) in kinds {
        let had = published.iter().filter(|old| has(old)).filter_map(|old| Some((old, *now.get(&id(old))?)));
        let had: Vec<(&T, &T)> = had.collect();
        let gone: Vec<&str> = had.iter().filter(|(_, new)| !has(new)).map(|(old, _)| name(old)).collect();
        if gone.len() as f64 > had.len() as f64 * MAX_COVERAGE_LOST {
            let such = gone.iter().take(NAMED).copied().collect::<Vec<_>>().join(", ");
            let case = format!("{what} {kind}: {} of {} lost it, such as {such}", gone.len(), had.len());
            reasons.add(codes::COVERAGE_LOST, format!("{what} {kind}"), case);
        }
    }
}

pub(super) fn check(published: &Database, db: &Database, reasons: &mut Reasons) {
    let champions = (published.champions.as_slice(), db.champions.as_slice());
    lost("champion", &CHAMPIONS, champions, |c| c.id.clone(), |c| &c.id, reasons);
    let items = (published.items.as_slice(), db.items.as_slice());
    lost("item", &ITEMS, items, |item| item.id, |item| &item.name_en, reasons);
}
