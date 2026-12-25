//! What the game says a champion is: the damage it deals, whether it attacks from range and its
//! scores out of three.

use gamedata::{DamageType, OrderedMap};

use crate::model::{AttackType, ClientChampion, GameDamage, MerakiChampion};

/// `info` are the shop's scores of the champion's record.
pub(super) fn damage_type(
    info: &OrderedMap<f64>,
    meraki: Option<&MerakiChampion>,
    champion: &ClientChampion,
) -> DamageType {
    let score = |name: &str| info.get(name).copied().unwrap_or(0.0);
    let by_scores = || if score("magic") > score("attack") { DamageType::Ap } else { DamageType::Ad };
    // A kit that deals both (or a name the game added) leans to the side the champion's adaptive
    // force goes to: the app tells two kinds apart, and that is the side the champion is built on.
    let adaptive = || match meraki.and_then(|m| m.adaptive_type.as_deref()) {
        Some("MAGIC_DAMAGE") => Some(DamageType::Ap),
        Some("PHYSICAL_DAMAGE") => Some(DamageType::Ad),
        _ => None,
    };
    match champion.tactical_info.damage_type {
        GameDamage::Magic => DamageType::Ap,
        GameDamage::Physical => DamageType::Ad,
        GameDamage::Mixed | GameDamage::Other(_) => adaptive().unwrap_or_else(by_scores),
    }
}

pub(super) fn attack_type(champion: &ClientChampion) -> String {
    match champion.tactical_info.attack_type {
        AttackType::Melee => "MELEE",
        AttackType::Ranged => "RANGED",
    }
    .into()
}

/// The game's scores, where 0 is a score like any other.
pub(super) fn ratings(champion: &ClientChampion) -> OrderedMap<f64> {
    let style = &champion.playstyle_info;
    [
        ("damage", style.damage),
        ("toughness", style.durability),
        ("control", style.crowd_control),
        ("mobility", style.mobility),
        ("utility", style.utility),
        ("difficulty", champion.tactical_info.difficulty),
    ]
    .map(|(name, value)| (name.to_string(), value))
    .into_iter()
    .collect()
}
