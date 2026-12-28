//! The scheduled run: look at the sources and, only when they changed, build and judge.

use gamedata_builder::model::{current_patch, latest_url};
use gamedata_builder::Error as Source;

use super::evaluate::evaluate;
use super::{finish, hold, outage, published};
use crate::candidate::{self, Built, Proving};
use crate::fingerprint::{self, Fingerprint};
use crate::problems::without_numbers;
use crate::proof::Previous;
use crate::report::{Outcome, Report};
use crate::state::{HeldBuild, IconCache, State};
use crate::{Env, Error, Result};

/// What identifies the code that runs.
#[derive(Clone, Debug, Default)]
pub struct Ids {
    /// Of the builder: a new one builds again.
    pub builder: String,
    /// Of the checks: new ones look again at a held build.
    pub checker: String,
    /// Of what works out the usual builds: a new one works them out again.
    pub table: String,
}

pub fn check(env: &Env, ids: &Ids) -> Result<Report> {
    let mut report = Report::default();
    let mut state = State::load(&env.site, &mut report.warnings)?;
    let mut icons = IconCache::load(&env.site, &mut report.warnings)?;
    rebuild_if_lost(env, &mut state, &mut report)?;
    report.outcome = match look(env, ids, &mut state, &mut icons, &mut report) {
        Err(Error::Builder(error)) => match error {
            Source::Source { .. } | Source::Client(_) => outage::record(env, &mut state, error.to_string(), &mut report),
            Source::Shape { .. } | Source::Data(_) | Source::Path(_) | Source::Json(_) => {
                hold::unreadable(env, ids, &mut state, &mut icons, &error, &mut report)?
            }
            Source::Io { .. } | Source::Usage(_) => return Err(Error::Builder(error)),
        },
        other => other?,
    };
    warn(env, &mut state, &mut report);
    finish(env, &mut state, &icons, &mut report)?;
    Ok(report)
}

// `approve` publishes the stored build: without one that reads, it has to be built again, also
// from sources that did not change.
fn rebuild_if_lost(env: &Env, state: &mut State, report: &mut Report) -> Result<()> {
    let stored = HeldBuild::load(&env.site, &mut report.warnings)?;
    if stored.is_none() && state.held.as_ref().is_some_and(|hold| hold.approvable) {
        state.fingerprint = None;
    }
    Ok(())
}

// Every check comes here, also one that built nothing or reached no source, so that no hold
// lasts without a run failing for it. A run that fails anyway leaves it to a later one.
fn warn(env: &Env, state: &mut State, report: &mut Report) {
    if report.outcome.exit_code() != 0 {
        return;
    }
    let Some(hold) = state.warning_due(env.seconds()) else { return };
    report.outcome = Outcome::Held;
    report.reasons = hold.reasons.clone();
    report.approvable = hold.approvable;
}

// Nothing to build when the sources and the builder are those last judged.
fn unchanged(env: &Env, ids: &Ids, state: &State, fingerprint: &Option<Fingerprint>) -> Result<bool> {
    let judged = fingerprint.is_some() && *fingerprint == state.fingerprint;
    let checker = state.held.as_ref().and_then(|hold| hold.checker.as_deref());
    let new_checks = checker.is_some_and(|checker| checker != ids.checker);
    let something = state.held.is_some() || env.site.index()?.is_some();
    Ok(judged && !new_checks && something)
}

// The builder reads one file after another and stops at the first that fails: every file asked
// for before the last one did read.
fn read_past(asked: &[String], file: Option<&str>) -> bool {
    file.is_some_and(|file| asked.iter().rev().skip(1).any(|url| without_numbers(url) == file))
}

fn look(env: &Env, ids: &Ids, state: &mut State, icons: &mut IconCache, report: &mut Report) -> Result<Outcome> {
    let patch = current_patch(env.network)?;
    report.patch = Some(patch.version.clone());
    state.end_source_hold(|file| file == Some(&without_numbers(&latest_url())));
    let fingerprint = fingerprint::take(env.network, &ids.builder, &patch)?;
    if unchanged(env, ids, state, &fingerprint)? {
        state.outage = None;
        let Some(held) = &state.held else { return Ok(Outcome::Unchanged) };
        report.reasons = held.reasons.clone();
        report.approvable = held.approvable;
        return Ok(Outcome::StillHeld);
    }
    let mut asked = Vec::new();
    let old = published::load(env, &mut report.warnings)?;
    let previous = old.as_ref().map(|old| Previous { db: &old.db, folder: &old.folder });
    let release = old.as_ref().and_then(|old| old.release);
    release.into_iter().for_each(|release| state.recall_reader(release));
    let same_reading = release.and_then(|release| state.readers.get(&release)) == Some(&ids.builder);
    let proving = Proving { previous: previous.as_ref(), same_reading };
    let built = candidate::build(env, &patch, &ids.table, icons, &mut state.table, proving, &mut asked);
    match &built {
        // Icons are asked for once every source has been read and the database assembled.
        Ok(Built::IconsMissing(_)) => state.end_source_hold(|_| true),
        Err(_) => state.end_source_hold(|file| read_past(&asked, file)),
        // Judged next, and that replaces or ends the hold.
        Ok(Built::Ready(_)) => {}
    }
    match built? {
        Built::Ready(candidate) => evaluate(env, ids, state, icons, *candidate, fingerprint, report),
        Built::IconsMissing(failures) => {
            let first = failures.first().map(String::as_str).unwrap_or_default();
            let detail = format!("{} icons could not be downloaded, such as: {first}", failures.len());
            Ok(outage::record(env, state, detail, report))
        }
    }
}
