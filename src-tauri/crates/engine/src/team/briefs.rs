//! Champion briefs: in 1–2 lines what a champion does in a fight (its class plus a few
//! standout traits), built from the database so it works for every champion, new ones
//! included; curated briefs (knowledge) win where the rules fall short.

use gamedata::Champion;
use serde::Serialize;

use super::predicates::{class_of_champion, has_cc, MELEE_CLASSES, RANGED_CLASSES};
use crate::attributes::ChampionNumbers;
use crate::knowledge::BRIEFS;

const MAX_TRAITS: usize = 3;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Brief {
    pub key: String,
    pub traits: Vec<String>,
}

pub(super) type Applies = fn(&Champion, &str) -> bool;

// Standout traits, most telling first; only the first MAX_TRAITS that apply are shown.
pub(super) const TRAITS: &[(&str, Applies)] = &[
    ("brief.trait.cc", |c, _| has_cc(Some(c))),
    ("brief.trait.mobile", |c, _| c.rating("mobility") >= 3.0),
    ("brief.trait.tanky", |c, _| c.rating("toughness") >= 3.0),
    ("brief.trait.glassCannon", |c, _| c.rating("damage") >= 3.0 && c.rating("toughness") <= 1.0),
    // An unusual attack range for the class is worth saying (ranged top laner, melee mage).
    ("brief.trait.ranged", |c, cls| c.attack_type == "RANGED" && MELEE_CLASSES.contains(&cls)),
    ("brief.trait.melee", |c, cls| c.attack_type == "MELEE" && RANGED_CLASSES.contains(&cls)),
    ("brief.trait.longRange", |c, _| c.ability_trait("longRange") >= 2.0),
    ("brief.trait.sustain", |c, _| c.ability_trait("heal") >= 2.0),
    ("brief.trait.tankShred", |c, _| c.ability_trait("percentHp") >= 1.0 || c.ability_trait("trueDamage") >= 2.0),
    ("brief.trait.untargetable", |c, _| c.ability_trait("untargetable") >= 1.0),
    ("brief.trait.stealth", |c, _| c.ability_trait("stealth") >= 1.0),
    ("brief.trait.execute", |c, _| c.ability_trait("execute") >= 1.0),
    ("brief.trait.energy", |c, _| c.resource == "ENERGY"),
    ("brief.trait.manaless", |c, _| c.resource != "MANA" && c.resource != "ENERGY"),
    ("brief.trait.hard", |c, _| c.rating("difficulty") >= 3.0),
];

/// None when the champion is unknown.
pub fn champion_brief(champion: Option<&Champion>) -> Option<Brief> {
    let c = champion?;
    if let Some((_, key)) = BRIEFS.iter().find(|(id, _)| *id == c.id) {
        return Some(Brief { key: key.to_string(), traits: Vec::new() });
    }
    let cls = class_of_champion(c);
    let applying = TRAITS.iter().filter(|(_, applies)| applies(c, cls));
    let traits = applying.map(|(key, _)| key.to_string()).take(MAX_TRAITS).collect();
    Some(Brief { key: format!("brief.class.{cls}"), traits })
}
