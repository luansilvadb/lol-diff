//! A passive often quotes a key's number ("Headshot does W's bonus"): counted on the key already,
//! it must not count twice.

use gamedata::kit::{Ability, Slot};

use crate::game::same;

// "spell.CaitlynW:Damage*100" names the value "Damage" of the spell "CaitlynW".
fn quoted(source: &str) -> Option<(&str, &str)> {
    let (spell, value) = source.split_once(':')?;
    let spell = spell.strip_prefix("spell.").or_else(|| spell.strip_prefix("Spell.")).unwrap_or(spell);
    Some((spell, value.split(['*', '.']).next().unwrap_or(value)))
}

pub fn drop_counted(abilities: &mut [Ability]) {
    let Some((passive, keys)) = abilities.split_first_mut() else {
        return;
    };
    if passive.slot != Slot::P {
        return;
    }
    passive.hits.retain(|hit| {
        let Some((spell, value)) = quoted(&hit.source) else {
            return true;
        };
        let owner = keys.iter().find(|a| same(&a.spell, spell));
        !owner.is_some_and(|a| a.hits.iter().any(|h| same(h.source.split(['*', '.']).next().unwrap_or(""), value)))
    });
}
