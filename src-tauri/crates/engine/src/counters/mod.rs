//! Counter-picks: how much each champion wins in real matches like this draft (`coach::draft`), told
//! with its reasons beside what is known of the player, and the champion detail's matchups.

mod matchups;
mod personal;
mod reasons;
mod suggest;

pub use matchups::{champion_matchups, Matchup, Matchups};
pub use suggest::{pick_of, suggest_counters, CounterQuery};
