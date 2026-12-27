//! What the robot can be asked to do.

mod approve;
mod check;
mod evaluate;
mod hold;
mod outage;
mod prove;
mod published;
mod release;
mod rollback;

pub use approve::approve;
pub use check::{check, Ids};
pub use prove::{prove, Asked};
pub use published::content_digest;
pub use rollback::rollback;

use crate::report::Report;
use crate::site::sync_index;
use crate::state::{IconCache, State};
use crate::{Env, Result};

/// The end of every command: the index says what the state says, then the state is saved.
fn finish(env: &Env, state: &mut State, icons: &IconCache, report: &mut Report) -> Result<()> {
    sync_index(&env.site, env, state)?;
    state.save(&env.site)?;
    icons.save(&env.site)?;
    report.release = env.site.index()?.map(|index| index.release);
    Ok(())
}
