//! The verdict on a new build: publish it, hold it, or see that it is the published one.

use gamedata::cdn::{codes, HeldReason};

use super::hold::{forget, hold, Rejection, WITHDRAWN};
use super::release::release;
use super::{content_digest, published, Ids};
use crate::candidate::Candidate;
use crate::fingerprint::Fingerprint;
use crate::report::{Builds, Outcome, Report};
use crate::state::{IconCache, State};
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
    match &candidate.reviewed {
        Ok(reviewed) => report.sheets_proved(reviewed, &mut state.sheets_told),
        Err(why) => report.sheets_unproved(why, &mut state.sheets_told),
    }
    // What does not read was told of when the run started.
    let published = published::load(env, &mut Vec::new())?;
    let digest = content_digest(&candidate.files, &candidate.meta);
    let same = published.as_ref().filter(|p| p.digest == digest);
    if let Some((release, db)) = same.and_then(|same| Some((same.release?, &same.db))) {
        // The sources changed and the database did not: what was held is gone too.
        report.sheets = validate::sheet_notes(db);
        state.read_by(release, Some(ids.builder.clone()));
        state.settle();
        forget(env, icons, &candidate.files)?;
        return Ok(Outcome::Unchanged);
    }
    let rejection = |reasons, problems| {
        let (digest, patch) = (digest.clone(), candidate.patch.clone());
        Rejection { digest, patch, reasons, problems, built: candidate.files.clone(), ..Rejection::default() }
    };
    let mut unread = Reasons::default();
    let Some(db) = validate::read(&candidate.folder, &mut unread) else {
        let problems = unread.problems();
        return hold(env, ids, state, icons, rejection(unread.finish(), problems), None, report);
    };
    let engine = env.engine.check(&candidate.folder, published.as_ref().map(|p| p.folder.as_path()))?;
    let context = Context {
        folder: &candidate.folder,
        declared_items: Some(&candidate.declared_items),
        published: published.as_ref().map(|p| &p.db),
        engine: &engine,
        same_reading: candidate.same_reading,
    };
    let verdict = judge(&db, &context);
    report.sheets_jumped(verdict.code_jumps, &mut state.sheets_told);
    report.new_champions = verdict.new_champions;
    report.new_items = verdict.new_items;
    report.numbers = verdict.numbers;
    report.sheets = verdict.sheets;
    report.builds = engine.same_percent.map(|same_percent| Builds {
        compared: engine.compared,
        same_percent,
        changed: engine.changed.clone(),
    });
    if !verdict.hard.is_empty() {
        return hold(env, ids, state, icons, rejection(verdict.hard, verdict.problems), None, report);
    }
    let mut reasons = verdict.change;
    let mut problems = verdict.problems;
    let mut known = false;
    if state.pinned {
        known = state.rolled_back.contains(&digest);
        problems.add(codes::ROLLED_BACK, if known { WITHDRAWN } else { "newer data" });
        let detail = "an older release was restored; newer data waits for approval".to_string();
        reasons.insert(0, HeldReason { code: codes::ROLLED_BACK.into(), detail });
    }
    if !reasons.is_empty() {
        let rejection = Rejection { known, ..rejection(reasons, problems) };
        return hold(env, ids, state, icons, rejection, Some(&candidate), report);
    }
    let number = release(env, state, icons, &candidate.patch, &candidate.files, Some(&candidate.folder))?;
    state.read_by(number, Some(ids.builder.clone()));
    Ok(Outcome::Published)
}
