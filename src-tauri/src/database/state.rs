//! What the windows are shown and told: written by the worker thread, read by the commands, which
//! therefore run nothing of the client.

use std::path::PathBuf;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

use gamedata_client::{Keeper, Situation, Status};

/// The base on screen, as plain data.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub dir: PathBuf,
    pub release: u32,
    /// Grows whenever the files on screen change.
    pub revision: u32,
    /// The JSON files its manifest lists.
    pub files: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Published {
    pub shown: Option<Shown>,
    pub situation: Situation,
}

impl Default for Published {
    fn default() -> Self {
        let status = Status { patch: None, release: None, outdated: None };
        Self { shown: None, situation: Situation { status, problem: None } }
    }
}

impl Published {
    pub fn of(keeper: &Keeper) -> Self {
        let shown = keeper.shown().map(|base| Shown {
            dir: base.dir.clone(),
            release: base.release(),
            revision: keeper.revision(),
            files: base.manifest.files.iter().map(|file| file.path.clone()).filter(|path| path.ends_with(".json")).collect(),
        });
        Self { shown, situation: keeper.situation() }
    }
}

#[derive(Debug, Default, PartialEq)]
pub struct Changes {
    pub base: bool,
    pub situation: bool,
}

#[derive(Default)]
pub struct GameData {
    now: Mutex<Published>,
    changed: Condvar,
}

impl GameData {
    fn lock(&self) -> MutexGuard<'_, Published> {
        self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn shown(&self) -> Option<Shown> {
        self.lock().shown.clone()
    }

    /// Waits until what is on screen is no longer `seen`: None is no base at all.
    pub fn after(&self, seen: &Option<Shown>) -> Option<Shown> {
        let now = self.changed.wait_while(self.lock(), |now| now.shown == *seen);
        now.unwrap_or_else(PoisonError::into_inner).shown.clone()
    }

    pub fn situation(&self) -> Situation {
        self.lock().situation.clone()
    }

    pub fn replace(&self, next: Published) -> Changes {
        let mut current = self.lock();
        let changes = Changes { base: current.shown != next.shown, situation: current.situation != next.situation };
        *current = next;
        self.changed.notify_all();
        changes
    }
}
