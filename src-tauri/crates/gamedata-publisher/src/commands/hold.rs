//! Newer data that does not go out. Which run fails for it is decided at the end of `check`.

use gamedata::cdn::{codes, FileEntry, HeldReason};
use gamedata_builder::Error as Source;

use super::Ids;
use crate::candidate::Candidate;
use crate::problems::{without_numbers, Problems};
use crate::report::{Outcome, Report};
use crate::site::cleanup;
use crate::state::{Episode, HeldBuild, Hold, IconCache, State};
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
    /// The files of the build judged; empty when nothing could be built.
    pub built: Vec<FileEntry>,
}

// Kept as it is while the same build stays held: only its build time would differ. What only a
// replaced one used leaves the site with it.
fn store(
    env: &Env,
    builder: &str,
    state: &State,
    icons: &mut IconCache,
    digest: &str,
    candidate: &Candidate,
) -> Result<()> {
    let same = state.held.as_ref().is_some_and(|hold| hold.approvable && hold.digest == digest);
    let builder = Some(builder.to_string());
    // One that does not read was told of when the run started.
    let kept = if same { HeldBuild::load(&env.site, &mut Vec::new())? } else { None };
    if let Some(mut stored) = kept {
        // The same data out of newer code: it is that code that has read it.
        if stored.builder != builder {
            stored.builder = builder;
            stored.save(&env.site)?;
        }
        return Ok(());
    }
    let replaced = HeldBuild::stored(&env.site);
    env.site.add(&candidate.folder, &candidate.files)?;
    let build = HeldBuild {
        patch: candidate.patch.clone(),
        files: candidate.files.clone(),
        declared_items: Some(candidate.declared_items.clone()),
        unchecked: candidate.reviewed.as_ref().err().cloned(),
        builder,
    };
    build.save(&env.site)?;
    // Last: at every moment the stored build has all of its files.
    if replaced {
        cleanup(&env.site, &build.files, icons)?;
    }
    Ok(())
}

/// Drops the stored build, with what only it used; `spared` are the files of the build judged now.
pub(super) fn forget(env: &Env, icons: &mut IconCache, spared: &[FileEntry]) -> Result<()> {
    if HeldBuild::remove(&env.site)? {
        cleanup(&env.site, spared, icons)?;
    }
    Ok(())
}

/// `approvable` is the build `approve` may publish; None for one that is broken.
pub(super) fn hold(
    env: &Env,
    ids: &Ids,
    state: &mut State,
    icons: &mut IconCache,
    rejection: Rejection,
    approvable: Option<&Candidate>,
    report: &mut Report,
) -> Result<Outcome> {
    let Rejection { digest, patch, reasons, problems, known, broken_source, built } = rejection;
    match approvable {
        Some(candidate) => store(env, &ids.builder, state, icons, &digest, candidate)?,
        None => forget(env, icons, &built)?,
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
pub(super) fn unreadable(
    env: &Env,
    ids: &Ids,
    state: &mut State,
    icons: &mut IconCache,
    error: &Source,
    report: &mut Report,
) -> Result<Outcome> {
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
    hold(env, ids, state, icons, rejection, None, report)
}
