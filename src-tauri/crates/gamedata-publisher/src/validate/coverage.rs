//! Optional data the published records had and the new ones lack. A source that arrives empty, or
//! with a field renamed, reads without error, and the database built from it looks sound.

use std::collections::HashMap;
use std::hash::Hash;

use gamedata::cdn::codes;
use gamedata::{Champion, DbTexts, Item};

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

const ITEMS: [Kind<Item>; 1] =
    [("effect values", |item| item.features.values.as_ref().is_some_and(|values| !values.is_empty()))];

fn has_effects(texts: &DbTexts, item: &Item) -> bool {
    texts.items.get(&item.id).and_then(|text| text.effects.as_ref()).is_some_and(|effects| !effects.is_empty())
}

/// The records of both databases, told apart by `id` and named by `name`.
struct Records<'a, T, K> {
    published: &'a [T],
    candidate: &'a [T],
    id: fn(&T) -> K,
    name: fn(&T) -> &str,
}

impl<T, K: Eq + Hash> Records<'_, T, K> {
    // Only records on both sides count: one that is gone is for the rules about removals.
    fn lost(&self, what: &str, had: impl Fn(&T) -> bool, has: impl Fn(&T) -> bool, reasons: &mut Reasons) {
        let now: HashMap<K, &T> = self.candidate.iter().map(|record| ((self.id)(record), record)).collect();
        let carried = self.published.iter().filter(|old| had(old));
        let both: Vec<(&T, &T)> = carried.filter_map(|old| Some((old, *now.get(&(self.id)(old))?))).collect();
        let gone: Vec<&str> = both.iter().filter(|(_, new)| !has(new)).map(|(old, _)| (self.name)(old)).collect();
        if gone.len() as f64 > both.len() as f64 * MAX_COVERAGE_LOST {
            let such = gone.iter().take(NAMED).copied().collect::<Vec<_>>().join(", ");
            let case = format!("{what}: {} of {} lost it, such as {such}", gone.len(), both.len());
            reasons.add(codes::COVERAGE_LOST, what, case);
        }
    }
}

pub(super) fn check(published: &Database, db: &Database, reasons: &mut Reasons) {
    let champions = Records {
        published: &published.champions,
        candidate: &db.champions,
        id: |c| c.id.clone(),
        name: |c| &c.id,
    };
    for (kind, has) in CHAMPIONS {
        champions.lost(&format!("champion {kind}"), has, has, reasons);
    }
    let items = Records { published: &published.items, candidate: &db.items, id: |i| i.id, name: |i| &i.name_en };
    for (kind, has) in ITEMS {
        items.lost(&format!("item {kind}"), has, has, reasons);
    }
    // By language: each has a string table of its own, which may arrive broken alone.
    for (lang, before) in &published.texts {
        if let Some((_, now)) = db.texts.iter().find(|(other, _)| other == lang) {
            let had = |item: &Item| has_effects(before, item);
            items.lost(&format!("item {lang} effects"), had, |item| has_effects(now, item), reasons);
        }
    }
}
