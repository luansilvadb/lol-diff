//! Running one case: the function by its TypeScript name, its arguments as recorded.

use engine::js::to_json;
use engine::{Db, EngineError};
use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::build_calls;

pub enum Answer {
    // The JSON of the answer.
    Given(String),
    Refused(EngineError),
    Unreadable(String),
}

impl From<serde_json::Error> for Answer {
    fn from(error: serde_json::Error) -> Self {
        Answer::Unreadable(error.to_string())
    }
}

pub fn read<T: DeserializeOwned>(args: &str) -> Result<T, Answer> {
    Ok(serde_json::from_str(args)?)
}

pub fn give<T: Serialize>(value: &T) -> Result<Answer, Answer> {
    Ok(Answer::Given(to_json(value)?))
}

pub fn result<T: Serialize>(value: Result<T, EngineError>) -> Result<Answer, Answer> {
    give(&value.map_err(Answer::Refused)?)
}

pub fn answer(db: &Db, name: &str, args: &str) -> Answer {
    build_calls::call(db, name, args).unwrap_or_else(|failed| failed)
}
