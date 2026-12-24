//! The build class of a champion in a role: decides stat weights, starters, boots and runes.

use gamedata::{Champion, DamageType};

use crate::archetypes::has_archetype as has;
use crate::attributes::ChampionNumbers;
use crate::knowledge::known_class;
use crate::BuildClass;

const SOLO_LANES: [&str; 3] = ["TOP", "MIDDLE", "BOTTOM"];

// A support mage played in a solo lane (Neeko or Zyra top/mid, Seraphine bot, Karma mid) builds
// damage like a mage, not the support's utility or tank items.
fn is_lane_mage(c: &Champion, role: Option<&str>) -> bool {
    c.damage_type == DamageType::Ap && has(c, &["MAGE"]) && role.is_some_and(|role| SOLO_LANES.contains(&role))
}

// Fighters tagged TANK (Xin Zhao, Warwick, Garen, Sett…) are bruisers; only pure tanks count here.
fn is_pure_tank(c: &Champion) -> bool {
    has(c, &["VANGUARD", "WARDEN"])
        || (has(c, &["TANK"]) && c.rating("damage") <= 2.0 && !has(c, &["FIGHTER", "DIVER", "JUGGERNAUT", "SKIRMISHER"]))
}

fn ap_class(c: &Champion) -> BuildClass {
    if has(c, &["FIGHTER", "JUGGERNAUT", "DIVER", "SKIRMISHER"]) && c.attack_type == "MELEE" {
        BuildClass::ApBruiser
    } else if has(c, &["BATTLEMAGE"]) {
        BuildClass::MageBattle
    } else if has(c, &["ARTILLERY"]) {
        BuildClass::MageArtillery
    } else {
        BuildClass::MageBurst
    }
}

fn ad_class(c: &Champion) -> BuildClass {
    if has(c, &["ASSASSIN"]) && (c.rating("toughness") <= 1.0 || !has(c, &["FIGHTER", "DIVER", "JUGGERNAUT"])) {
        BuildClass::AssassinAd
    } else if has(c, &["MARKSMAN"]) {
        BuildClass::Marksman
    } else {
        BuildClass::Bruiser
    }
}

pub fn class_of(c: &Champion, role: Option<&str>) -> BuildClass {
    if let Some(known) = known_class(&c.id, role) {
        return known;
    }
    let ap = c.damage_type == DamageType::Ap;
    let lane_mage = is_lane_mage(c, role);
    if has(c, &["MARKSMAN"]) && !ap {
        BuildClass::Marksman
    } else if has(c, &["ENCHANTER"]) && !lane_mage {
        BuildClass::Enchanter
    } else if is_pure_tank(c) {
        if role == Some("SUPPORT") { BuildClass::SupportTank } else { BuildClass::Tank }
    } else if has(c, &["CATCHER"]) && !lane_mage {
        if ap { BuildClass::SupportTank } else { BuildClass::AssassinAd }
    } else if ap {
        ap_class(c)
    } else {
        ad_class(c)
    }
}
