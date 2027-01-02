//! The champion select screen, in two answers: the board (opponent and candidates), from which
//! the screen chooses its champion in focus, and then everything about that champion.

use serde::{Deserialize, Serialize};

use super::draft_request::DraftRequest;
use super::asked::draft_match;
use super::kit::{kit, KitAnswer};
use crate::{pick_of, suggest_counters, CounterPick, Db, EngineError, LearningEntry};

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
    let all = suggest_counters(db, &request.counters(history, opponent.clone()))?;
    Ok(DraftBoard { all, opponent })
}

pub fn draft_focus(
    db: &Db, request: &DraftFocusRequest, history: &[Option<LearningEntry>],
) -> Result<DraftFocus, EngineError> {
    let Some(focus) = request.focus.as_deref().filter(|id| !id.is_empty()) else {
        return Ok(DraftFocus { pick: None, setup: KitAnswer::default() });
    };
    let opponent = request.draft.opponent(db);
    let pick = pick_of(db, &request.draft.counters(history, opponent), focus)?;
    Ok(DraftFocus { pick, setup: kit(db, &draft_match(db, request, focus)) })
}
