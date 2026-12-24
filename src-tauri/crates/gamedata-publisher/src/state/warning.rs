//! Which runs fail for held data, so that the owner gets a mail: one for each new problem of an
//! episode, the same problem at most once per `WARNING_GAP`, and none that lasts stays untold.

use super::{Hold, State};
use crate::limits::WARNING_GAP;
use crate::problems::{Problems, ALL};

fn key(code: &str, subject: &str) -> String {
    format!("{code} {subject}")
}

impl State {
    /// A run has just failed for these, or the owner asked for them.
    pub fn told(&mut self, problems: &Problems, now: u64) {
        for (code, subject) in problems.iter() {
            self.warned_at.insert(key(code, subject), now);
        }
    }

    /// The hold the run at `now` has to fail for: one with a problem nobody was told about in
    /// this episode, unless every such problem failed a run less than `WARNING_GAP` ago; then a
    /// later run does.
    pub fn warning_due(&mut self, now: u64) -> Option<&Hold> {
        self.warned_at.retain(|_, at| now.saturating_sub(*at) < WARNING_GAP.as_secs());
        let hold = self.held.as_ref()?;
        let lately = |code, subject| {
            [subject, ALL].into_iter().any(|subject| self.warned_at.contains_key(&key(code, subject)))
        };
        let due = hold
            .problems
            .iter()
            .any(|(code, subject)| !hold.episode.announced.covers(code, subject) && !lately(code, subject));
        if !due {
            return None;
        }
        // The summary of the run that fails lists every reason: all of them are told now.
        let problems = hold.problems.clone();
        self.told(&problems, now);
        let hold = self.held.as_mut()?;
        hold.episode.announced.merge(&problems);
        Some(hold)
    }
}
