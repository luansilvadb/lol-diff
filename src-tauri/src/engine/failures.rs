//! What the engine was working on when it failed, kept in files for looking into later:
//! `cargo run -p engine --example ask -- <file>` works one out again. Nothing leaves this computer.
//!
//! A failure here is a panic of the engine. It ends that work and nothing else, which is why the
//! app is built with `panic = "unwind"`. An overflowing stack still closes the app.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::{Mutex, Once, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use ::engine::plan::ItemQuestion;
use ::engine::screens::WhyRequest;
use serde::Serialize;

use crate::error::Result;
use crate::storage::files;

pub const FOLDER: &str = "failures";
const KEPT: usize = 20;

// What the last panic said, and where in the code: whoever catches it is not told.
static SAID: Mutex<Option<String>> = Mutex::new(None);
static LISTENING: Once = Once::new();

fn listen() {
    LISTENING.call_once(|| {
        let usual = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |panic| {
            *SAID.lock().unwrap_or_else(PoisonError::into_inner) = Some(panic.to_string());
            usual(panic);
        }));
    });
}

/// `work`, or what it said when it failed. What it was changing is not looked at again: every
/// piece of work starts from copies of its own.
pub fn caught<T>(work: impl FnOnce() -> T) -> std::result::Result<T, String> {
    listen();
    let said = || SAID.lock().unwrap_or_else(PoisonError::into_inner).take();
    catch_unwind(AssertUnwindSafe(work)).map_err(|_| said().unwrap_or_default())
}

/// What was being worked out: of a recommendation, its question; of a "?" card, its request.
#[derive(Default, Serialize)]
pub struct Situation<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question: Option<&'a ItemQuestion>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<&'a WhyRequest>,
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
        let failure = Failure { app: &self.app, base: Base { release, revision }, error, situation };
        if let Err(error) = self.write(&failure) {
            eprintln!("the failure was not kept: {error}");
        }
    }

    fn write(&self, failure: &Failure) -> Result<()> {
        let Some(folder) = &self.folder else { return Ok(()) };
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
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
