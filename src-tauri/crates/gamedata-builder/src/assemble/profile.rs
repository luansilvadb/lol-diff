//! What the game says a champion is: the damage it deals, whether it attacks from range and its
//! scores out of three.

use gamedata::{DamageType, OrderedMap};

use crate::lanes::KeptChampion;
use crate::model::{AttackType, ClientChampion, GameDamage};

/// `info` are the shop's scores of the champion's record.
pub(super) fn damage_type(
    info: &OrderedMap<f64>,
    kept: Option<&KeptChampion>,
    champion: &ClientChampion,
) -> DamageType {
    let score = |name: &str| info.get(name).copied().unwrap_or(0.0);
    let by_scores = || if score("magic") > score("attack") { DamageType::Ap } else { DamageType::Ad };
    match champion.tactical_info.damage_type {
        GameDamage::Magic => DamageType::Ap,
        GameDamage::Physical => DamageType::Ad,
        // A kit that deals both (or a name the game added) is of the type it is built for.
        GameDamage::Mixed | GameDamage::Other(_) => kept.map_or_else(by_scores, |kept| kept.damage),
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
