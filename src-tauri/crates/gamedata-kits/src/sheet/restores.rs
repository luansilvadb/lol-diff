//! What a key's own words give back of what it takes, where no complement already says so.

use gamedata::kit::{Ability, Mechanic, Resource, Slot};

use super::ability::tooltip;
use crate::formula::Context;
use crate::game::Records;
use crate::strings::Strings;
use crate::text;

fn takes_reserve(ability: &Ability) -> bool {
    let reserve = matches!(ability.resource, Resource::Mana | Resource::Energy);
    reserve && ability.cost.iter().any(|cost| *cost > 0.0)
}

pub fn restores(records: &Records, strings: &Strings, abilities: &mut [Ability], mechanics: &mut Vec<Mechanic>) {
    let keys = abilities.iter_mut().filter(|a| a.form.is_none() && a.slot != Slot::P && takes_reserve(a));
    for ability in keys {
        let slot = ability.slot;
        if mechanics.iter().any(|m| matches!(m, Mechanic::Restores { slot: said, .. } if *said == slot)) {
            continue;
        }
        let Some(spell) = records.named(&ability.spell) else { continue };
        let family = records.family(spell);
        let ctx = Context { records: *records, family: &family, ranks: ability.ranks };
        let (words, _) = tooltip(strings, spell);
        let Some(back) = text::restores(&ctx, &text::tokenize(&words), slot) else { continue };
        ability.own_blow |= back.own;
        mechanics.push(Mechanic::Restores {
            slot,
            on: vec![back.on],
            amount: back.amount,
            of_missing: false,
            per_enemy: false,
            of_cost: back.of_cost.map(|share| (slot, share)),
            woven: false,
            share: 1.0,
            every: 0.0,
            over: 0.0,
            ally: false,
            nth: None,
        });
    }
}
