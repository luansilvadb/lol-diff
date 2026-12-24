//! Counter-picks: the lane matchup, what the team needs and the champion detail's matchups.

mod ability_edges;
mod blind_score;
mod champion_matchups;
mod counter_list;
mod matchup;
mod suggest_counters;
mod team_fit;

pub use champion_matchups::{champion_matchups, Matchups};
pub use blind_score::blind_score;
pub use counter_list::counter_list;
pub use matchup::{matchup, Verdict};
pub use suggest_counters::suggest_counters;
pub use team_fit::{enemy_team_fit, pool_bonus, team_needs};
