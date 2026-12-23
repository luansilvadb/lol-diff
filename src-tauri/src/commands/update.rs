//! App update commands for the frontend's AppUpdateService.

use serde::Serialize;
use tauri::ipc::Channel;
use tauri::{AppHandle, State};

use crate::error::Result;
use crate::updater::{self, Updater};

#[derive(Serialize)]
pub struct NewVersion {
    version: String,
}

/// The updater blocks, so it runs neither on the main thread nor on the async runtime's workers.
async fn blocking<T: Send + 'static>(task: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
    tauri::async_runtime::spawn_blocking(task).await?
}

#[tauri::command]
pub async fn update_check(updater: State<'_, Updater>) -> Result<Option<NewVersion>> {
    let updater = updater.inner().clone();
    let version = blocking(move || updater.check()).await?;
    Ok(version.map(|version| NewVersion { version }))
}

#[tauri::command]
pub async fn update_download(updater: State<'_, Updater>, on_progress: Channel<i16>) -> Result<()> {
    let updater = updater.inner().clone();
    blocking(move || updater.download(move |pct| { let _ = on_progress.send(pct); })).await
}

#[tauri::command]
pub async fn update_install(app: AppHandle) -> Result<()> {
    blocking(updater::apply_after_exit).await?;
    // A normal exit: the windows close, and the updater waiting for the process takes over.
    app.exit(0);
    Ok(())
}
