//! Why there is no answer. The app cannot survive a panic, so everything it calls says so instead.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// Nobody said which champion is mine, or no sheet describes it.
    NoSheet,
    /// `Stop::pull` was called before the answer was there.
    Stopped,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Problem::NoSheet => "no sheet describes my champion",
            Problem::Stopped => "stopped before there was an answer",
        })
    }
}

impl std::error::Error for Problem {}
