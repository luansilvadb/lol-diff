//! Champion roles in a fight, from archetypes, ratings and ability traits, shared by the
//! briefs, the ally tips and the team composition.

use gamedata::Champion;

use crate::archetypes::has_archetype;
use crate::attributes::ChampionNumbers;

// Most specific class first: Meraki lists subclasses (CATCHER) next to broad ones (SUPPORT).
pub(super) const CLASS_ORDER: &[&str] = &[
    "ENCHANTER", "CATCHER", "WARDEN", "VANGUARD", "JUGGERNAUT", "DIVER", "SKIRMISHER", "ASSASSIN", "BURST",
    "BATTLEMAGE", "ARTILLERY", "MARKSMAN", "SPECIALIST", "TANK", "FIGHTER", "MAGE", "SUPPORT",
];
pub(super) const MELEE_CLASSES: &[&str] = &["JUGGERNAUT", "DIVER", "SKIRMISHER", "VANGUARD", "WARDEN", "TANK", "FIGHTER"];
pub(super) const RANGED_CLASSES: &[&str] = &["MARKSMAN", "ARTILLERY", "BURST", "BATTLEMAGE", "MAGE", "ENCHANTER"];
pub(super) const ENGAGE: &[&str] = &["VANGUARD", "CATCHER"];
const FRONTLINE: &[&str] = &["TANK", "VANGUARD", "WARDEN", "JUGGERNAUT"];
const SQUISHY_DAMAGE: &[&str] = &["MARKSMAN", "ARTILLERY", "BURST", "MAGE"];
pub(super) const DIVE: &[&str] = &["ASSASSIN", "DIVER", "SKIRMISHER"];
pub(super) const SIDE_LANES: &[&str] = &["TOP", "MIDDLE", "BOTTOM"];
pub(super) const GANKABLE: &[&str] = &["TOP", "MIDDLE", "BOTTOM", "SUPPORT"];

// `c` is None for a seat without a champion: nothing applies to it.
pub fn has(c: Option<&Champion>, archetypes: &[&str]) -> bool {
    c.is_some_and(|c| has_archetype(c, archetypes))
}

pub fn has_cc(c: Option<&Champion>) -> bool {
    c.is_some_and(|c| c.ability_trait("hardCC") >= 2.0 || c.rating("control") >= 3.0)
}

pub fn is_frontline(c: Option<&Champion>) -> bool {
    has(c, FRONTLINE) && c.is_some_and(|c| c.rating("toughness") >= 3.0)
}

pub fn is_squishy_carry(c: Option<&Champion>) -> bool {
    has(c, SQUISHY_DAMAGE) && c.is_some_and(|c| c.rating("toughness") <= 1.0)
}

pub fn class_of_champion(c: &Champion) -> &'static str {
    CLASS_ORDER.iter().find(|&&class| has_archetype(c, &[class])).copied().unwrap_or("OTHER")
}

pub fn is_engager(c: &Champion) -> bool {
    has_archetype(c, &["VANGUARD", "DIVER"]) || (has_cc(Some(c)) && c.rating("toughness") >= 3.0)
}

pub fn is_protector(c: &Champion) -> bool {
    has_archetype(c, &["ENCHANTER", "WARDEN"])
}

// Long-range marksmen (Jayce, Varus) poke rather than carry long fights.
pub fn is_hyper_carry(c: &Champion) -> bool {
    has_archetype(c, &["MARKSMAN"]) && !has_archetype(c, &["ARTILLERY"]) && c.attack_type == "RANGED"
}

pub fn is_poker(c: &Champion) -> bool {
    c.attack_type == "RANGED" && (has_archetype(c, &["ARTILLERY"]) || c.ability_trait("longRange") >= 2.0)
}

// Meraki tags many duelists (Fiora, Jax) as ASSASSIN too; they split rather than pick.
pub fn is_picker(c: &Champion) -> bool {
    has_archetype(c, &["CATCHER"])
        || (has_archetype(c, &["ASSASSIN"]) && !has_archetype(c, &["SKIRMISHER"]))
        || c.ability_trait("stealth") >= 1.0
}

pub fn is_split_pusher(c: &Champion) -> bool {
    has_archetype(c, &["SKIRMISHER"])
}
