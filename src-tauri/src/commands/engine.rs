//! What the screens ask the engine, one command per screen. All off the main thread: the first
//! one after a new base reads it.

use std::sync::Arc;

use ::engine::screens::{
    champion_page, draft_board, draft_focus, loading, match_screen, roles, Answered, ChampionAnswer, ChampionRequest, DraftBoard,
    DraftFocus, DraftFocusRequest, DraftRequest, LoadingAnswer, LoadingRequest, MatchAnswer, MatchRequest,
    RolesAnswer, RolesRequest,
};
use tauri::State;

use crate::database::GameData;
use crate::engine::EngineHost;
use crate::error::Result;

type Base<'a> = State<'a, Arc<GameData>>;
type Host<'a> = State<'a, EngineHost>;

#[tauri::command(async)]
pub fn engine_draft(data: Base<'_>, engine: Host<'_>, request: DraftRequest) -> Result<Answered<DraftBoard>> {
    engine.ask(&data, |db| Ok(draft_board(db, &request)))
}

#[tauri::command(async)]
pub fn engine_focus(data: Base<'_>, engine: Host<'_>, request: DraftFocusRequest) -> Result<Answered<DraftFocus>> {
    engine.ask(&data, |db| Ok(draft_focus(db, &request)))
}

#[tauri::command(async)]
pub fn engine_champion(data: Base<'_>, engine: Host<'_>, request: ChampionRequest) -> Result<Answered<ChampionAnswer>> {
    engine.ask(&data, |db| Ok(champion_page(db, &request)))
}

#[tauri::command(async)]
pub fn engine_match(data: Base<'_>, engine: Host<'_>, request: MatchRequest) -> Result<Answered<MatchAnswer>> {
    engine.ask(&data, |db| match_screen(db, &request))
}

#[tauri::command(async)]
pub fn engine_loading(data: Base<'_>, engine: Host<'_>, request: LoadingRequest) -> Result<Answered<LoadingAnswer>> {
    engine.ask(&data, |_| Ok(loading(&request)))
}

#[tauri::command(async)]
pub fn engine_roles(data: Base<'_>, engine: Host<'_>, request: RolesRequest) -> Result<Answered<RolesAnswer>> {
    engine.ask(&data, |db| Ok(roles(db, &request)))
}
