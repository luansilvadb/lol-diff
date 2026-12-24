//! The item style of a champion: its build class, or a narrower style when the kit says the
//! class builds wrongly for it (read from what the abilities scale with).

use gamedata::{Champion, ChampionScaling};

use crate::archetypes::has_archetype as has;
use crate::knowledge::known_style;
use crate::{BuildClass, ItemStyle};

// Crit marksmen have crit in their kit; the others build on-hit, or cast (Ezreal).
fn marksman_style(c: &Champion, s: &ChampionScaling) -> ItemStyle {
    if s.crit > 0 || s.on_hit == 0 {
        ItemStyle::Marksman
    } else if has(c, &["MAGE"]) && s.ad >= 300.0 {
        ItemStyle::CasterAd
    } else {
        ItemStyle::Onhit
    }
}

fn melee_fighter_style(c: &Champion, cls: BuildClass, s: &ChampionScaling) -> ItemStyle {
    // The kit scales with critical strike chance itself (Yasuo, Yone, Tryndamere, Gangplank).
    if s.crit_chance > 0 && has(c, &["SKIRMISHER", "SPECIALIST"]) {
        ItemStyle::CritFighter
    // Several abilities apply on-hit effects (Master Yi, Bel'Veth).
    } else if s.on_hit >= 2 && has(c, &["SKIRMISHER"]) {
        ItemStyle::Onhit
    // An assassin whose damage scales with AP more than with AD and never with attacks (Akali).
    } else if cls == BuildClass::AssassinAd && s.ap > s.ad && s.on_hit == 0 && s.crit == 0 {
        ItemStyle::MageBurst
    } else {
        cls.into()
    }
}

pub fn item_style(c: &Champion, cls: BuildClass, role: Option<&str>) -> ItemStyle {
    use BuildClass as C;
    if let Some(known) = known_style(&c.id, role) {
        return known;
    }
    let Some(s) = &c.scaling else { return cls.into() };
    if cls == C::Marksman {
        marksman_style(c, s)
    } else if matches!(cls, C::AssassinAd | C::Bruiser) && c.attack_type == "MELEE" {
        melee_fighter_style(c, cls, s)
    } else if matches!(cls, C::MageBurst | C::MageBattle | C::MageArtillery)
        && has(c, &["MARKSMAN"])
        && s.on_hit >= 1
        && s.attack >= 3
    {
        ItemStyle::ApAttacker
    } else {
        cls.into()
    }
}
