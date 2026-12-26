//! Which table of usual builds, or of pairs, the site holds, and what it was worked out from.

use gamedata::cdn::FileEntry;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableMemory {
    /// Stands for the sheets and the code: another one asks for another table.
    pub made_from: String,
    /// Where it is stored, for as long as a release or a held build has it.
    pub file: FileEntry,
}
