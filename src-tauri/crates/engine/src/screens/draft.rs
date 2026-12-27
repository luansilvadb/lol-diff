//! The champion select screen, in two answers: the board (opponent and candidates), from which
//! the screen chooses its champion in focus, and then everything about that champion.

use serde::{Deserialize, Serialize};

use super::draft_request::DraftRequest;
use super::kit::{lane_kit, KitAnswer};
use crate::plan::Plan;
use crate::{pick_of, suggest_counters, BuildRequest, CounterPick, Db, EngineError, LearningEntry};

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct DraftBoard {
    pub opponent: Option<String>,
    // Every champion for the player's role, best first.
    pub all: Vec<CounterPick>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct DraftFocusRequest {
    pub draft: DraftRequest,
    // The champion the screen is about.
    #[serde(default)]
    pub focus: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct DraftFocus {
    // The score and reasons of the champion in focus.
    pub pick: Option<CounterPick>,
    #[serde(flatten)]
    pub setup: KitAnswer,
}

pub fn draft_board(db: &Db, request: &DraftRequest, history: &[Option<LearningEntry>]) -> Result<DraftBoard, EngineError> {
    let opponent = request.opponent(db);
    let all = suggest_counters(db, &request.counters(history, opponent.as_deref()))?;
    Ok(DraftBoard { all, opponent })
}

/// `plan`: what the champion in focus is to buy, as far as it is worked out.
pub fn draft_focus(
    db: &Db, request: &DraftFocusRequest, history: &[Option<LearningEntry>], plan: Option<&Plan>,
) -> Result<DraftFocus, EngineError> {
    let draft = &request.draft;
    let opponent = draft.opponent(db);
    let focus = request.focus.as_deref().filter(|id| !id.is_empty());
    let pick = match focus {
        Some(focus) => pick_of(db, &draft.counters(history, opponent.as_deref()), focus)?,
        None => None,
    };
    let setup = focus.map(|focus| {
        let build = BuildRequest {
            champion_id: focus.to_string(),
            enemy_id: opponent.clone(),
            role: Some(draft.my_role.clone()),
        };
        lane_kit(db, &build, plan)
    });
    Ok(DraftFocus { pick, setup: setup.unwrap_or_else(KitAnswer::nothing) })
}
