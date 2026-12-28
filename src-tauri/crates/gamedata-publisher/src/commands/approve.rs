//! Publishes the held build the owner looked at. It skips the change rules, never the hard ones.

use super::release::release;
use super::{finish, published};
use crate::report::{Outcome, Report};
use crate::state::{HeldBuild, IconCache, State};
use crate::validate::{self, judge, Context, Reasons};
use crate::{files, Env, Error, Result};

fn refused(reasons: &[gamedata::cdn::HeldReason]) -> Error {
    let why = reasons.iter().map(|r| format!("{}: {}", r.code, r.detail)).collect::<Vec<_>>().join("; ");
    Error::Refused(format!("approve cannot publish it: {why}"))
}

pub fn approve(env: &Env) -> Result<Report> {
    let mut warnings = Vec::new();
    let mut state = State::load(&env.site, &mut warnings)?;
    let mut icons = IconCache::load(&env.site, &mut warnings)?;
    let hold = state.held.clone().ok_or_else(|| Error::Refused("nothing is held".into()))?;
    if !hold.approvable {
        return Err(refused(&hold.reasons));
    }
    let unstored = || Error::Refused("the held build is not stored or does not read: run `check`, which builds it again".into());
    let build = HeldBuild::load(&env.site, &mut warnings)?.ok_or_else(unstored)?;
    let folder = env.work.join("candidate");
    files::empty_dir(&folder)?;
    env.site.lay_out(&build.files, &folder)?;
    // Judged again: the engine or the published release may have changed since it was held.
    let published = published::load(env, &mut warnings)?;
    let mut unread = Reasons::default();
    let Some(db) = validate::read(&folder, &mut unread) else { return Err(refused(&unread.finish())) };
    let engine = env.engine.check(&folder, published.as_ref().map(|p| p.folder.as_path()))?;
    let context = Context {
        folder: &folder,
        declared_items: build.declared_items.as_deref(),
        published: published.as_ref().map(|p| &p.db),
        engine: &engine,
        // Only the hard rules stop an approval, and they do not ask.
        same_reading: true,
    };
    let verdict = judge(&db, &context);
    if !verdict.hard.is_empty() {
        return Err(refused(&verdict.hard));
    }
    let mut report = Report {
        outcome: Outcome::Approved,
        patch: Some(build.patch.clone()),
        records: Some((db.meta.champions, db.meta.items)),
        new_champions: verdict.new_champions,
        new_items: verdict.new_items,
        numbers: verdict.numbers,
        unchecked: build.unchecked.clone(),
        warnings,
        ..Report::default()
    };
    let number = release(env, &mut state, &mut icons, &build.patch, &build.files, None)?;
    state.read_by(number, build.builder.clone());
    state.rolled_back.retain(|digest| *digest != hold.digest);
    finish(env, &mut state, &icons, &mut report)?;
    Ok(report)
}
