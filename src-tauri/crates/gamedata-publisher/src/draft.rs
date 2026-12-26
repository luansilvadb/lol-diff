//! The table of pairs (draft.json), used again for as long as the usual builds it is worked out
//! from, the sheets and the code stay the same.

use gamedata::DRAFT_FILE;
use gamedata_builder::typical::Sources;
use gamedata_builder::Result;

use crate::files::sha256;
use crate::state::TableMemory;
use crate::{typical, Env};

/// The table of these files, from the site when `known` is of the same ones, and what to remember
/// of it. `usual` is the table of usual builds.
pub(crate) fn reused(
    env: &Env,
    id: &str,
    known: Option<&TableMemory>,
    files: &Sources,
    usual: &[u8],
) -> Result<(Vec<u8>, TableMemory)> {
    let made_from = sha256(format!("{}\n{}", typical::made_from(id, files)?, sha256(usual)).as_bytes());
    let bytes = match typical::stored(env, &made_from, known) {
        Some(bytes) => {
            (env.progress)("the pairs of champions are those worked out before");
            bytes
        }
        None => env.table.pairs(files, usual)?,
    };
    let memory = typical::memory(made_from, DRAFT_FILE, &bytes);
    Ok((bytes, memory))
}
