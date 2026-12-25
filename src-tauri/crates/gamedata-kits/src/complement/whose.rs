//! The key whose rank picks a hit's figures: a tooltip may speak of another key ("spell.IllaoiQ:
//! TentacleDamageTotal" on W), and a mechanic of one key may land the hits of another.

use gamedata::kit::{Ability, Factor, Formula, Hit, Slot};

use crate::game::Records;

/// Whether any of its figures goes by rank.
fn ranked(formula: &Formula) -> bool {
    let part = |factor: &Factor| matches!(factor, Factor::Part(part) if ranked(part));
    formula.terms.iter().any(|term| term.coef.len() > 1 || term.factors.iter().any(part))
}

/// The key of the spell the hit's value is read from, when its name says one.
fn quoted(records: &Records, source: &str) -> Option<Slot> {
    let start = source.to_ascii_lowercase().find("spell.")? + "spell.".len();
    let spell = source.get(start..)?.split(':').next()?;
    records.key_of(&records.named(spell)?).map(|(slot, _)| slot)
}

/// Says it of the hits each ability has that are another key's.
pub fn mark(records: &Records, abilities: &mut [Ability]) {
    for ability in abilities {
        for hit in ability.hits.iter_mut().filter(|hit| ranked(&hit.formula)) {
            hit.ranks_of = quoted(records, &hit.source).filter(|slot| *slot != ability.slot);
        }
    }
}

/// `hit` as something else than the key it was written on deals it.
pub fn lent(records: &Records, of: &Ability, hit: &Hit) -> Hit {
    let slot = ranked(&hit.formula).then(|| quoted(records, &hit.source).unwrap_or(of.slot));
    Hit { ranks_of: slot, ..hit.clone() }
}
