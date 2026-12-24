//! What the game says a champion is: the damage it deals, whether it attacks from range and its
//! scores out of three. A champion without a game file gets what Data Dragon suggests.

use gamedata::{DamageType, OrderedMap};

use crate::js;
use crate::model::{AttackType, DdChampion, GameChampion, GameDamage, MerakiChampion};

// NaN for a score Data Dragon does not give: comparisons with it are false, as with `undefined`.
fn info(en: &DdChampion, name: &str) -> f64 {
    en.info.get(name).copied().unwrap_or(f64::NAN)
}

fn by_scores(en: &DdChampion) -> DamageType {
    if info(en, "magic") > info(en, "attack") {
        DamageType::Ap
    } else {
        DamageType::Ad
    }
}

/// A kit that deals both (or a name the game added) leans to the side the champion's adaptive
/// force goes to: the app tells two kinds apart, and that is the side the champion is built on.
pub(super) fn damage_type(en: &DdChampion, meraki: Option<&MerakiChampion>, game: Option<&GameChampion>) -> DamageType {
    let adaptive = || match meraki.and_then(|m| m.adaptive_type.as_deref()) {
        Some("MAGIC_DAMAGE") => Some(DamageType::Ap),
        Some("PHYSICAL_DAMAGE") => Some(DamageType::Ad),
        _ => None,
    };
    match game.map(|game| &game.tactical_info.damage_type) {
        Some(GameDamage::Magic) => DamageType::Ap,
        Some(GameDamage::Physical) => DamageType::Ad,
        Some(GameDamage::Mixed | GameDamage::Other(_)) => adaptive().unwrap_or_else(|| by_scores(en)),
        None => by_scores(en),
    }
}

pub(super) fn attack_type(en: &DdChampion, game: Option<&GameChampion>) -> String {
    let by_range = || match en.stats.get("attackrange").is_some_and(|range| *range > 300.0) {
        true => AttackType::Ranged,
        false => AttackType::Melee,
    };
    match game.map_or_else(by_range, |game| game.tactical_info.attack_type) {
        AttackType::Melee => "MELEE",
        AttackType::Ranged => "RANGED",
    }
    .into()
}

/// The game's scores, where 0 is a score like any other. Without them, Data Dragon's score where
/// it has one, else a middling 2.
pub(super) fn ratings(en: &DdChampion, game: Option<&GameChampion>) -> OrderedMap<f64> {
    let scaled = |name: &str| (info(en, name) / 3.4).ceil();
    let [damage, toughness, control, mobility, utility, difficulty] = match game {
        Some(game) => {
            let style = &game.playstyle_info;
            let difficulty = game.tactical_info.difficulty;
            [style.damage, style.durability, style.crowd_control, style.mobility, style.utility, difficulty]
        }
        None => {
            let damage = (js::max(info(en, "attack"), info(en, "magic")) / 3.4).ceil();
            [damage, scaled("defense"), 2.0, 2.0, 2.0, scaled("difficulty")]
        }
    };
    [
        ("damage", damage),
        ("toughness", toughness),
        ("control", control),
        ("mobility", mobility),
        ("utility", utility),
        ("difficulty", difficulty),
    ]
    .map(|(name, value)| (name.to_string(), value))
    .into_iter()
    .collect()
}
