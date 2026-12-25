//! A champion's second forms: abilities the record lists beyond Q, W, E and R. Their names say
//! which key they sit on ("EliseSpiderQ"); those that do not are left to the complements.

use gamedata::kit::Slot;

use crate::game::{Records, Spell};

pub struct Form<'a> {
    pub slot: Slot,
    pub name: String,
    pub spell: Spell<'a>,
}

/// The first capital Q, W, E or R that no lowercase letter follows: the Q of "RiderQ", not the R.
pub fn slot_of(name: &str) -> Option<Slot> {
    let letters: Vec<char> = name.chars().collect();
    letters.iter().enumerate().find_map(|(i, letter)| {
        let alone = letters.get(i + 1).is_none_or(|next| next.is_uppercase());
        let slot = match letter {
            'Q' => Slot::Q,
            'W' => Slot::W,
            'E' => Slot::E,
            'R' => Slot::R,
            _ => return None,
        };
        alone.then_some(slot)
    })
}

// "EliseSpiderQAbility" of elise is "SpiderQ".
pub fn short_name<'n>(alias: &str, group: &'n str) -> &'n str {
    let name = group.strip_suffix("Ability").unwrap_or(group);
    let own = name.get(..alias.len()).is_some_and(|head| head.eq_ignore_ascii_case(alias));
    if own {
        name.get(alias.len()..).unwrap_or(name)
    } else {
        name
    }
}

/// The alternate abilities with a key, and the names of those without one.
pub fn forms<'a>(records: &Records<'a>) -> (Vec<Form<'a>>, Vec<String>) {
    let mut defaults = records.slots();
    defaults.extend(records.passive());
    let (mut forms, mut unplaced) = (Vec::new(), Vec::new());
    for group in records.groups() {
        if group.spells.iter().any(|s| defaults.iter().any(|d| d.path == s.path)) {
            continue;
        }
        let Some(spell) = group.spells.first().copied() else {
            continue;
        };
        let name = short_name(records.alias, group.name);
        match slot_of(name) {
            Some(slot) => forms.push(Form { slot, name: name.to_string(), spell }),
            None => unplaced.push(spell.name.to_string()),
        }
    }
    (forms, unplaced)
}
