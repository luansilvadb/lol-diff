//! Rune presets per build class, written with English rune names and resolved against the
//! current Data Dragon rune trees (rune_pages.rs), then tuned for the matchup.

use gamedata::{Champion, DamageType};
use serde::Serialize;

use super::keystone_pages::keystone_page;
use crate::archetypes::has_archetype;
use crate::knowledge::known_keystone;
use crate::{BuildClass, Threats};

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunePreset {
    pub tree: &'static str,
    pub keystone: &'static str,
    pub rows: [&'static str; 3],
    pub sub: &'static str,
    pub sub_runes: [&'static str; 2],
    pub shards: [u32; 3],
}

fn class_preset(cls: BuildClass) -> RunePreset {
    use BuildClass as C;
    let preset = |tree, keystone, rows, sub, sub_runes, shards| RunePreset { tree, keystone, rows, sub, sub_runes, shards };
    let footwear = ["Magical Footwear", "Biscuit Delivery"];
    let insight = ["Biscuit Delivery", "Cosmic Insight"];
    let flow = ["Manaflow Band", "Transcendence"];
    let plating = ["Bone Plating", "Unflinching"];
    match cls {
        C::Marksman => preset("Precision", "Lethal Tempo", ["Presence of Mind", "Legend: Alacrity", "Coup de Grace"],
            "Inspiration", footwear, [5005, 5008, 5011]),
        C::MageBurst => preset("Domination", "Electrocute", ["Taste of Blood", "Grisly Mementos", "Ultimate Hunter"],
            "Sorcery", flow, [5008, 5008, 5011]),
        C::MageArtillery => preset("Sorcery", "Arcane Comet", ["Manaflow Band", "Transcendence", "Scorch"],
            "Inspiration", insight, [5007, 5008, 5011]),
        C::MageBattle => preset("Precision", "Conqueror", ["Presence of Mind", "Legend: Haste", "Last Stand"],
            "Sorcery", flow, [5008, 5008, 5011]),
        C::AssassinAd => preset("Domination", "Electrocute", ["Sudden Impact", "Grisly Mementos", "Relentless Hunter"],
            "Precision", ["Triumph", "Last Stand"], [5008, 5008, 5011]),
        C::Bruiser => preset("Precision", "Conqueror", ["Triumph", "Legend: Alacrity", "Last Stand"],
            "Resolve", plating, [5005, 5008, 5011]),
        C::ApBruiser => preset("Precision", "Conqueror", ["Triumph", "Legend: Haste", "Last Stand"],
            "Resolve", plating, [5008, 5008, 5011]),
        C::Tank => preset("Resolve", "Grasp of the Undying", ["Demolish", "Bone Plating", "Overgrowth"],
            "Inspiration", footwear, [5007, 5001, 5011]),
        C::Enchanter => preset("Sorcery", "Summon Aery", ["Manaflow Band", "Transcendence", "Scorch"],
            "Resolve", ["Font of Life", "Revitalize"], [5007, 5008, 5011]),
        C::SupportTank => preset("Resolve", "Aftershock", ["Font of Life", "Bone Plating", "Unflinching"],
            "Inspiration", insight, [5007, 5010, 5011]),
    }
}

/// The class preset adjusted for the role only (no matchup). A champion with a keystone of its
/// own gets the page built around it, with the class shards.
pub fn role_preset(cls: BuildClass, role: Option<&str>, champ: Option<&Champion>) -> RunePreset {
    use BuildClass as C;
    let mut p = class_preset(cls);
    if role == Some("JUNGLE") && cls == C::Tank {
        p.keystone = "Aftershock";
        p.rows = ["Font of Life", "Bone Plating", "Unflinching"];
    }
    let Some(champ) = champ else { return p };
    let Some(own) = known_keystone(&champ.id, role).filter(|&own| own != p.keystone) else { return p };
    let magic = [C::MageBurst, C::MageBattle, C::MageArtillery, C::ApBruiser, C::Enchanter];
    let ap = champ.damage_type == DamageType::Ap || magic.contains(&cls);
    if let Some(page) = keystone_page(own, cls, ap, champ.attack_type == "MELEE") {
        RunePreset { tree: page.tree, keystone: page.keystone, rows: page.rows, sub: page.sub, sub_runes: page.sub_runes, ..p }
    } else {
        p
    }
}

fn is_melee_diver(c: Option<&Champion>) -> bool {
    c.is_some_and(|c| c.attack_type == "MELEE" && has_archetype(c, &["ASSASSIN", "DIVER"]))
}

fn tune_marksman(p: &mut RunePreset, laner: Option<&Champion>, t: &Threats, reasons: &mut Vec<&'static str>) {
    if p.tree == "Precision" && t.tanks >= 0.35 {
        p.rows[2] = "Cut Down";
        reasons.push("loadout.cutDown");
    }
    if p.keystone == "Lethal Tempo" && is_melee_diver(laner) {
        p.keystone = "Fleet Footwork";
        reasons.push("loadout.fleet");
    }
}

fn is_melee_into_ranged(cls: BuildClass, role: Option<&str>, laner: Option<&Champion>) -> bool {
    use BuildClass as C;
    let melee = matches!(cls, C::Bruiser | C::ApBruiser | C::Tank | C::AssassinAd);
    laner.is_some_and(|l| l.attack_type == "RANGED") && melee && matches!(role, Some("TOP" | "MIDDLE"))
}

// Sustain against ranged poke; only a page that already uses Resolve can take it.
fn take_second_wind(p: &mut RunePreset, reasons: &mut Vec<&'static str>) {
    if p.sub == "Resolve" {
        p.sub_runes[0] = "Second Wind";
    }
    if p.tree == "Resolve" {
        p.rows[1] = "Second Wind";
    }
    if p.sub == "Resolve" || p.tree == "Resolve" {
        reasons.push("loadout.secondWind");
    }
}

#[derive(Debug, Serialize)]
pub struct Tuned {
    pub p: RunePreset,
    // loadout.* translation keys.
    pub reasons: Vec<&'static str>,
}

/// The preset tuned for the lane opponent and the enemy threats.
pub fn tune(cls: BuildClass, role: Option<&str>, laner: Option<&Champion>, t: &Threats, champ: Option<&Champion>) -> Tuned {
    let mut p = role_preset(cls, role, champ);
    let mut reasons = Vec::new();
    if cls == BuildClass::Marksman {
        tune_marksman(&mut p, laner, t, &mut reasons);
    }
    if is_melee_into_ranged(cls, role, laner) {
        take_second_wind(&mut p, &mut reasons);
    }
    if t.cc >= 2.0 {
        p.shards[2] = 5013;
        reasons.push("loadout.tenacity");
    }
    Tuned { p, reasons }
}
