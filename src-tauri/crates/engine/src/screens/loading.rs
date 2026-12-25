//! The loading screen: the team notes, the lane opponent's typical keystone and the ally tip to
//! show first.

use serde::{Deserialize, Serialize};

use super::kit::guide_for;
use crate::runes::{EnemyKeystone, GuideEnemy};
use crate::team::{AllyTip, Pick, TeamNotes, TeamQuery};
use crate::{team_notes, Db, EngineError, TextKey, ALLY_RULES};

#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct LoadingRequest {
    pub team: TeamQuery,
    #[serde(default)]
    pub opponent: Option<Pick>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct LoadingAnswer {
    pub notes: TeamNotes,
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

pub fn loading(db: &Db, request: &LoadingRequest) -> Result<LoadingAnswer, EngineError> {
    let notes = team_notes(db, &request.team)?;
    let opponent = request.opponent.as_ref().map(|pick| {
        Some(GuideEnemy { champion_id: pick.champion_id.clone(), role: pick.role.clone(), ..GuideEnemy::default() })
    });
    let guide = guide_for(db, Vec::new(), opponent.into_iter().collect())?;
    let keystone = guide.enemies.into_iter().find(|enemy| enemy.keystone.is_some_and(|id| id != 0.0));
    Ok(LoadingAnswer { headline_tip: headline_tip(&notes.ally_tips), notes, keystone })
}
