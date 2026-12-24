//! What a candidate brings beyond the lane matchup: what the team still needs, how it fares
//! against the other enemies, and the player's own champion pool and mastery.

use gamedata::{Champion, DamageType};

use super::counter_list::{counter_list, lists};
use super::matchup::TANKY;
use crate::archetypes::has_archetype as has;
use crate::attributes::ChampionNumbers;
use crate::js::{min, or_zero, round};
use crate::{EngineError, JsMap, Overrides, Pool, Reason};

fn is_frontliner(c: &Champion) -> bool {
    has(c, TANKY) && c.rating("toughness") >= 3.0
}

// The team's mix of physical and magic damage.
fn damage_mix_needs(me: &Champion, allies: &[&Champion]) -> Vec<Reason> {
    let mut reasons = Vec::new();
    let ad = allies.iter().filter(|a| a.damage_type == DamageType::Ad).count();
    let ap = allies.len() - ad;
    if me.damage_type == DamageType::Ap && ad >= ap + 2 {
        reasons.push(Reason::new(5.0, "reason.teamNeedsAP"));
    }
    if me.damage_type == DamageType::Ad && ap >= ad + 2 {
        reasons.push(Reason::new(5.0, "reason.teamNeedsAD"));
    }
    if me.damage_type == DamageType::Ad && ad >= 3 && ap == 0 {
        reasons.push(Reason::new(-4.0, "reason.tooMuchAD"));
    }
    reasons
}

pub fn team_needs(me: &Champion, allies: &[&Champion]) -> Vec<Reason> {
    if allies.is_empty() {
        return Vec::new();
    }
    let mut reasons = damage_mix_needs(me, allies);
    if !allies.iter().any(|a| is_frontliner(a)) && allies.len() >= 2 && is_frontliner(me) {
        reasons.push(Reason::new(4.0, "reason.needFrontline"));
    }
    let cc = allies.iter().fold(0.0, |s, a| s + a.ability_trait("hardCC"));
    if cc <= allies.len() as f64 && me.ability_trait("hardCC") >= 2.0 {
        reasons.push(Reason::new(3.0, "reason.addsCC"));
    }
    reasons
}

pub fn enemy_team_fit(
    me: &Champion,
    enemies: &[&Champion],
    overrides: Option<&Overrides>,
) -> Result<Vec<Reason>, EngineError> {
    let mut reasons = Vec::new();
    let mut wins = 0;
    for enemy in enemies {
        wins += u32::from(lists(&counter_list(&enemy.id, overrides)?, &me.id));
    }
    if wins > 0 {
        let n = f64::from(wins);
        reasons.push(Reason::with(3.0 * n, "reason.goodVsOthers", [("n", n.into())]));
    }
    let mobile = enemies.iter().filter(|e| e.rating("mobility") >= 3.0).count();
    if mobile >= 3 && me.ability_trait("hardCC") >= 2.0 {
        reasons.push(Reason::new(3.0, "reason.mobileEnemyTeam"));
    }
    Ok(reasons)
}

/// `pool`: champion ids per role; `mastery`: champion points by champion key.
pub fn pool_bonus(
    me: &Champion,
    role: Option<&str>,
    pool: Option<&Pool>,
    mastery: Option<&JsMap<Option<f64>>>,
) -> Vec<Reason> {
    let mut reasons = Vec::new();
    if let Some(role) = role.filter(|role| !role.is_empty()) {
        let listed = pool.and_then(|pool| pool.get(role)).and_then(Option::as_ref);
        if listed.is_some_and(|ids| ids.iter().any(|id| id.as_deref() == Some(me.id.as_str()))) {
            reasons.push(Reason::new(8.0, "reason.inPool"));
        }
    }
    let points = mastery.and_then(|m| m.get(&me.key.to_string())).copied().flatten().map_or(0.0, or_zero);
    if points >= 20000.0 {
        let delta = min(6.0, round((points / 10000.0).log10() * 4.0) + 2.0);
        reasons.push(Reason::with(delta, "reason.mastery", [("n", round(points / 1000.0).into())]));
    }
    reasons
}
