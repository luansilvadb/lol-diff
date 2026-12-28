//! What differs from the published database, and which differences hold it back.

use std::collections::HashSet;

use gamedata::cdn::codes;

use super::jumps::number_changes;
use super::{coverage, sheets, texts, zeroed, Database, Reasons, Verdict};
use crate::engine::EngineReport;
use crate::limits::{MAX_BUILDS_CHANGED, MAX_CHAMPIONS_WITH_EMPTIED_TEXTS, MAX_ITEMS_REMOVED};

fn share(part: usize, whole: usize) -> f64 {
    part as f64 / whole.max(1) as f64
}

/// What can be said of a database with none published before it.
pub(super) fn first(db: &Database) -> Verdict {
    let mut reasons = Reasons::default();
    zeroed::check(None, db, &mut reasons);
    // Says how much of the database is there, which needs nothing to compare with.
    sheets::check(None, db, true, &mut reasons);
    Verdict { problems: reasons.problems(), change: reasons.finish(), ..Verdict::default() }
}

pub(super) fn compare(published: &Database, db: &Database, engine: &EngineReport, same_reading: bool) -> Verdict {
    let mut reasons = Reasons::default();
    let ids: HashSet<u32> = db.items.iter().map(|item| item.id).collect();
    let removed: Vec<_> = published.items.iter().filter(|item| !ids.contains(&item.id)).collect();
    if share(removed.len(), published.items.len()) > MAX_ITEMS_REMOVED {
        for item in &removed {
            let case = format!("{} ({})", item.name_en, item.id);
            reasons.add(codes::ITEMS_REMOVED, format!("item {}", item.id), case);
        }
    }
    let numbers = number_changes(published, db);
    for change in numbers.iter().filter(|change| change.jumps()) {
        reasons.add(codes::NUMBER_JUMP, &change.subject, change.to_string());
    }
    let emptied = texts::emptied(published, db);
    if share(emptied.len(), db.champions.len()) > MAX_CHAMPIONS_WITH_EMPTIED_TEXTS {
        for id in &emptied {
            reasons.add(codes::TEXTS_EMPTIED, id, id);
        }
    }
    coverage::check(published, db, &mut reasons);
    zeroed::check(Some(published), db, &mut reasons);
    let code_jumps = sheets::check(Some(published), db, same_reading, &mut reasons);
    if let Some(same) = engine.same_percent {
        let changed = 1.0 - same / 100.0;
        if changed > MAX_BUILDS_CHANGED {
            let detail = format!("{:.1}% of the main builds changed", changed * 100.0);
            reasons.add(codes::BUILDS_CHANGED, "main builds", detail);
        }
    }
    let champions: HashSet<&str> = published.champions.iter().map(|c| c.id.as_str()).collect();
    let items: HashSet<u32> = published.items.iter().map(|item| item.id).collect();
    Verdict {
        hard: Vec::new(),
        problems: reasons.problems(),
        change: reasons.finish(),
        new_champions: db.champions.iter().filter(|c| !champions.contains(&*c.id)).map(|c| c.id.clone()).collect(),
        new_items: db.items.iter().filter(|i| !items.contains(&i.id)).map(|i| i.name_en.clone()).collect(),
        numbers,
        sheets: Default::default(),
        code_jumps,
    }
}
