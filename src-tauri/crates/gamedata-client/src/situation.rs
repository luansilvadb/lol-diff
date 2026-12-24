//! What the app is told: the status next to the patch and, for the screen shown while there is no
//! data at all, why the last attempt failed.

use serde::Serialize;

use crate::{Error, Status};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Situation {
    #[serde(flatten)]
    pub status: Status,
    pub problem: Option<Problem>,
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
