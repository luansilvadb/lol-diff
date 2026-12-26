//! What the engine was working on when it failed, kept in files for looking into later:
//! `cargo run -p engine --example ask -- <file>` works one out again. Nothing leaves this computer,
//! and nothing in the files says who was playing.
//!
//! A failure here is a panic of the engine. It ends that work and nothing else, which is why the
//! app is built with `panic = "unwind"`. An overflowing stack still closes the app.

use std::any::Any;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::{Mutex, Once, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use ::engine::plan::ItemQuestion;
use ::engine::screens::{ScreenRequest, WhyRequest};
use serde::Serialize;

use crate::error::Result;
use crate::storage::files;

pub const FOLDER: &str = "failures";
const KEPT: usize = 20;

// What the last panics said, and where in the code: whoever catches one is not told. Two screens may
// fail at once, and every thread of a piece of work; those nobody catches here are not to pile up.
static SAID: Mutex<Vec<String>> = Mutex::new(Vec::new());
const HEARD: usize = 64;
static LISTENING: Once = Once::new();

fn listen() {
    LISTENING.call_once(|| {
        let usual = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |panic| {
            let mut said = SAID.lock().unwrap_or_else(PoisonError::into_inner);
            said.push(panic.to_string());
            let old = said.len().saturating_sub(HEARD);
            said.drain(..old);
            drop(said);
            usual(panic);
        }));
    });
}

fn message(panic: &(dyn Any + Send)) -> &str {
    let text = panic.downcast_ref::<String>().map(String::as_str);
    text.or_else(|| panic.downcast_ref::<&str>().copied()).unwrap_or_default()
}

/// `work`, or what it said when it failed. What it was changing is not looked at again: every
/// piece of work starts from copies of its own.
pub fn caught<T>(work: impl FnOnce() -> T) -> std::result::Result<T, String> {
    listen();
    catch_unwind(AssertUnwindSafe(work)).map_err(|panic| {
        let mut said = SAID.lock().unwrap_or_else(PoisonError::into_inner);
        let own = said.iter().rposition(|one| one.ends_with(message(&*panic)));
        own.map(|at| said.remove(at)).unwrap_or_default()
    })
}

/// What was being worked out: of a recommendation, its question; of a "?" card, its request; of the
/// rest of a screen, what the screen asked, with the question of its recommendation if it has one.
#[derive(Default, Serialize)]
pub struct Situation<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question: Option<&'a ItemQuestion>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<&'a WhyRequest>,
    #[serde(flatten)]
    pub screen: Option<ScreenRequest>,
}

#[derive(Serialize)]
struct Base {
    release: u32,
    revision: u32,
}

#[derive(Serialize)]
struct Failure<'a> {
    app: &'a str,
    base: Base,
    error: &'a str,
    #[serde(flatten)]
    situation: Situation<'a>,
}

/// The folder of the files; nothing is kept without one.
#[derive(Default)]
pub struct Failures {
    folder: Option<PathBuf>,
    app: String,
}

impl Failures {
    pub fn new(folder: PathBuf, app: String) -> Self {
        Failures { folder: Some(folder), app }
    }

    /// A folder that cannot be written loses the file and nothing else.
    pub fn keep(&self, (release, revision): (u32, u32), error: &str, situation: Situation) {
        // Here and not where it is asked: no failure can forget it.
        let situation = Situation { screen: situation.screen.map(ScreenRequest::nameless), ..situation };
        let failure = Failure { app: &self.app, base: Base { release, revision }, error, situation };
        if let Err(error) = self.write(&failure) {
            eprintln!("the failure was not kept: {error}");
        }
    }

    fn write(&self, failure: &Failure) -> Result<()> {
        let Some(folder) = &self.folder else { return Ok(()) };
        // Two may fail in the same thousandth of a second, and would be one file.
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
        files::write_text(&folder.join(format!("{now}.json")), &serde_json::to_string(failure)?)?;
        // Named by the time, so the oldest come first.
        let mut all = files::list(folder)?;
        all.sort_unstable();
        for old in all.iter().take(all.len().saturating_sub(KEPT)) {
            files::remove(&folder.join(old))?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "tests/failures.rs"]
mod tests;
