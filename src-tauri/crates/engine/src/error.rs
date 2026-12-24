//! What the engine refuses to answer. The TypeScript engine throws in the same cases.

use serde::{Serialize, Serializer};

#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum EngineError {
    #[error("Unknown champion {0}")]
    UnknownChampion(String),
    #[error("Unknown item {0}")]
    UnknownItem(u32),
    // A list the answer needs came as null.
    #[error("The request has no value for {0}")]
    MissingValue(&'static str),
    #[error("The rune trees of the database lack the rows a page needs")]
    IncompleteRunes,
    #[error("The recipe of item {0} contains itself or is too deep")]
    RecipeTooDeep(u32),
}

impl Serialize for EngineError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}
