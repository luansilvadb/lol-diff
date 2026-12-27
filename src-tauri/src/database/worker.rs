//! The thread that owns the client. A plain one: everything of the client blocks, and reqwest's
//! blocking client panics inside an async runtime.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::sync::Arc;
use std::thread;

use gamedata_client::{HttpFetch, Keeper};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use super::state::{GameData, Published};
use super::{legacy, source};

const BASE_EVENT: &str = "database://changed";
const STATUS_EVENT: &str = "database://status";

#[derive(Clone, Serialize)]
struct BaseChanged {
    release: Option<u32>,
    revision: Option<u32>,
}

/// Returns once old releases are gone and there is something to show, if anything: the windows
/// are created after that.
pub fn start(app: AppHandle, root: PathBuf, bundled: PathBuf) -> Arc<GameData> {
    let state = Arc::new(GameData::default());
    let (ready, opened) = mpsc::channel();
    let shared = state.clone();
    thread::spawn(move || run(&app, &shared, &root, bundled, ready));
    let _ = opened.recv();
    state
}

fn run(app: &AppHandle, state: &GameData, root: &Path, bundled: PathBuf, ready: Sender<()>) {
    let mut keeper = Keeper::open(source::bases(root, bundled));
    publish(app, state, &keeper);
    let _ = ready.send(());
    let fetch = match HttpFetch::new(&source::url()) {
        Ok(fetch) => fetch,
        Err(error) => return eprintln!("game data: {error}"),
    };
    loop {
        keeper.mend(&fetch);
        if let Some(error) = keeper.unmended() {
            eprintln!("game data: {error}");
        }
        publish(app, state, &keeper);
        let wait = keeper.look(&fetch);
        if let Some(problem) = keeper.situation().problem {
            eprintln!("game data: {}", problem.detail);
        }
        publish(app, state, &keeper);
        if keeper.shown().is_some() {
            legacy::remove(root);
        }
        thread::sleep(source::limit(wait));
    }
}

/// Both windows hear of what changed, and only of that.
fn publish(app: &AppHandle, state: &GameData, keeper: &Keeper) {
    let next = Published::of(keeper);
    let changes = state.replace(next.clone());
    if changes.base {
        let shown = next.shown.as_ref();
        let _ = app.emit(BASE_EVENT, BaseChanged { release: shown.map(|base| base.release), revision: shown.map(|base| base.revision) });
    }
    if changes.situation {
        let _ = app.emit(STATUS_EVENT, next.situation);
    }
}
