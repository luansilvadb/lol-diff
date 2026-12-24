//! Newer data that does not go out. Which run fails for it is decided at the end of `check`.

use gamedata::cdn::{codes, HeldReason};
use gamedata_builder::Error as Source;

use super::Ids;
use crate::candidate::Candidate;
use crate::report::{Outcome, Report};
use crate::state::{HeldBuild, Hold, State};
use crate::{files, Env, Result};

pub(super) struct Rejection {
    /// Of the content, or of the error when nothing could be built.
    pub digest: String,
    pub patch: String,
    pub reasons: Vec<HeldReason>,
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
    let Rejection { digest, patch, reasons } = rejection;
    match approvable {
        Some(candidate) => store(env, state, &digest, candidate)?,
        None => HeldBuild::remove(&env.site)?,
    }
    report.reasons = reasons.clone();
    report.approvable = approvable.is_some();
    let warned = state.held.as_ref().is_some_and(|hold| hold.digest == digest && hold.warned);
    let since = state.held.as_ref().map_or_else(|| env.seconds(), |hold| hold.since);
    let checker = Some(ids.checker.clone());
    state.held = Some(Hold { digest, patch, since, reasons, approvable: approvable.is_some(), checker, warned });
    Ok(Outcome::StillHeld)
}

/// A source that arrived but is not what the builder reads.
pub(super) fn unreadable(env: &Env, ids: &Ids, state: &mut State, error: &Source, report: &mut Report) -> Result<Outcome> {
    // A source that stays broken words its error anew with every edit of the file: it is one
    // problem as long as it is the same file.
    let problem = match error {
        Source::Shape { url, .. } => url.clone(),
        other => other.to_string(),
    };
    let detail = error.to_string().chars().take(300).collect();
    let rejection = Rejection {
        digest: files::sha256(problem.as_bytes()),
        patch: report.patch.clone().unwrap_or_default(),
        reasons: vec![HeldReason { code: codes::SOURCE_UNREADABLE.into(), detail }],
    };
    // Built again every run: this may have been one bad answer of a source that did not change.
    state.fingerprint = None;
    state.outage = None;
    hold(env, ids, state, rejection, None, report)
}
