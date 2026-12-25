//! The champion select screen, in two answers: the board (opponent and candidates), from which
//! the screen chooses its champion in focus, and then everything about that champion.

use serde::{Deserialize, Serialize};

use super::client_pages::ReadPages;
use super::draft_request::{DraftRequest, DraftSeat};
use super::kit::{lane_kit, KitAnswer};
use crate::plan::Plan;
use crate::team::{Brief, TeamNotes};
use crate::{
    champion_brief, suggest_counters, team_notes, BuildRequest, CounterPick, Db, EngineError, Field, JsMap, LearningEntry,
};

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct DraftBoard {
    pub opponent: Option<String>,
    // Every champion for the player's role, best first.
    pub all: Vec<CounterPick>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct DraftFocusRequest {
    pub draft: DraftRequest,
    // The champion the screen is about.
    #[serde(default)]
    pub focus: Option<String>,
    // The player's own champion, picked or intended.
    #[serde(default)]
    pub mine: Option<String>,
    #[serde(default)]
    #[cfg_attr(test, ts(type = "Record<string, ClientPage[]> | null"))]
    pub pages: ReadPages,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct DraftFocus {
    // The score and reasons of the champion in focus.
    pub pick: Option<CounterPick>,
    pub notes: TeamNotes,
    // What each champion on screen does in a fight.
    #[cfg_attr(test, ts(type = "Record<string, Brief | null>"))]
    pub briefs: JsMap<Option<Brief>>,
    #[serde(flatten)]
    pub setup: KitAnswer,
}

pub fn draft_board(db: &Db, request: &DraftRequest, history: &[Option<LearningEntry>]) -> Result<DraftBoard, EngineError> {
    let opponent = request.opponent(db);
    let query = request.counters(db, history, opponent.as_deref(), Some(&request.my_role), request.live);
    Ok(DraftBoard { all: suggest_counters(db, &query)?, opponent })
}

// A champion outside the candidates (another lane, not on the account) is scored on its own.
fn pick_of(
    db: &Db, request: &DraftRequest, history: &[Option<LearningEntry>], opponent: Option<&str>, focus: &str,
) -> Result<Option<CounterPick>, EngineError> {
    let find = |all: Vec<CounterPick>| all.into_iter().find(|pick| pick.id == focus);
    let candidates = request.counters(db, history, opponent, Some(&request.my_role), request.live);
    if let Some(pick) = find(suggest_counters(db, &candidates)?) {
        return Ok(Some(pick));
    }
    Ok(find(suggest_counters(db, &request.counters(db, history, opponent, None, false))?))
}

fn briefs(db: &Db, seats: &[&[DraftSeat]], focus: Option<&str>) -> JsMap<Option<Brief>> {
    let seated = seats.iter().flat_map(|team| team.iter()).filter_map(|seat| seat.champion_id.as_deref());
    let brief = |champion: &gamedata::Champion| (champion.id.clone(), champion_brief(Some(champion)));
    seated.chain(focus).filter_map(|id| db.champion(id)).map(brief).collect()
}

/// `plan`: what the champion in focus is to buy, as far as it is worked out.
pub fn draft_focus(
    db: &Db, request: &DraftFocusRequest, history: &[Option<LearningEntry>], plan: Option<&Plan>,
) -> Result<DraftFocus, EngineError> {
    let draft = &request.draft;
    let opponent = draft.opponent(db);
    let focus = request.focus.as_deref().filter(|id| !id.is_empty());
    let pick = match focus {
        Some(focus) => pick_of(db, draft, history, opponent.as_deref(), focus)?,
        None => None,
    };
    // Set by hand, the notes are written for the player's champion; live, for the one in focus.
    let notes = team_notes(db, &draft.team(if draft.live { focus } else { request.mine.as_deref() }))?;
    let setup = focus.map(|focus| {
        let build = BuildRequest {
            champion_id: focus.to_string(),
            enemy_id: Field::from(opponent.clone()),
            enemy_ids: Field::Value(draft.enemy_ids()),
            role: Field::Value(draft.my_role.clone()),
            ..BuildRequest::default()
        };
        lane_kit(db, &build, &request.pages, plan)
    });
    let briefs = briefs(db, &[&draft.allies, &draft.enemies], focus);
    Ok(DraftFocus { pick, notes, briefs, setup: setup.unwrap_or_else(KitAnswer::nothing) })
}
