//! The key whose rank picks a hit's figures: a tooltip may speak of another key ("spell.IllaoiQ:
//! TentacleDamageTotal" on W), and a mechanic of one key may land the hits of another.

use gamedata::kit::{Ability, Factor, Formula, Hit, Slot};

use crate::game::Records;

/// Whether any of its figures goes by rank.
pub fn ranked(formula: &Formula) -> bool {
    let part = |factor: &Factor| matches!(factor, Factor::Part(part) if ranked(part));
    formula.terms.iter().any(|term| term.coef.len() > 1 || term.factors.iter().any(part))
}

/// The key of the spell the hit's value is read from, when its name says one.
pub fn quoted(records: &Records, source: &str) -> Option<Slot> {
    let start = source.to_ascii_lowercase().find("spell.")? + "spell.".len();
    let spell = source.get(start..)?.split(':').next()?;
    records.key_of(&records.named(spell)?).map(|(slot, _)| slot)
}

/// Whose ranks the name of the hit's source says it follows.
fn said(records: &Records, hit: &Hit) -> Option<Slot> {
    // A curve by champion level already stands for the ultimate's ranks: what still goes by rank in
    // it is another key's.
    let curved = hit.formula.terms.iter().any(|term| !term.level.is_empty());
    quoted(records, &hit.source).filter(|slot| !(curved && *slot == Slot::R))
}

/// Says it of the hits each ability has that are another key's.
pub fn mark(records: &Records, abilities: &mut [Ability]) {
    for ability in abilities {
        for hit in ability.hits.iter_mut().filter(|hit| ranked(&hit.formula)) {
            // A hit copied from another key already says whose ranks it follows.
            hit.ranks_of = said(records, hit).or(hit.ranks_of).filter(|slot| *slot != ability.slot);
        }
    }
}

/// `hit` as something else than the key it was written on deals it.
pub fn lent(records: &Records, of: &Ability, hit: &Hit) -> Hit {
    let slot = ranked(&hit.formula).then(|| said(records, hit).or(hit.ranks_of).unwrap_or(of.slot));
    Hit { ranks_of: slot, ..hit.clone() }
}
