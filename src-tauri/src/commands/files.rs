//! File commands for the frontend's Storage. Paths are relative to the app data folder.

use tauri::State;

use crate::error::Result;
use crate::storage::files;
use crate::storage::paths::DataPaths;

#[tauri::command]
pub fn data_read_text(paths: State<'_, DataPaths>, path: String) -> Result<Option<String>> {
    files::read_text(&paths.data(&path)?)
}

#[tauri::command]
pub fn data_write_text(paths: State<'_, DataPaths>, path: String, text: String) -> Result<()> {
    files::write_text(&paths.data(&path)?, &text)
}

#[tauri::command]
pub fn data_exists(paths: State<'_, DataPaths>, path: String) -> Result<bool> {
    Ok(paths.data(&path)?.exists())
}

#[tauri::command]
pub fn data_rename(paths: State<'_, DataPaths>, from: String, to: String) -> Result<()> {
    files::rename(&paths.data(&from)?, &paths.data(&to)?)
}

#[tauri::command]
pub fn data_remove(paths: State<'_, DataPaths>, path: String) -> Result<()> {
    files::remove(&paths.unlinked(&path)?)
}

#[tauri::command]
pub fn data_list(paths: State<'_, DataPaths>, path: String) -> Result<Vec<String>> {
    files::list(&paths.data(&path)?)
}

#[tauri::command]
pub fn data_modified(paths: State<'_, DataPaths>, path: String) -> Result<Option<f64>> {
    Ok(files::modified_ms(&paths.data(&path)?))
}
