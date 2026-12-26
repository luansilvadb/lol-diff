//! The table of pairs (draft.json): everyone the usual builds are of, and a number for every pair.
//! Whoever of it the database lacks is never suggested, and is another rule's to tell.

use coach::draft::DraftTable;
use gamedata::cdn::codes;
use gamedata::{kit_key, DRAFT_FILE};
use serde::Deserialize;

use super::{Database, Reasons};

pub(super) fn check(db: &Database, reasons: &mut Reasons) {
    let table = match DraftTable::deserialize(&db.draft) {
        Ok(table) => table,
        Err(e) => return reasons.add(codes::UNREADABLE, DRAFT_FILE, format!("{DRAFT_FILE}: {e}")),
    };
    let mut broken = |subject: &str, case: String| reasons.add(codes::BROKEN_TABLE, subject, case);
    if !table.is_whole() {
        broken(DRAFT_FILE, format!("{DRAFT_FILE}: pairs without a number"));
    }
    // A champion without a sheet has nothing to fight with.
    let builds = db.typical["builds"].as_object().into_iter().flatten();
    for (id, lanes) in builds.filter(|(id, _)| db.kits.get(kit_key(id)).is_some()) {
        for lane in lanes.as_object().into_iter().flat_map(|lanes| lanes.keys()) {
            if !table.picks.iter().any(|pick| pick.champion == *id && pick.lane == *lane) {
                broken(&format!("{id} {lane} pairs"), format!("{id} {lane}: a usual build and no pair"));
            }
        }
    }
}
