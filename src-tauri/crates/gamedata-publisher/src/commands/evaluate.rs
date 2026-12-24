//! The verdict on a new build: publish it, hold it, or see that it is the published one.

use gamedata::cdn::{codes, HeldReason};

use super::hold::{hold, Rejection};
use super::release::release;
use super::{content_digest, published, Ids};
use crate::candidate::Candidate;
use crate::fingerprint::Fingerprint;
use crate::report::{Builds, Outcome, Report};
use crate::state::{HeldBuild, IconCache, State};
use crate::validate::{self, judge, Context, Reasons};
use crate::{Env, Result};

pub(super) fn evaluate(
    env: &Env,
    ids: &Ids,
    state: &mut State,
    icons: &mut IconCache,
    candidate: Candidate,
    fingerprint: Option<Fingerprint>,
    report: &mut Report,
) -> Result<Outcome> {
    state.outage = None;
    state.fingerprint = fingerprint;
    report.records = Some((candidate.meta.champions, candidate.meta.items));
    report.icons = Some(candidate.icons);
    report.warnings.extend(candidate.warnings.iter().cloned());
    let published = published::load(env)?;
    let digest = content_digest(&candidate.files, &candidate.meta);
    if published.as_ref().is_some_and(|p| p.digest == digest) {
        // The sources changed and the database did not: what was held is gone too.
        state.held = None;
        state.pinned = false;
        HeldBuild::remove(&env.site)?;
        return Ok(Outcome::Unchanged);
    }
    let rejection = |reasons| Rejection { digest: digest.clone(), patch: candidate.patch.clone(), reasons };
    let mut unread = Reasons::default();
    let Some(db) = validate::read(&candidate.folder, &mut unread) else {
        return hold(env, ids, state, rejection(unread.finish()), None, report);
    };
    let engine = env.engine.check(&candidate.folder, published.as_ref().map(|p| p.folder.as_path()))?;
    let context = Context {
        folder: &candidate.folder,
        declared_items: Some(&candidate.declared_items),
        published: published.as_ref().map(|p| &p.db),
        engine: &engine,
    };
    let verdict = judge(&db, &context);
    report.new_champions = verdict.new_champions;
    report.new_items = verdict.new_items;
    report.numbers = verdict.numbers;
    report.builds = engine.same_percent.map(|same_percent| Builds {
        compared: engine.compared,
        same_percent,
        changed: engine.changed.clone(),
    });
    if !verdict.hard.is_empty() {
        return hold(env, ids, state, rejection(verdict.hard), None, report);
    }
    let mut reasons = verdict.change;
    if state.pinned {
        let detail = "an older release was restored; newer data waits for approval".to_string();
        reasons.insert(0, HeldReason { code: codes::ROLLED_BACK.into(), detail });
    }
    if !reasons.is_empty() {
        return hold(env, ids, state, rejection(reasons), Some(&candidate), report);
    }
    release(env, state, icons, &candidate.patch, &candidate.files, Some(&candidate.folder))?;
    Ok(Outcome::Published)
}
