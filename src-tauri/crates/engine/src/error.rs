//! What the engine refuses to answer.

use serde::{Serialize, Serializer};

#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum EngineError {
    #[error("Unknown champion {0}")]
    UnknownChampion(String),
    #[error("Unknown item {0}")]
    UnknownItem(u32),
    #[error("The recipe of item {0} contains itself or is too deep")]
    RecipeTooDeep(u32),
}

impl Serialize for EngineError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}
