//! What the enemies actually have in a running match: armour, magic resist and health from
//! their champion, level and items, and what the passives of their items do. The Live Client
//! API gives the stats of the active player only, so the enemies' are computed here.

use gamedata::Item;
use serde::Serialize;

use crate::attributes::{ChampionNumbers, ItemNumbers};
use crate::js::{max, or_zero, round, truthy};
use crate::{BuildRequest, Db, Defence, EnemyItems, JsMap, Penetration};

/// A champion stat at a level (Riot's growth curve).
pub fn stat_at(base: f64, per_level: f64, level: f64) -> f64 {
    let n = max(1.0, level) - 1.0;
    base + per_level * n * (0.7025 + 0.0175 * n)
}

pub(super) fn items_of<'a>(db: &'a Db, ids: Option<&[Option<f64>]>) -> Vec<&'a Item> {
    ids.unwrap_or_default().iter().filter_map(|&id| db.item_of(id)).collect()
}

fn total(items: &[&Item], stat: &str) -> f64 {
    items.iter().fold(0.0, |s, item| s + or_zero(item.stat(stat)))
}

/// The average enemy's armour, magic resist and health, the lane opponent counted twice (the
/// one hit most). None without levels: outside a match.
pub fn enemy_defence(db: &Db, req: &BuildRequest) -> Option<Defence> {
    let (mut armor, mut mr, mut hp, mut n) = (0.0, 0.0, 0.0, 0.0);
    for (id, level) in req.enemy_levels.value().into_iter().flat_map(JsMap::iter) {
        let (Some(c), Some(level)) = (db.champion(id), level.filter(|&level| truthy(level))) else { continue };
        let bought = req.enemy_items.value().and_then(|items| items.get(id)).and_then(Option::as_deref);
        let items = items_of(db, bought);
        let w = if req.enemy_id.value().is_some_and(|enemy| enemy == id) { 2.0 } else { 1.0 };
        armor += w * (stat_at(c.base_stat("armor"), c.base_stat("armorperlevel"), level) + total(&items, "armor"));
        mr += w * (stat_at(c.base_stat("spellblock"), c.base_stat("spellblockperlevel"), level) + total(&items, "mr"));
        hp += w * (stat_at(c.base_stat("hp"), c.base_stat("hpperlevel"), level) + total(&items, "hp"));
        n += w;
    }
    truthy(n).then(|| Defence { armor: round(armor / n), mr: round(mr / n), hp: round(hp / n) })
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EnemyEffects {
    // Shares (0–1) of the enemies who have an item with the effect.
    pub anti_heal: f64,
    pub shields: f64,
    // Enemies healing from their items: a stat counts fully, a healing passive half.
    pub healers: f64,
    // Shares of the enemies, weighted by how fed they are, who bought penetration.
    pub pen: Penetration,
}

/// `weights` (threat_weights): a fed enemy's penetration counts for more.
pub fn enemy_effects(db: &Db, enemy_items: Option<&EnemyItems>, weights: &JsMap<f64>) -> EnemyEffects {
    let mut out = EnemyEffects { anti_heal: 0.0, shields: 0.0, healers: 0.0, pen: Penetration { armor: 0.0, magic: 0.0 } };
    let Some(entries) = enemy_items.filter(|entries| !entries.is_empty()) else { return out };
    let mut weight = 0.0;
    for (id, ids) in entries.iter() {
        let items = items_of(db, ids.as_deref());
        let w = weights.get(id).copied().filter(|&w| truthy(w)).unwrap_or(1.0);
        let has = |flag: &str| items.iter().any(|item| item.flag(flag));
        weight += w;
        if has("grievous") {
            out.anti_heal += 1.0;
        }
        if has("shieldSelf") {
            out.shields += 1.0;
        }
        if total(&items, "lifesteal") + total(&items, "omnivamp") + total(&items, "hsp") > 0.0 {
            out.healers += 1.0;
        } else if has("healSelf") {
            out.healers += 0.5;
        }
        if total(&items, "armorPen") >= 20.0 || total(&items, "lethality") >= 30.0 {
            out.pen.armor += w;
        }
        if total(&items, "magicPen") >= 20.0 || total(&items, "magicPenFlat") >= 25.0 {
            out.pen.magic += w;
        }
    }
    let n = entries.len() as f64;
    let pen = Penetration { armor: out.pen.armor / weight, magic: out.pen.magic / weight };
    EnemyEffects { anti_heal: out.anti_heal / n, shields: out.shields / n, healers: out.healers / n, pen }
}
