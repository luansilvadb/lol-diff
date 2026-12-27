//! What the app is told: whether fetching new data is failing and, for the screen shown while there
//! is no data at all, why the last attempt did.

use serde::Serialize;

use crate::Error;

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Situation {
    pub problem: Option<Problem>,
    /// The look or the download failed, and so did the first retry: one stumble is not told.
    pub fetch_failing: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Cause {
    /// The site could not be reached.
    Offline,
    /// It answered with something that cannot be used.
    Server,
    /// This PC could not keep the files.
    Local,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Problem {
    pub cause: Cause,
    pub detail: String,
}

impl Problem {
    pub fn of(error: &Error) -> Self {
        let cause = match error {
            Error::Download { offline: true, .. } => Cause::Offline,
            Error::File { .. } => Cause::Local,
            _ => Cause::Server,
        };
        Self { cause, detail: error.to_string() }
    }
}
