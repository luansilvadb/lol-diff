//! Newer data that does not go out. Which run fails for it is decided at the end of `check`.

use gamedata::cdn::{codes, HeldReason};
use gamedata_builder::Error as Source;

use super::Ids;
use crate::candidate::Candidate;
use crate::problems::{without_numbers, Problems};
use crate::report::{Outcome, Report};
use crate::state::{Episode, HeldBuild, Hold, State};
use crate::{Env, Result};

/// The subject of `rolled-back` for the very data the owner took back.
pub(super) const WITHDRAWN: &str = "withdrawn release";

#[derive(Default)]
pub(super) struct Rejection {
    /// Of the content; empty when nothing could be built.
    pub digest: String,
    pub patch: String,
    pub reasons: Vec<HeldReason>,
    pub problems: Problems,
    /// The owner took this very data back: none of it is news to them.
    pub known: bool,
    pub broken_source: Option<String>,
}

// Kept as it is while the same build stays held: only its build time would differ.
fn store(env: &Env, state: &State, digest: &str, candidate: &Candidate) -> Result<()> {
    let same = state.held.as_ref().is_some_and(|hold| hold.approvable && hold.digest == digest);
    if same && HeldBuild::load(&env.site)?.is_some() {
        return Ok(());
    }
    env.site.add(&candidate.folder, &candidate.files)?;
    let build = HeldBuild {
        patch: candidate.patch.clone(),
        files: candidate.files.clone(),
        declared_items: Some(candidate.declared_items.clone()),
    };
    build.save(&env.site)
}

/// `approvable` is the build `approve` may publish; None for one that is broken.
pub(super) fn hold(
    env: &Env,
    ids: &Ids,
    state: &mut State,
    rejection: Rejection,
    approvable: Option<&Candidate>,
    report: &mut Report,
) -> Result<Outcome> {
    let Rejection { digest, patch, reasons, problems, known, broken_source } = rejection;
    match approvable {
        Some(candidate) => store(env, state, &digest, candidate)?,
        None => HeldBuild::remove(&env.site)?,
    }
    report.reasons = reasons.clone();
    report.approvable = approvable.is_some();
    let going_on = state.held.take().map(|hold| hold.episode).or_else(|| state.suspended.take());
    let mut episode = going_on.unwrap_or_else(|| Episode { since: env.seconds(), ..Episode::default() });
    if known {
        episode.announced.merge(&problems);
    }
    let checker = Some(ids.checker.clone());
    let approvable = approvable.is_some();
    state.held = Some(Hold { digest, patch, reasons, problems, approvable, checker, broken_source, episode });
    state.suspended = None;
    Ok(Outcome::StillHeld)
}

/// A source that arrived but is not what the builder reads.
pub(super) fn unreadable(env: &Env, ids: &Ids, state: &mut State, error: &Source, report: &mut Report) -> Result<Outcome> {
    // A source that stays broken words its error anew with every edit of the file: it is one
    // problem as long as it is the same file, in whatever patch.
    let broken_source = match error {
        Source::Shape { url, .. } => Some(without_numbers(url)),
        _ => None,
    };
    let mut problems = Problems::default();
    let subject = broken_source.clone().unwrap_or_else(|| without_numbers(&error.to_string()));
    problems.add(codes::SOURCE_UNREADABLE, &subject);
    let detail = error.to_string().chars().take(300).collect();
    let rejection = Rejection {
        patch: report.patch.clone().unwrap_or_default(),
        reasons: vec![HeldReason { code: codes::SOURCE_UNREADABLE.into(), detail }],
        problems,
        broken_source,
        ..Rejection::default()
    };
    // Built again every run: this may have been one bad answer of a source that did not change.
    state.fingerprint = None;
    state.outage = None;
    hold(env, ids, state, rejection, None, report)
}
