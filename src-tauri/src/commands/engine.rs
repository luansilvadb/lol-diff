//! What the screens ask the engine, one command per screen. All off the main thread: the first
//! one after a new base reads it.

use std::sync::Arc;

use ::engine::screens::{
    champion_page, draft_board, draft_focus, loading, match_screen, roles, Answered, ChampionAnswer, ChampionRequest,
    DraftBoard, DraftFocus, DraftFocusRequest, DraftRequest, HistoryRequest, LoadingAnswer, LoadingRequest, MatchAnswer,
    MatchRequest, RolesAnswer, RolesRequest,
};
use tauri::State;

use crate::database::GameData;
use crate::engine::EngineHost;
use crate::error::Result;

type Base<'a> = State<'a, Arc<GameData>>;
type Host<'a> = State<'a, EngineHost>;

/// The saved matches, uploaded when they change; the answer is the version requests name.
#[tauri::command(async)]
pub fn engine_history(engine: Host<'_>, request: HistoryRequest) -> u32 {
    engine.history.keep(request.entries)
}

#[tauri::command(async)]
pub fn engine_draft(data: Base<'_>, engine: Host<'_>, request: DraftRequest) -> Result<Answered<DraftBoard>> {
    let history = engine.history.of(request.history)?;
    engine.ask(&data, |db| draft_board(db, &request, &history))
}

#[tauri::command(async)]
pub fn engine_focus(data: Base<'_>, engine: Host<'_>, request: DraftFocusRequest) -> Result<Answered<DraftFocus>> {
    let history = engine.history.of(request.draft.history)?;
    engine.ask(&data, |db| draft_focus(db, &request, &history))
}

#[tauri::command(async)]
pub fn engine_champion(data: Base<'_>, engine: Host<'_>, request: ChampionRequest) -> Result<Answered<ChampionAnswer>> {
    let history = engine.history.of(request.history)?;
    engine.ask(&data, |db| champion_page(db, &request, &history))
}

#[tauri::command(async)]
pub fn engine_match(data: Base<'_>, engine: Host<'_>, request: MatchRequest) -> Result<Answered<MatchAnswer>> {
    let history = engine.history.of(request.history)?;
    engine.ask(&data, |db| match_screen(db, &request, &history))
}

#[tauri::command(async)]
pub fn engine_loading(data: Base<'_>, engine: Host<'_>, request: LoadingRequest) -> Result<Answered<LoadingAnswer>> {
    engine.ask(&data, |db| loading(db, &request))
}

#[tauri::command(async)]
pub fn engine_roles(data: Base<'_>, engine: Host<'_>, request: RolesRequest) -> Result<Answered<RolesAnswer>> {
    engine.ask(&data, |db| Ok(roles(db, &request)))
}
