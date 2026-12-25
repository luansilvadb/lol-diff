//! Which enemies the encounter is against: whoever beats me and can get to me.

use advisor::{scene_weights, Lane, Situation, Threat};

use crate::signals::usual_towers;

/// Enemies an encounter is averaged over at most, for each line-up.
pub(crate) const MOST_THREATS: usize = 3;
/// An enemy who beats me by this many seconds more is e times the threat.
const SECONDS: f64 = 5.0;

/// How much each enemy counts for, adding up to 1: `margins` is how my fight against each one
/// alone goes, `reach` how likely each is to get to me. The weight of the first one left out is
/// taken off the others, so that two enemies changing places changes nothing at once.
pub(crate) fn threats(margins: &[f64], reach: &[f64], most: usize) -> Vec<f64> {
    let worst = margins.iter().copied().fold(f64::INFINITY, f64::min);
    let raw: Vec<f64> = margins
        .iter()
        .zip(reach)
        .map(|(margin, reach)| reach * ((worst - margin) / SECONDS).exp())
        .collect();
    let mut sorted = raw.clone();
    sorted.sort_by(|a, b| b.total_cmp(a));
    let floor = sorted.get(most).copied().unwrap_or(0.0);
    let left: Vec<f64> = raw.iter().map(|w| (w - floor).max(0.0)).collect();
    let sum: f64 = left.iter().sum();
    if sum > 0.0 {
        return left.iter().map(|w| w / sum).collect();
    }
    let even = 1.0 / margins.len().max(1) as f64;
    vec![even; margins.len()]
}

/// The encounter against the rest of the match, with these enemies about.
fn odds(lane: Lane, now: f64, minute: f64, threats: &[Threat]) -> f64 {
    let situation = Situation {
        towers_down: usual_towers(now),
        threats: threats.to_vec(),
        ..Situation::default()
    };
    let [in_lane, encounter, team] = scene_weights(lane, now, &situation, minute);
    encounter / (in_lane + team).max(f64::MIN_POSITIVE)
}

/// Share of the encounters there are only because each of these is strong and hunting: the
/// planner makes room for them, so they have to be fought against whom it was made for.
pub(crate) fn hunters(lane: Lane, now: f64, minute: f64, threats: &[Threat]) -> Vec<f64> {
    let usual = odds(lane, now, minute, &[]);
    let all = odds(lane, now, minute, threats);
    let share = (1.0 - usual / all.max(f64::MIN_POSITIVE)).clamp(0.0, 1.0);
    let brought = |one: &Threat| (odds(lane, now, minute, &[*one]) - usual).max(0.0);
    let brought: Vec<f64> = threats.iter().map(brought).collect();
    let sum: f64 = brought.iter().sum();
    brought
        .iter()
        .map(|one| share * one / sum.max(f64::MIN_POSITIVE))
        .collect()
}
