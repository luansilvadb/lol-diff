//! What stands between a build and publication.
//!
//! - hard rules: the database would be broken; not even `approve` publishes it;
//! - change rules: it differs suspiciously from the published one; `approve` publishes it.
//!
//! The first publication has nothing to differ from, so of the change rules only the one about a
//! stat read as zero applies.

mod assets;
mod changes;
mod complete;
mod coverage;
mod database;
mod jumps;
mod numbers;
mod reasons;
mod references;
mod sheets;
mod texts;
mod typical;
mod unique;
mod zeroed;

use std::path::Path;

use gamedata::cdn::{codes, HeldReason};

pub use database::{read, Database};
pub use jumps::NumberChange;
pub use reasons::Reasons;
pub(crate) use sheets::would_hold as sheets_would_hold;
pub use sheets::{notes as sheet_notes, SheetNotes};
pub use zeroed::STAT_ZEROED;

use crate::engine::{EngineFailure, EngineReport};
use crate::problems::{without_numbers, Problems};

pub struct Context<'a> {
    /// The database folder of the candidate, for its icons.
    pub folder: &'a Path,
    /// Item ids `from` and `into` may name besides the shop's; None skips the check.
    pub declared_items: Option<&'a [u32]>,
    pub published: Option<&'a Database>,
    pub engine: &'a EngineReport,
    /// The code that read the published sheets read the candidate's; false also when not known.
    pub same_reading: bool,
}

#[derive(Debug, Default)]
pub struct Verdict {
    pub hard: Vec<HeldReason>,
    pub change: Vec<HeldReason>,
    /// Of the reasons that hold it: the hard ones when there are any.
    pub problems: Problems,
    pub new_champions: Vec<String>,
    pub new_items: Vec<String>,
    pub numbers: Vec<NumberChange>,
    pub sheets: SheetNotes,
    /// Sheets that jumped by our code alone: they hold nothing, and are told.
    pub code_jumps: Vec<String>,
}

// The enemy is only the circumstance it failed in, and an item id in the reason one of many.
fn subject(failure: &EngineFailure) -> String {
    let EngineFailure { champion, role, reason, .. } = failure;
    let who = [champion.as_deref(), role.as_deref()].into_iter().flatten().collect::<Vec<_>>().join(" ");
    format!("{who}: {}", without_numbers(reason))
}

fn describe(failure: &EngineFailure) -> String {
    let EngineFailure { champion, role, enemy, reason } = failure;
    let who = [champion.as_deref(), role.as_deref(), enemy.as_deref().map(|_| "vs"), enemy.as_deref()];
    format!("{}: {reason}", who.into_iter().flatten().collect::<Vec<_>>().join(" "))
}

pub fn judge(db: &Database, context: &Context) -> Verdict {
    let mut hard = Reasons::default();
    unique::check(db, &mut hard);
    complete::check(db, context.published, &mut hard);
    numbers::check(db, &mut hard);
    references::check(db, context.declared_items, &mut hard);
    assets::check(db, context.folder, &mut hard);
    sheets::readable(db, &mut hard);
    typical::check(db, &mut hard);
    for failure in &context.engine.failures {
        hard.add(codes::ENGINE_FAILED, subject(failure), describe(failure));
    }
    let mut verdict = match context.published {
        Some(published) => changes::compare(published, db, context.engine, context.same_reading),
        None => changes::first(db),
    };
    verdict.sheets = sheets::notes(db);
    if !hard.is_empty() {
        verdict.problems = hard.problems();
    }
    verdict.hard = hard.finish();
    verdict
}
