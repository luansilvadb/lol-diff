//! The database for the windows: the base on screen and what is known about it.

use std::sync::Arc;

use gamedata_client::Situation;
use tauri::ipc::Response;
use tauri::State;

use crate::database::{payload, GameData};
use crate::engine::EngineHost;
use crate::error::Result;

/// The whole base in `lang`, or null while there is none. Off the main thread: it reads about a
/// megabyte of files, and nothing of the client runs here.
#[tauri::command(async)]
pub fn database_load(state: State<'_, Arc<GameData>>, engine: State<'_, EngineHost>, lang: String) -> Result<Response> {
    let body = match state.shown() {
        Some(shown) => payload(&shown, &lang, &engine.finished_boots(&shown))?,
        None => "null".to_string(),
    };
    Ok(Response::new(body))
}

#[tauri::command]
pub fn database_status(state: State<'_, Arc<GameData>>) -> Situation {
    state.situation()
}
