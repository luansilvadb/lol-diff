//! Keeps index.json telling what the state says between publications.

use super::Site;
use crate::limits::PULSE;
use crate::state::State;
use crate::{Env, Result};

/// Rewrites the index when what is held changed, and once a day to say the robot is alive.
/// Without a release there is no index to update.
pub fn sync_index(site: &Site, env: &Env, state: &mut State) -> Result<()> {
    let Some(mut index) = site.index()? else { return Ok(()) };
    let held = state.held.as_ref().map(|hold| hold.public());
    let now = env.seconds();
    let pulse = state.checked_at.is_none_or(|at| now.saturating_sub(at) >= PULSE.as_secs());
    if held == index.held && !pulse {
        return Ok(());
    }
    index.held = held;
    index.checked_at = env.timestamp();
    state.checked_at = Some(now);
    site.write_index(&index)
}
