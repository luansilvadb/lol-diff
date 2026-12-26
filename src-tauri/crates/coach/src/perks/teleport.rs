//! What Teleport is worth. It does nothing in a fight; what it does is to be in one more, or back
//! in the lane sooner. Both are counted from figures the engine already has, a use at a time:
//!
//! * A team fight I would have missed. My team fights as often as its five are in a fight, over
//!   how many of a side each one has; what is left after my own is what I miss. Each is worth the
//!   difference between my team with me and without me, for the part still to come when I arrive.
//! * The walk back to the lane. The gold of the lane that comes in meanwhile is missed, and what it
//!   would have bought from then on.
//!
//! The spell has to come back in between: fights take the first uses, returns what is left.

use advisor::economy::income::gold_at;
use advisor::{
    people, scene_weights, visit_gap, worth_of, Lane, Scene, Situation, Span, LANES_LAST,
};

use crate::future::Actor;
use crate::judge::MatchJudge;
use crate::known::LANES;

/// Minutes until it can be used again: the figure of the shop, and once it is unleashed, by level.
const COOLDOWN: f64 = 5.0;
const UNLEASHED_AT: f64 = 10.0;
const UNLEASHED: [f64; 2] = [5.5, 4.0];
/// The last level that shortens it.
const LEVELS: f64 = 18.0;
/// Seconds standing still before arriving.
const CHANNEL: f64 = 3.0;
/// Part of a fight still to come for whoever has to see it begin, cast this and walk in.
const LEFT: f64 = 0.5;
/// Units from the fountain to the outer tower of a side lane and of the middle one, along the lane.
const WAY: [f64; 2] = [10_000.0, 8_100.0];
/// Gold that comes a minute wherever one stands.
const PASSIVE: f64 = 122.0;

fn cooldown(me: &Actor, minute: f64) -> f64 {
    if minute < UNLEASHED_AT {
        return COOLDOWN;
    }
    let part = (f64::from(me.level_at(minute)) - 1.0) / (LEVELS - 1.0);
    UNLEASHED[0] + (UNLEASHED[1] - UNLEASHED[0]) * part.min(1.0)
}

/// Team fights of my team a minute that I am not in.
fn missed(lane: Lane, situation: &Situation, now: f64, minute: f64) -> f64 {
    let often = |lane: Lane| *Scene::Teamfight.of(&scene_weights(lane, now, situation, minute));
    let all: f64 = LANES.into_iter().map(often).sum();
    (all / people(minute).max(1.0) - often(lane)).max(0.0)
}

/// Gold of the lane that comes in while walking back to it.
fn walk(lane: Lane, minute: f64, speed: f64) -> f64 {
    let [side, middle] = WAY;
    let way = if lane == Lane::Middle { middle } else { side };
    let saved = (way / speed.max(1.0) - CHANNEL).max(0.0) / 60.0;
    let income = gold_at(lane, minute + 0.5) - gold_at(lane, minute - 0.5) - PASSIVE;
    saved * income.max(0.0)
}

/// Seconds a minute it brings in each of `spans`, for somebody this fast in each of them.
pub(super) fn teleport(
    judge: &MatchJudge,
    situation: &Situation,
    spans: &[(Span, f64)],
) -> Vec<f64> {
    let me = &judge.me;
    let now = me.player.minute;
    // How often a use is free for something that comes up this often.
    let caught = |often: f64, minute: f64| often / (1.0 + often * cooldown(me, minute));
    let speed = |minute: f64| {
        let after = spans.iter().find(|(span, _)| span.minute >= minute);
        after.or(spans.last()).map_or(0.0, |(_, speed)| *speed)
    };
    let returned = |until: f64| -> f64 {
        let minutes = (now as u32..until.min(LANES_LAST) as u32).map(|m| f64::from(m) + 0.5);
        let gold = minutes.map(|minute| {
            let fights = caught(missed(me.lane, situation, now, minute), minute);
            let free = (1.0 / cooldown(me, minute) - fights).max(0.0);
            free.min(1.0 / visit_gap(minute)) * walk(me.lane, minute, speed(minute))
        });
        gold.sum()
    };
    let one = |(span, _): &(Span, f64)| {
        let minute = span.minute;
        let fights = caught(missed(me.lane, situation, now, minute), minute);
        fights * LEFT * judge.presence(minute).max(0.0) + worth_of(returned(minute))
    };
    spans.iter().map(one).collect()
}
