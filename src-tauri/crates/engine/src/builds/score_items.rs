//! What each legendary item is worth to a champion on its own in one request: stats, effects,
//! proven core and the player's history. The situational value is kept apart, because how much
//! it counts depends on the moment the build is picked for.

use gamedata::{Champion, Item};
use serde::Serialize;

use super::item_effects::effect_score;
use super::item_scoring::{base_score, core_bonus};
use super::situational::{situational, SituationalReason};
use super::weights::weight;
use crate::attributes::ItemNumbers;
use crate::history::{item_lessons, Context};
use crate::js::or_zero;
use crate::{BuildRequest, Db, EngineError, ItemStyle, TextKey, Threats};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Scored<'a> {
    #[serde(skip)]
    pub item: &'a Item,
    pub base: f64,
    pub top: Vec<String>,
    pub sit: Vec<SituationalReason>,
    pub learned: Vec<TextKey>,
    pub sit_score: f64,
}

pub fn score_items<'a>(
    db: &'a Db,
    champ: &Champion,
    cls: ItemStyle,
    t: &Threats,
    req: &BuildRequest,
) -> Result<Vec<Scored<'a>>, EngineError> {
    let context = Context {
        enemy_id: req.enemy_id.value().map(String::as_str).filter(|id| !id.is_empty()),
        enemy_ids: req.enemy_ids.value().map_or(&[], Vec::as_slice),
    };
    let lessons = item_lessons(req.history.value().map(Vec::as_slice), &req.champion_id, &context)?;
    let score = |item: &'a Item| {
        let (stats, top) = base_score(item, cls, champ);
        let sit = situational(item, cls, t);
        let lesson = lessons.get(&item.id.to_string());
        // The player's own results with this champion in similar matches nudge item values.
        let learned = lesson.filter(|l| l.bonus.abs() >= 0.1).map(|l| {
            let key = if l.bonus > 0.0 { "build.historyWin" } else { "build.historyLoss" };
            TextKey::with(key, [("wins", f64::from(l.wins).into()), ("games", f64::from(l.games).into())])
        });
        // Heal and shield power and mana regeneration mark an enchanter's item: its effects serve allies.
        let supports = item.gives("hsp") || item.gives("manaRegen");
        let for_allies = if cls != ItemStyle::Enchanter && supports { 1.5 } else { 0.0 };
        // Crit chance is paid for and unused by a style that does not build crit.
        let wasted = if or_zero(weight(cls, "crit")) < 0.5 && item.features.stats.contains_key("crit") { 1.0 } else { 0.0 };
        let effects = effect_score(item, cls).0;
        let base = stats + effects + core_bonus(item, cls) + lesson.map_or(0.0, |l| l.bonus) - for_allies - wasted;
        let sit_score = sit.iter().fold(0.0, |s, r| s + r.v);
        Scored { item, base, top, sit, learned: learned.into_iter().collect(), sit_score }
    };
    Ok(db.items().iter().filter(|i| i.category == "legendary").map(score).collect())
}
