//! How much each of the three fights weighs at a minute: smooth curves over simple signals.

use crate::lane::Lane;

/// An enemy who may come for me.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Threat {
    /// Gold they have over what is usual at this minute.
    pub lead: f64,
    /// 0..1: how likely they are to get to me.
    pub reach: f64,
}

/// What the match looks like now.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Situation {
    /// Towers destroyed in the match, both sides.
    pub towers_down: u32,
    /// My team's gold over theirs.
    pub gold_lead: f64,
    pub threats: Vec<Threat>,
    /// Finished items the enemy team holds; only used to notice that something happened.
    pub enemy_items: u32,
}

/// Lane fights give way around this minute, over about this many.
const LANE_END: (f64, f64) = (13.0, 2.5);
/// Team fights take over around this minute.
const TEAMFIGHT_START: (f64, f64) = (19.0, 3.5);
/// Each tower ahead of the usual pace brings the later game this many minutes closer.
const MINUTES_PER_TOWER: f64 = 0.7;
/// An enemy this far ahead counts as half a threat, and this is how sharply.
const STRONG: (f64, f64) = (800.0, 500.0);
/// Minutes over which today's threats stop telling about tomorrow.
const THREAT_FADE: f64 = 10.0;

fn logistic(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

/// Chance that at least one strong enemy gets to me.
pub fn danger(threats: &[Threat]) -> f64 {
    let safe: f64 = threats
        .iter()
        .map(|t| 1.0 - t.reach.clamp(0.0, 1.0) * logistic((t.lead - STRONG.0) / STRONG.1))
        .filter(|chance| chance.is_finite())
        .product();
    1.0 - safe
}

/// Towers usually down by a minute, both sides.
fn usual_towers(minute: f64) -> f64 {
    ((minute - 10.0) * 0.45).clamp(0.0, 22.0)
}

/// Lane, encounter and team fight weights at `minute`, adding up to 1.
pub fn scene_weights(lane: Lane, now: f64, situation: &Situation, minute: f64) -> [f64; 3] {
    let ahead = (minute - now).max(0.0);
    let early = f64::from(situation.towers_down) - usual_towers(now);
    let shift = (early * MINUTES_PER_TOWER).clamp(-4.0, 4.0) * (-ahead / 15.0).exp();
    let stage = minute + shift;

    let laning = match lane {
        Lane::Jungle => 0.35,
        Lane::Support => 0.9,
        _ => 1.0,
    };
    let lane_weight = laning * logistic((LANE_END.0 - stage) / LANE_END.1);
    let lead = (situation.gold_lead / 6000.0).clamp(-1.0, 1.0);
    let team =
        logistic((stage - TEAMFIGHT_START.0) / TEAMFIGHT_START.1) * (1.0 + 0.15 * lead.max(0.0));
    let roaming = (-((stage - 17.0) / 9.0).powi(2)).exp();
    let jungle = if lane == Lane::Jungle {
        0.4 * (1.0 - logistic((stage - 18.0) / 3.0))
    } else {
        0.0
    };
    let hunted = 0.8 * danger(&situation.threats) * (-ahead / THREAT_FADE).exp();
    // Behind, the fights that find me are the ones I do not choose.
    let encounter = (0.15 + 0.3 * roaming + jungle + hunted) * (1.0 + 0.25 * (-lead).max(0.0));

    let sum = lane_weight + encounter + team;
    [lane_weight / sum, encounter / sum, team / sum]
}
