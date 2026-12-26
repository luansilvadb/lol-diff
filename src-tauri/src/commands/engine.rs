//! What the screens ask the engine, one command per screen. All off the main thread: the first
//! one after a new base reads it. The three that recommend items are asked more than once, each time
//! for more of the answer: what is there at once, what to bring, what to buy, and why each item.

use std::sync::Arc;

use ::engine::plan::{draft_question, lane_question};
use ::engine::screens::{
    champion_page, draft_board, draft_focus, loading, match_screen, roles, Answered, Asker, ChampionAnswer, ChampionRequest,
    DraftBoard, DraftFocus, DraftFocusRequest, DraftRequest, HistoryRequest, LoadingAnswer, LoadingRequest, MatchAnswer,
    MatchRequest, Progress, RolesAnswer, RolesRequest, ScreenRequest, WhyCard, WhyRequest,
};
use tauri::{AppHandle, Manager, State};

use crate::database::GameData;
use crate::engine::EngineHost;
use crate::error::{Error, Result};

type Base<'a> = State<'a, Arc<GameData>>;
type Host<'a> = State<'a, EngineHost>;

/// Runs `answer` on a thread that may wait: the items take a second or two, and their turn.
async fn waiting<T: Send + 'static>(
    app: AppHandle, answer: impl FnOnce(&EngineHost, &GameData) -> Result<T> + Send + 'static,
) -> Result<T> {
    let run = move || answer(&app.state::<EngineHost>(), &app.state::<Arc<GameData>>());
    tauri::async_runtime::spawn_blocking(run).await.map_err(|e| Error::NoAnswer(e.to_string()))?
}

/// The saved matches, uploaded when they change; the answer is the version requests name.
#[tauri::command(async)]
pub fn engine_history(engine: Host<'_>, request: HistoryRequest) -> u32 {
    engine.history.keep(request.entries)
}

#[tauri::command(async)]
pub fn engine_draft(data: Base<'_>, engine: Host<'_>, request: DraftRequest) -> Result<Answered<DraftBoard>> {
    let history = engine.history.of(request.history)?;
    let asked = || ScreenRequest::Draft { request: request.clone(), history: history.to_vec() };
    engine.ask(&data, asked, |db| draft_board(db, &request, &history))
}

#[tauri::command]
pub async fn engine_focus(
    app: AppHandle, request: DraftFocusRequest, items: Progress, by: Asker,
) -> Result<Answered<DraftFocus>> {
    waiting(app, move |engine, data| {
        let history = engine.history.of(request.draft.history)?;
        let asked = || ScreenRequest::Focus { request: request.clone(), history: history.to_vec() };
        let question = |db: &_| draft_question(db, &request);
        engine.ask_items(data, asked, question, by, items, |db, plan| draft_focus(db, &request, &history, plan))
    })
    .await
}

#[tauri::command]
pub async fn engine_champion(app: AppHandle, request: ChampionRequest, items: Progress) -> Result<Answered<ChampionAnswer>> {
    waiting(app, move |engine, data| {
        let asked = || ScreenRequest::Champion(request.clone());
        let question = |db: &_| Some(lane_question(db, &request));
        engine.ask_items(data, asked, question, Asker::Page, items, |db, plan| champion_page(db, &request, plan))
    })
    .await
}

#[tauri::command]
pub async fn engine_match(app: AppHandle, request: MatchRequest, items: Progress) -> Result<Answered<MatchAnswer>> {
    waiting(app, move |engine, data| engine.ask_match(data, &request, items, |db, plan| match_screen(db, &request, plan))).await
}

/// What a "?" opens: asked first for what is known already, and then for all of it.
#[tauri::command]
pub async fn engine_why(app: AppHandle, request: WhyRequest, whole: bool) -> Result<Answered<WhyCard>> {
    waiting(app, move |engine, data| engine.why(data, &request, whole)).await
}

#[tauri::command(async)]
pub fn engine_loading(data: Base<'_>, engine: Host<'_>, request: LoadingRequest) -> Result<Answered<LoadingAnswer>> {
    engine.ask(&data, || ScreenRequest::Loading(request.clone()), |db| loading(db, &request))
}

#[tauri::command(async)]
pub fn engine_roles(data: Base<'_>, engine: Host<'_>, request: RolesRequest) -> Result<Answered<RolesAnswer>> {
    engine.ask(&data, || ScreenRequest::Roles(request.clone()), |db| Ok(roles(db, &request)))
}
