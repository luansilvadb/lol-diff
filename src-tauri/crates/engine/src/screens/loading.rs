//! The loading screen: the team notes, the lane opponent with their typical keystone and the ally
//! tip to show first.

use serde::{Deserialize, Serialize};

use super::kit::guide_for;
use crate::runes::{EnemyKeystone, GuideEnemy};
use crate::team::{AllyTip, Pick, TeamNotes, TeamQuery};
use crate::{team_notes, Db, EngineError, TextKey, ALLY_RULES};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct LoadingRequest {
    pub team: TeamQuery,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct LoadingAnswer {
    pub notes: TeamNotes,
    // Which of the enemies holds the player's lane, as an index into the request's list.
    pub opponent: Option<usize>,
    pub keystone: Option<EnemyKeystone>,
    #[cfg_attr(test, ts(type = "TextKey | null"))]
    pub headline_tip: Option<TextKey>,
}

// The place of a tip's rule among the ally rules, which are listed in priority order.
fn priority(tip: &TextKey) -> usize {
    ALLY_RULES.iter().position(|(key, _)| *key == tip.key).unwrap_or(ALLY_RULES.len())
}

/// The tip to show first: the one whose rule ranks highest among all allies.
pub fn headline_tip(allies: &[AllyTip]) -> Option<TextKey> {
    allies.iter().flat_map(|ally| &ally.tips).min_by_key(|tip| priority(tip)).cloned()
}

// The lane is the one the client gave: nobody is guessed into it, and without the player's there
// is no opponent.
fn lane_opponent(team: &TeamQuery) -> Option<(usize, &Pick)> {
    let role = team.me.value().and_then(|me| me.role.value()).filter(|role| !role.is_empty())?;
    let enemies = team.enemies.value()?.iter().enumerate();
    enemies.filter_map(|(index, seat)| Some((index, seat.as_ref()?))).find(|(_, seat)| seat.role.value() == Some(role))
}

pub fn loading(db: &Db, request: &LoadingRequest) -> Result<LoadingAnswer, EngineError> {
    let notes = team_notes(db, &request.team)?;
    let opponent = lane_opponent(&request.team);
    let asked = opponent.map(|(_, pick)| {
        Some(GuideEnemy { champion_id: pick.champion_id.clone(), role: pick.role.clone(), ..GuideEnemy::default() })
    });
    let guide = guide_for(db, Vec::new(), asked.into_iter().collect())?;
    let keystone = guide.enemies.into_iter().find(|enemy| enemy.keystone.is_some_and(|id| id != 0.0));
    let opponent = opponent.map(|(index, _)| index);
    Ok(LoadingAnswer { headline_tip: headline_tip(&notes.ally_tips), notes, opponent, keystone })
}
