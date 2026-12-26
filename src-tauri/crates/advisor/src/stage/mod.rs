//! How often each of the three fights happens at a minute, and with how many people.
//!
//! A health bar is worth the same wherever it is lost, so a fight weighs what it comes up: lane
//! trades, encounters and team fights a minute. The curves were counted in real matches
//! (`curves`); nothing here was chosen for the purchases it leads to.

mod curves;
mod deadly;

use serde::{Deserialize, Serialize};

use crate::economy::income::gold_at;
use crate::judge::paired;
use crate::lane::Lane;
use curves::{deaths, met};
use deadly::{chance, DEADLY};

pub use curves::{people, Met, LANES_LAST};
pub use deadly::{Deadly, DEADLY_AT};

/// What the match looks like now.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Situation {
    /// Towers destroyed in the match, both sides.
    pub towers_down: u32,
    /// My team's gold over theirs. It moves no weight: winners and losers of the matches counted
    /// fight in the same company (1.23 and 1.21 helpers a kill). Only told so that a swing is seen.
    pub gold_lead: f64,
    /// Gold that each enemy who is known has over what is usual at this minute.
    pub leads: Vec<f64>,
    /// Finished items the enemy team holds; only used to notice that something happened.
    pub enemy_items: u32,
    /// Deaths are what was counted in real matches; this makes fights of them.
    pub deadly: Deadly,
}

impl Default for Situation {
    fn default() -> Self {
        Situation {
            towers_down: 0,
            gold_lead: 0.0,
            leads: Vec::new(),
            enemy_items: 0,
            deadly: DEADLY,
        }
    }
}

/// Each tower ahead of the usual pace brings the later game this many minutes closer.
const MINUTES_PER_TOWER: f64 = 0.7;
/// Kills in small fights over the three minutes after the gold was looked at: 0.056 a minute for
/// those a quarter behind the usual, 0.088 around it, 0.158 a fifth ahead, 0.214 two fifths ahead.
/// It grows by e for every `1 / 2.3` of the usual gold.
const HUNGER: f64 = 2.3;
/// Leads past the usual gold itself were never seen.
const MOST_LEAD: f64 = 1.0;
/// Minutes over which today's leads stop telling about tomorrow.
const LEAD_FADE: f64 = 10.0;

/// How many times as often as usual I am found by the enemies, each of the five being a fifth of
/// it: the rich go looking.
pub fn pressure(leads: &[f64], now: f64) -> f64 {
    let usual = gold_at(Lane::Middle, now).max(1.0);
    let more = |lead: &f64| (HUNGER * (lead / usual).clamp(-MOST_LEAD, MOST_LEAD)).exp() - 1.0;
    let sum: f64 = leads.iter().map(more).filter(|m| m.is_finite()).sum();
    (1.0 + sum / 5.0).max(0.0)
}

/// Towers usually down by a minute, both sides.
fn usual_towers(minute: f64) -> f64 {
    ((minute - 10.0) * 0.45).clamp(0.0, 22.0)
}

/// The minute an ordinary match would be at to look like this one: towers that fell early or late
/// tell, and less and less so for what is further ahead.
fn stage(now: f64, situation: &Situation, minute: f64) -> f64 {
    let ahead = (minute - now).max(0.0);
    let early = f64::from(situation.towers_down) - usual_towers(now);
    minute + (early * MINUTES_PER_TOWER).clamp(-4.0, 4.0) * (-ahead / 15.0).exp()
}

/// The kinds of encounter of a player of this lane around `minute`, as parts of what is usual:
/// more than 1 in all when those who are ahead go looking for me.
pub fn encounters(lane: Lane, now: f64, leads: &[f64], minute: f64) -> Met {
    let fade = (-(minute - now).max(0.0) / LEAD_FADE).exp();
    let times = 1.0 + (pressure(leads, now) - 1.0) * fade;
    let usual = met(lane);
    Met {
        found: usual.found.map(|share| share * times),
        ..usual
    }
}

/// Lane trades, encounters and team fights that a player of this lane gets into each minute around
/// `minute`.
pub fn scene_weights(lane: Lane, now: f64, situation: &Situation, minute: f64) -> [f64; 3] {
    let stage = stage(now, situation, minute);
    let (deaths, chance) = (deaths(lane, stage), chance(&situation.deadly, stage));
    let [lane_trades, met, teams] = paired(deaths, chance, |deaths, chance| deaths / chance);
    let met = met * encounters(lane, now, &situation.leads, minute).all();
    [lane_trades, met, teams]
}
