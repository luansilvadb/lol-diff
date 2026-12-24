//! A source or icon that could not be fetched: patch days and CDN hiccups pass on their own, so
//! a run fails only once the grace period is over.

use crate::limits::OUTAGE_GRACE;
use crate::report::{Outcome, Report};
use crate::state::{Outage, State};
use crate::Env;

pub(super) fn record(env: &Env, state: &mut State, detail: String, report: &mut Report) -> Outcome {
    report.warnings.push(detail.clone());
    let now = env.seconds();
    // The first detail stays: one that varied would make a commit of every run.
    let mut outage = state.outage.take().unwrap_or(Outage { since: now, reported: false, detail });
    let since = outage.since;
    let due = !outage.reported && now.saturating_sub(since) >= OUTAGE_GRACE.as_secs();
    outage.reported |= due;
    state.outage = Some(outage);
    if due {
        Outcome::SourcesDownTooLong { since }
    } else {
        Outcome::SourcesDown { since }
    }
}
