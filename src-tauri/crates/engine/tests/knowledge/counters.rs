//! The curated counter lists.

use engine::knowledge::COUNTERS;

use crate::common::db;

#[test]
fn knowledge_base_uses_valid_data_dragon_ids() {
    let db = db();
    let named = COUNTERS.iter().flat_map(|(id, list)| [*id].into_iter().chain(list.iter().copied()));
    let unknown: Vec<&str> = named.filter(|id| db.champion(id).is_none()).collect();
    assert_eq!(unknown, Vec::<&str>::new());
}
