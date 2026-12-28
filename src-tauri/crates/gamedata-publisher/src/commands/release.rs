//! A publication by `check` or `approve`: after it nothing is held.

use std::path::Path;

use gamedata::cdn::FileEntry;

use crate::site::{cleanup, publish};
use crate::state::{HeldBuild, IconCache, State};
use crate::{Env, Result};

pub(super) fn release(
    env: &Env,
    state: &mut State,
    icons: &mut IconCache,
    patch: &str,
    list: &[FileEntry],
    from: Option<&Path>,
) -> Result<u32> {
    let number = publish(&env.site, patch, list, from, env.timestamp())?;
    state.settle();
    state.outage = None;
    state.checked_at = Some(env.seconds());
    HeldBuild::remove(&env.site)?;
    cleanup(&env.site, &[], icons)?;
    Ok(number)
}
