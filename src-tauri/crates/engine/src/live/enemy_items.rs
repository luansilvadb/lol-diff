//! In-game adjustments: what the enemies actually bought changes the threat picture (damage
//! split by gold spent, defensive stacking, healing items), and how fed each enemy is decides
//! how much their damage counts. The passives of their items count too (enemy_profile.rs).

use gamedata::Item;

use super::enemy_profile::{enemy_effects, items_of};
use crate::attributes::ItemNumbers;
use crate::js::{max, min, or_zero, round, truthy};
use crate::{Db, EnemyItems, EnemyScore, EngineError, Field, JsMap, Threats};

const DMG_AD: &[(&str, f64)] = &[("ad", 35.0), ("lethality", 30.0), ("armorPen", 40.0), ("crit", 40.0), ("as", 25.0)];
const DMG_AP: &[(&str, f64)] = &[("ap", 20.0), ("magicPen", 46.0), ("magicPenFlat", 31.0)];
const DEF: &[(&str, f64)] = &[("armor", 20.0), ("mr", 18.0), ("hp", 2.67)];

/// Weight from which an enemy counts as fed (shown as a threat line).
pub const FED: f64 = 1.8;

fn gold_in(item: &Item, kind: &[(&str, f64)]) -> f64 {
    kind.iter().fold(0.0, |s, &(stat, gold)| s + or_zero(item.stat(stat)) * gold)
}

fn weight_of(weights: &JsMap<f64>, id: &str) -> f64 {
    weights.get(id).copied().filter(|&w| truthy(w)).unwrap_or(1.0)
}

/// A copy of the threat profile `t` adjusted by what the enemies bought. `weights`
/// (threat_weights): a fed enemy's damage items count for more.
pub fn apply_enemy_items(
    db: &Db,
    t: Threats,
    enemy_items: Option<&EnemyItems>,
    weights: &JsMap<f64>,
) -> Result<Threats, EngineError> {
    let mut entries = Vec::new();
    for (id, ids) in enemy_items.into_iter().flat_map(JsMap::iter) {
        let ids = ids.as_deref().ok_or(EngineError::MissingValue("the items of an enemy"))?;
        entries.push((items_of(db, Some(ids)), weight_of(weights, id)));
    }
    let spent = entries.iter().fold(0.0, |s, (items, _)| s + items.iter().fold(0.0, |g, item| g + item.gold("total")));
    if entries.is_empty() || spent < 1500.0 {
        return Ok(t);
    }
    let (mut ad, mut ap, mut tanky) = (0.0, 0.0, 0.0);
    for (items, w) in &entries {
        let sum = |kind| items.iter().fold(0.0, |s, item| s + gold_in(item, kind));
        let (a, p, d) = (sum(DMG_AD), sum(DMG_AP), sum(DEF));
        ad += a * w;
        ap += p * w;
        if d > 2000.0 && d > (a + p) {
            tanky += 1.0;
        }
    }
    let n = entries.len() as f64;
    let effects = enemy_effects(db, enemy_items, weights);
    let mut out = t.clone();
    if ad + ap > 0.0 {
        out.ad = 0.5 * t.ad + 0.5 * (ad / (ad + ap));
        out.ap = 0.5 * t.ap + 0.5 * (ap / (ad + ap));
    }
    out.tanks = max(t.tanks, tanky / n);
    out.healing = max(t.healing, effects.healers);
    out.shields = max(t.shields, effects.shields);
    out.anti_heal = Some(effects.anti_heal);
    out.pen = Some(effects.pen);
    out.live = Some(true);
    Ok(out)
}

/// How dangerous each enemy is right now, from their score and the gold in their items:
/// 1 = average, clamped to 0.4–3. Empty before the match has data.
pub fn threat_weights(
    db: &Db,
    enemy_stats: Option<&JsMap<Option<EnemyScore>>>,
    enemy_items: Option<&EnemyItems>,
) -> JsMap<f64> {
    let Some(stats) = enemy_stats.filter(|stats| !stats.is_empty()) else { return JsMap::default() };
    let spent = |id: &str| {
        let ids = enemy_items.and_then(|items| items.get(id)).and_then(Option::as_deref);
        items_of(db, ids).iter().fold(0.0, |s, item| s + item.gold("total"))
    };
    let gold: Vec<(&str, f64)> = stats.keys().map(|id| (id, spent(id))).collect();
    let average = gold.iter().fold(0.0, |s, (_, g)| s + g) / gold.len() as f64;
    let number = |field: &Field<f64>| field.value().copied().unwrap_or(0.0);
    let weight = |(&(id, gold), score): (&(&str, f64), &Option<EnemyScore>)| {
        let (kills, deaths, assists) =
            score.as_ref().map_or((0.0, 0.0, 0.0), |s| (number(&s.kills), number(&s.deaths), number(&s.assists)));
        let score = kills + 0.4 * assists - 0.6 * deaths;
        let lead = if average > 500.0 { 0.6 * ((gold - average) / average) } else { 0.0 };
        let w = 1.0 + 0.08 * score + lead;
        (id.to_string(), round(min(3.0, max(0.4, w)) * 100.0) / 100.0)
    };
    gold.iter().zip(stats.values()).map(weight).collect()
}
