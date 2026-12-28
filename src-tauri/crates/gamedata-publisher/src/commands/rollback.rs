//! Goes back: a new release with the files of an older one. What was withdrawn waits for
//! approval, and so does anything newer.

use gamedata::cdn::{codes, HeldReason, Manifest};

use super::finish;
use super::hold::WITHDRAWN;
use super::published::release_digest;
use crate::problems::Problems;
use crate::report::{Outcome, Report};
use crate::site::{cleanup, publish};
use crate::state::{Episode, HeldBuild, Hold, IconCache, State};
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
    let mut warnings = Vec::new();
    let mut state = State::load(&env.site, &mut warnings)?;
    let mut icons = IconCache::load(&env.site, &mut warnings)?;
    let index = env.site.index()?.ok_or_else(|| Error::Refused("nothing is published".into()))?;
    let current = env.site.manifest(index.release)?;
    let digest = release_digest(&env.site, &current.files)?;
    let older = target(env, &state, &current, &digest, to)?;
    let number = publish(&env.site, &older.patch, &older.files, None, env.timestamp())?;

    // The new release is the older one over again, read by whoever read that one.
    let builder = state.readers.get(&current.release).cloned();
    state.read_by(number, state.readers.get(&older.release).cloned());
    let (patch, files) = (current.patch.clone(), current.files);
    let withdrawn = HeldBuild { patch, files, declared_items: None, unchecked: None, builder };
    withdrawn.save(&env.site)?;
    let detail = format!("release {} was withdrawn; back to the data of release {}", current.release, older.release);
    let reasons = vec![HeldReason { code: codes::ROLLED_BACK.into(), detail }];
    state.rolled_back.push(digest.clone());
    let since = env.seconds();
    state.checked_at = Some(since);
    // Asked for by the owner: it fails no run, also if it comes back within the day.
    let mut problems = Problems::default();
    problems.add(codes::ROLLED_BACK, WITHDRAWN);
    state.told(&problems, since);
    state.settle();
    state.pinned = true;
    state.held = Some(Hold {
        digest,
        patch: current.patch,
        reasons: reasons.clone(),
        problems: problems.clone(),
        approvable: true,
        checker: None,
        broken_source: None,
        episode: Episode { since, announced: problems },
    });
    cleanup(&env.site, &withdrawn.files, &mut icons)?;

    let (outcome, patch) = (Outcome::RolledBack, Some(older.patch));
    let mut report = Report { outcome, patch, reasons, approvable: true, warnings, ..Report::default() };
    finish(env, &mut state, &icons, &mut report)?;
    Ok(report)
}
