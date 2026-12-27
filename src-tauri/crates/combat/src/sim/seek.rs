//! Whoever hurts those that carry something more goes for one of them when there is one in reach.

use super::constants::MAX_SIDE;
use super::events::Events;
use super::ledger::Ledger;
use super::smooth::Bounds;
use super::spread::spread;
use super::step::Step;
use super::tags;
use super::waits::carrying;
use crate::input::{Condition, Event, Tag};
use crate::model::cast::Trigger;

/// Turns the hits `on` of one use to those that carry `tag`, in as many of the fights as there is
/// one, and returns how much of what lands on each enemy lands on it carrying the tag.
pub(crate) fn turn<L: Ledger>(
    step: &Step<L>,
    i: usize,
    tag: Tag,
    range: f64,
    on: &mut [f64; MAX_SIDE],
) -> [f64; MAX_SIDE] {
    let aim = &step.aim[i];
    let (carried, some) = carrying(step, i, tag);
    let mut nobody = 1.0;
    for (k, carried) in carried.iter().enumerate().take(aim.count) {
        nobody *= 1.0 - carried * aim.reach(k, range) * aim.present(k);
    }
    let known = 1.0 - nobody;
    // What is left on one of several is as much less on each of them, and over that much sooner: it
    // is then on any of them, as they are hit.
    let there = tags::anyone(
        step.roster,
        step.board,
        step.dt,
        1 - step.roster.side(i),
        tag,
    );
    let unknown = (there * aim.open(range) - known).at_least(0.0);
    let first = |aim| spread(aim, range, 1.0, step.roster.crowd);
    let (usual, sought) = (first(aim), first(&some));
    let mut bearing = [0.0; MAX_SIDE];
    for k in 0..aim.count {
        let chosen = known * sought[k];
        // The others an area gets are still there, each with what it happens to carry.
        let others = (on[k] - usual[k]).at_least(0.0);
        on[k] = (nobody * usual[k] + chosen + others).at_most(1.0);
        if on[k] > 0.0 {
            let tagged = chosen + unknown * usual[k] + others * carried[k];
            bearing[k] = (tagged / on[k]).at_most(1.0);
        }
    }
    bearing
}

/// How much of what sets `trigger` off landed on enemies with the tag it asks for, when the keys
/// that do so chose whom to go for by it.
pub(crate) fn found(trigger: &Trigger, events: &Events) -> Option<[f64; MAX_SIDE]> {
    let Event::Counted(counted) = trigger.event else {
        return None;
    };
    let asks = |when: &Condition| matches!(when, Condition::Tagged { .. });
    if counted.attacks || !trigger.when.iter().any(asks) {
        return None;
    }
    let (mut landed, mut bearing) = ([0.0; MAX_SIDE], [0.0; MAX_SIDE]);
    for c in events.wrote.each() {
        if counted.abilities & (1 << c) != 0 {
            for k in 0..MAX_SIDE {
                landed[k] += events.casts[c][k];
                bearing[k] += events.casts[c][k] * events.bearing[c][k];
            }
        }
    }
    for (bearing, landed) in bearing.iter_mut().zip(landed) {
        *bearing /= landed.at_least(f64::MIN_POSITIVE);
    }
    Some(bearing)
}
