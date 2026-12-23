//! App updates from the GitHub releases through Velopack. What the check found is kept for the
//! download; Velopack keeps the downloaded package for the install, or for the next start
//! (main.rs). Every call blocks on the network or the disk: commands run them off the main
//! thread. All of them fail in a program that Velopack did not install.

use std::sync::{mpsc, Arc, Mutex, MutexGuard};

use velopack::sources::GithubSource;
use velopack::{UpdateCheck, UpdateInfo, UpdateManager};

use crate::error::{Error, Result};

const REPOSITORY: &str = "https://github.com/luansilvadb/lol-diff";

#[derive(Clone, Default)]
pub struct Updater {
    found: Arc<Mutex<Option<Box<UpdateInfo>>>>,
}

fn manager() -> Result<UpdateManager> {
    Ok(UpdateManager::new(GithubSource::new(REPOSITORY, None, false), None, None)?)
}

impl Updater {
    /// The newer version, or None when this one is the latest.
    pub fn check(&self) -> Result<Option<String>> {
        let update = match manager()?.check_for_updates()? {
            UpdateCheck::UpdateAvailable(update) => Some(update),
            UpdateCheck::NoUpdateAvailable | UpdateCheck::RemoteIsEmpty => None,
        };
        let version = update.as_ref().map(|u| u.TargetFullRelease.Version.clone());
        *self.found()? = update;
        Ok(version)
    }

    /// Downloads what the last check found; `on_progress` receives 0–100.
    pub fn download(&self, on_progress: impl Fn(i16) + Send + 'static) -> Result<()> {
        let update = self.found()?.clone().ok_or_else(|| Error::Other("no update to download".into()))?;
        let manager = manager()?;
        let (sender, ticks) = mpsc::channel();
        let forward = std::thread::spawn(move || ticks.into_iter().for_each(on_progress));
        let result = manager.download_updates(&update, Some(sender));
        // The sender went with the download, so the thread ends once every tick is passed on.
        let _ = forward.join();
        Ok(result?)
    }

    fn found(&self) -> Result<MutexGuard<'_, Option<Box<UpdateInfo>>>> {
        self.found.lock().map_err(|e| Error::Other(e.to_string()))
    }
}

/// Starts Velopack's updater, which waits for this program to end, replaces it with the
/// downloaded version and starts that one. The caller must then close the app.
pub fn apply_after_exit() -> Result<()> {
    let manager = manager()?;
    let package = manager.get_update_pending_restart().ok_or_else(|| Error::Other("no downloaded update".into()))?;
    manager.wait_exit_then_apply_updates(package, false, true, Vec::<String>::new())?;
    Ok(())
}
