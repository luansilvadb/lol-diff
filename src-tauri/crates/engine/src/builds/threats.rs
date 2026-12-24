//! The threat profile of the enemy team (shares 0–1), the lane opponent counted twice, and the
//! threat lines shown with a build.

use gamedata::{Champion, DamageType};

use crate::archetypes::has_archetype as has;
use crate::attributes::ChampionNumbers;
use crate::js::{round, truthy};
use crate::live::FED;
use crate::{JsMap, TextKey, Threats};

/// `weight_of`: how dangerous that enemy is in the running match (1 = average); a fed enemy
/// shifts the threat profile towards what they deal.
pub fn analyze_threats(laner: Option<&Champion>, enemies: &[&Champion], weight_of: impl Fn(&Champion) -> f64) -> Threats {
    let mut list: Vec<&Champion> = laner.into_iter().flat_map(|l| [l, l]).collect();
    list.extend(enemies.iter().copied().filter(|e| laner.is_none_or(|l| e.id != l.id)));
    let total = list.iter().fold(0.0, |s, e| s + weight_of(e));
    let n = if truthy(total) { total } else { 1.0 };
    let count = |matches: &dyn Fn(&Champion) -> bool| {
        list.iter().fold(0.0, |s, &e| s + if matches(e) { weight_of(e) } else { 0.0 }) / n
    };
    Threats {
        ad: count(&|e| e.damage_type == DamageType::Ad),
        ap: count(&|e| e.damage_type == DamageType::Ap),
        healing: count(&|e| e.ability_trait("heal") >= 2.0 || has(e, &["ENCHANTER"])),
        tanks: count(&|e| e.rating("toughness") >= 3.0 || has(e, &["TANK", "VANGUARD", "WARDEN"])),
        burst_ad: count(&|e| e.damage_type == DamageType::Ad && has(e, &["ASSASSIN"])),
        burst_ap: count(&|e| e.damage_type == DamageType::Ap && has(e, &["BURST", "ASSASSIN"])),
        cc: list.iter().fold(0.0, |s, e| s + e.ability_trait("hardCC") * weight_of(e)) / n,
        auto_attack: count(&|e| has(e, &["MARKSMAN", "SKIRMISHER"])),
        shields: count(&|e| e.ability_trait("shield") >= 2.0),
        empty: list.is_empty(),
        ..Threats::default()
    }
}

pub fn threat_lines(t: &Threats, weights: &JsMap<f64>) -> Vec<TextKey> {
    if t.empty {
        return Vec::new();
    }
    let split = [("ad", round(t.ad * 100.0).into()), ("ap", round(t.ap * 100.0).into())];
    let mut lines = vec![TextKey::with("threat.damageSplit", split)];
    let mut add = |applies: bool, key: &str| {
        if applies {
            lines.push(TextKey::new(key));
        }
    };
    add(t.healing >= 0.3, "threat.healing");
    add(t.tanks >= 0.35, "threat.tanks");
    add(t.burst_ad + t.burst_ap >= 0.25, "threat.burst");
    add(t.cc >= 1.6, "threat.cc");
    add(t.auto_attack >= 0.4, "threat.autoAttack");
    if let Some(defence) = t.defence {
        lines.push(TextKey::with("threat.defence", [("armor", defence.armor.into()), ("mr", defence.mr.into())]));
    }
    if t.live == Some(true) {
        lines.push(TextKey::new("threat.fromItems"));
    }
    for (id, _) in weights.iter().filter(|(_, &w)| w >= FED) {
        lines.push(TextKey::with("threat.fed", [("enemy", id.into())]));
    }
    lines
}
