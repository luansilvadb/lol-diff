//! One computation of the engine. An error or a panic of it is a failure of the database it ran
//! on, never the end of the run, and never a reason to let that database through.

use std::any::Any;
use std::panic::{catch_unwind, AssertUnwindSafe};

use ::engine::EngineError;

fn message(panic: &(dyn Any + Send)) -> &str {
    let literal = panic.downcast_ref::<&str>().copied();
    literal.or_else(|| panic.downcast_ref::<String>().map(String::as_str)).unwrap_or("no message")
}

/// What `task` answers, or why it did not: the engine refused, or panicked.
pub fn guarded<T>(task: impl FnOnce() -> Result<T, EngineError>) -> Result<T, String> {
    // The task only reads the database: a panic leaves nothing half written behind.
    match catch_unwind(AssertUnwindSafe(task)) {
        Ok(answer) => answer.map_err(|error| error.to_string()),
        Err(panic) => Err(format!("the engine panicked: {}", message(panic.as_ref()))),
    }
}
