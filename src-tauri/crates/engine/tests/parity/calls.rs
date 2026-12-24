//! Running one case: the function by its TypeScript name, its arguments as recorded.

use engine::js::to_json;
use engine::{Db, EngineError};
use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::{build_calls, knowledge_calls, step_calls};

pub enum Answer {
    // The JSON of the answer and, for the request types of the API, the request written back.
    Given { json: String, request: Option<String> },
    Refused(EngineError),
    Unreadable(String),
    // Whether a curated table matches.
    Known(bool),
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
    Ok(Answer::Given { json: to_json(value)?, request: None })
}

pub fn result<T: Serialize>(value: Result<T, EngineError>) -> Result<Answer, Answer> {
    give(&value.map_err(Answer::Refused)?)
}

// Also writes the request back, to check the struct reads and writes TypeScript's JSON.
pub fn request<R: DeserializeOwned + Serialize, T: Serialize>(
    args: &str,
    run: impl FnOnce(&R) -> Result<T, EngineError>,
) -> Result<Answer, Answer> {
    let parsed: R = read(args)?;
    let json = to_json(&run(&parsed).map_err(Answer::Refused)?)?;
    Ok(Answer::Given { json, request: Some(to_json(&parsed)?) })
}

/// `expected` is only read for the curated tables, which compare as values.
pub fn answer(db: &Db, name: &str, args: &str, expected: &str) -> Answer {
    let answered = match name {
        "knowledge" => return knowledge_calls::check(args, expected),
        "recommendBuild" | "suggestCounters" | "championMatchups" | "closestPage" | "runeGuide" | "teamNotes"
        | "championBrief" | "nextPurchase" | "planItem" | "isFinishedBoots" | "nextSkill" | "allyTips" | "inferRoles"
        | "itemLessons" | "championRecord" | "counterNudge" => build_calls::call(db, name, args),
        _ => step_calls::call(db, name, args),
    };
    answered.unwrap_or_else(|failed| failed)
}
