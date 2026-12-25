//! Positions on a line. Side A advances toward positive `x`, side B toward negative.

use super::constants::{KITE_SPEED, LEASH};
use super::smooth::{covered, ramp};
use super::turn::{Step, Turn};
use crate::rules::movement::soft_capped;

/// Where the fighter ends this step.
pub(crate) fn walk(step: &Step, turn: &Turn, time: f64) -> f64 {
    let unit = &step.roster.units[turn.i];
    let view = &step.picture.view[turn.i];
    let state = &step.board.state[turn.i];
    let forward = if step.roster.side(turn.i) == 0 {
        1.0
    } else {
        -1.0
    };
    let at = forward * view.x;
    let foes = &turn.foes;

    let (mut target, mut total) = (0.0, 0.0);
    for k in 0..foes.count {
        // A target backing away is chased to where it is going, or a long step never gets there.
        let other = &step.picture.view[foes.first + k];
        target += foes.share[k] * (forward * other.x + (forward * other.drift).max(0.0));
        total += foes.share[k];
    }
    if total <= 0.0 {
        return view.x;
    }
    let range = stance(unit.range);
    let wanted = target / total - range;
    // Kiting: stay at the edge of its own range from whoever reaches less.
    let mut goal = wanted;
    for k in 0..foes.count {
        let j = foes.first + k;
        let outranged = ramp(unit.range - step.roster.units[j].range, 0.0, 200.0);
        // Whoever is coming closer is kept away from where it is going.
        let other = &step.picture.view[j];
        let edge = forward * other.x + (forward * other.drift).min(0.0) - range;
        let kept = wanted - outranged * step.picture.view[j].alive * (wanted - edge).max(0.0);
        goal = goal.min(kept);
    }

    let burst: f64 = unit
        .perks
        .speed
        .iter()
        .map(|(share, seconds)| share * ramp(seconds - time + 0.25, 0.0, 0.5))
        .sum();
    let slowed = state.slow_share * covered(state.slow_left, turn.dt);
    let raw = unit.stats.move_speed * (1.0 + view.bonus.move_speed + burst) * (1.0 - slowed);
    let free = turn.free * (1.0 - covered(state.root, turn.dt));
    let speed = soft_capped(raw) * free;

    // With hardly anyone to go after, the fighter hardly moves.
    let gap = (goal - at) * total.min(1.0);
    let partner = helping(step, turn, gap);
    let part = if speed + partner > 0.0 {
        speed / (speed + partner)
    } else {
        0.0
    };
    let mut moved = (gap * part).clamp(-KITE_SPEED * speed * turn.dt, speed * turn.dt);
    let dash = turn.dash * (1.0 - covered(state.root, turn.dt));
    moved += (gap - moved).clamp(-dash, dash);

    let floor = forward * state.start_x - LEASH;
    forward * (at + moved).max(floor)
}

/// The distance from a target a fighter settles at, just inside its range.
fn stance(range: f64) -> f64 {
    (range - 10.0).max(0.0)
}

/// Speed of the targets that are changing the same distance the same way. Each side then covers its
/// part of the gap, instead of both covering all of it and overshooting back and forth.
fn helping(step: &Step, turn: &Turn, gap: f64) -> f64 {
    let foes = &turn.foes;
    let way = gap.signum();
    (0..foes.count)
        .map(|k| {
            let other = &step.roster.units[foes.first + k];
            let wants = way * (foes.distance[k] - stance(other.range));
            foes.share[k] * other.stats.move_speed * ramp(wants, 0.0, 50.0)
        })
        .sum()
}
