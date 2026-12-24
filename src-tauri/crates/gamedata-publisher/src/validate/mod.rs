//! What stands between a build and publication.
//!
//! - hard rules: the database would be broken; not even `approve` publishes it;
//! - change rules: it differs suspiciously from the published one; `approve` publishes it.
//!
//! The first publication has nothing to differ from, so only the hard rules apply.

mod assets;
mod changes;
mod complete;
mod coverage;
mod database;
mod jumps;
mod numbers;
mod reasons;
mod references;
mod texts;
mod unique;

use std::path::Path;

use gamedata::cdn::{codes, HeldReason};

pub use database::{read, Database};
pub use jumps::NumberChange;
pub use reasons::Reasons;

use crate::engine::{EngineFailure, EngineReport};

pub struct Context<'a> {
    /// The database folder of the candidate, for its icons.
    pub folder: &'a Path,
    /// Item ids `from` and `into` may name besides the shop's; None skips the check.
    pub declared_items: Option<&'a [u32]>,
    pub published: Option<&'a Database>,
    pub engine: &'a EngineReport,
}

#[derive(Debug, Default)]
pub struct Verdict {
    pub hard: Vec<HeldReason>,
    pub change: Vec<HeldReason>,
    pub new_champions: Vec<String>,
    pub new_items: Vec<String>,
    pub numbers: Vec<NumberChange>,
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
    for failure in &context.engine.failures {
        hard.add(codes::ENGINE_FAILED, describe(failure));
    }
    let mut verdict = Verdict::default();
    if let Some(published) = context.published {
        verdict = changes::compare(published, db, context.engine);
    }
    verdict.hard = hard.finish();
    verdict
}
