//! Counter-picks: what the simulated fights say of each champion in a draft (`coach::draft`), told
//! in points and reasons beside what is known of the player, and the champion detail's matchups.

mod matchups;
mod personal;
mod reasons;
mod suggest;

pub use matchups::{champion_matchups, Matchups};
pub use suggest::{pick_of, suggest_counters, CounterQuery};
