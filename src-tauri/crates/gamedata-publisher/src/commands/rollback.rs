//! Goes back: a new release with the files of an older one. What was withdrawn waits for
//! approval, and so does anything newer.

use gamedata::cdn::{codes, HeldReason, Manifest};

use super::published::release_digest;
use super::finish;
use crate::report::{Outcome, Report};
use crate::site::{cleanup, publish};
use crate::state::{HeldBuild, Hold, IconCache, State};
use crate::{Env, Error, Result};

// The release asked for, or the newest one with other content that was not itself withdrawn.
fn target(env: &Env, state: &State, current: &Manifest, digest: &str, to: Option<u32>) -> Result<Manifest> {
    if let Some(release) = to {
        let manifest = env.site.manifest(release)?;
        if release_digest(&env.site, &manifest.files)? == digest {
            return Err(Error::Refused(format!("release {release} has the content already published")));
        }
        return Ok(manifest);
    }
    for release in env.site.releases()?.into_iter().rev().filter(|&release| release < current.release) {
        let manifest = env.site.manifest(release)?;
        let other = release_digest(&env.site, &manifest.files)?;
        if other != digest && !state.rolled_back.contains(&other) {
            return Ok(manifest);
        }
    }
    Err(Error::Refused("no earlier release to go back to".into()))
}

pub fn rollback(env: &Env, to: Option<u32>) -> Result<Report> {
    let mut state = State::load(&env.site)?;
    let mut icons = IconCache::load(&env.site)?;
    let index = env.site.index()?.ok_or_else(|| Error::Refused("nothing is published".into()))?;
    let current = env.site.manifest(index.release)?;
    let digest = release_digest(&env.site, &current.files)?;
    let older = target(env, &state, &current, &digest, to)?;
    publish(&env.site, &older.patch, &older.files, None, env.timestamp())?;

    let withdrawn = HeldBuild { patch: current.patch.clone(), files: current.files, declared_items: None };
    withdrawn.save(&env.site)?;
    let detail = format!("release {} was withdrawn; back to the data of release {}", current.release, older.release);
    let reasons = vec![HeldReason { code: codes::ROLLED_BACK.into(), detail }];
    state.rolled_back.push(digest.clone());
    state.pinned = true;
    let since = env.seconds();
    state.checked_at = Some(since);
    // Asked for by the owner: it fails no run, also if it comes back within the day.
    state.warned_at.insert(digest.clone(), since);
    let (patch, approvable, checker, warned) = (current.patch, true, None, true);
    state.held = Some(Hold { digest, patch, since, reasons: reasons.clone(), approvable, checker, warned });
    cleanup(&env.site, Some(&withdrawn), &mut icons)?;

    let mut report =
        Report { outcome: Outcome::RolledBack, patch: Some(older.patch), reasons, approvable: true, ..Report::default() };
    finish(env, &mut state, &icons, &mut report)?;
    Ok(report)
}
