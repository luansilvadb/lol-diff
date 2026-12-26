//! The table of pairs (draft.json): what every two champions come to with and against each other,
//! by the usual builds. The champion select screen reads its suggestions off it at once.

use coach::draft::measure;

use crate::typical::Sources;
use crate::Result;

/// Fights every pair, which takes a minute or two. `typical` is the table of usual builds.
pub fn make(files: &Sources, typical: &[u8], threads: usize) -> Result<Vec<u8>> {
    let (sheets, _) = files.sheets()?;
    let table = measure(&sheets, &serde_json::from_slice(typical)?, threads);
    Ok(serde_json::to_vec(&table)?)
}
