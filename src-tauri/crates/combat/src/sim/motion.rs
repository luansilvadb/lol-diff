//! How far apart each pair is. Every pair moves on its own, integrated exactly over the step, so
//! nothing overshoots and no one's position depends on whom it happens to be hitting.

use super::aim::Aim;
use super::board::Board;
use super::constants::{HOLD, KITE_SPEED, LEASH, MAX_SIDE, MAX_UNITS, OUTRANGE_BAND, WALK};
use super::roster::Roster;
use super::smooth::ramp;
use super::view::View;

/// One side of a pair: where it wants to stand, how fast it moves and how free it is to walk.
#[derive(Clone, Copy)]
struct Walker {
    stance: f64,
    speed: f64,
    mobility: f64,
    /// Share of its speed it spends on closing the distance of this pair.
    eager: f64,
}

/// `aim` is the latest picture of who is within whose reach.
pub(crate) fn advance(
    roster: &Roster,
    board: &mut Board,
    views: &[View; MAX_UNITS],
    aim: &[Aim; MAX_UNITS],
    dt: f64,
) {
    // How busy each fighter is, by the enemy its attacks reach.
    let mut busy = [[0.0; MAX_SIDE]; MAX_UNITS];
    for (i, busy) in busy.iter_mut().enumerate().take(roster.units.len()) {
        let range = roster.units[i].stats.attack_range + views[i].range;
        for (k, busy) in busy.iter_mut().enumerate().take(aim[i].count) {
            *busy = aim[i].share[k] * aim[i].reach(k, range);
        }
    }
    let walker = |i: usize, towards: usize| {
        let others = busy[i].iter().sum::<f64>() - busy[i][towards];
        Walker {
            stance: roster.units[i].stance + views[i].range,
            speed: views[i].speed,
            mobility: views[i].mobility,
            // Walking to someone else is slower for whoever is busy.
            eager: 1.0 - HOLD * others.clamp(0.0, 1.0),
        }
    };
    for (a, i) in roster.team(0).enumerate() {
        for (b, j) in roster.team(1).enumerate() {
            let (one, two) = (walker(i, b), walker(j, a));
            let (long, short) = if one.stance >= two.stance {
                (one, two)
            } else {
                (two, one)
            };
            let kiting = ramp(long.stance - short.stance, 0.0, OUTRANGE_BAND);
            let room = ramp(LEASH - board.retreated[a][b], 0.0, 200.0);
            let retreat = KITE_SPEED * long.speed * kiting * room;
            let distance = &mut board.distance[a][b];
            // Who outranges closes at a walking pace: it arrives in reach first either way, and
            // its own speed should not bring the other's blows sooner.
            let approach = (long.speed + kiting * (WALK * long.mobility - long.speed)) * long.eager;
            let chase = short.speed * short.eager;
            let mut left = dt;
            if *distance > long.stance {
                let closing = approach + chase;
                let needed = (*distance - long.stance) / closing.max(1.0e-9);
                *distance -= closing * left.min(needed);
                left = (left - needed).max(0.0);
            }
            if left > 0.0 {
                let was = *distance;
                *distance = within(was, left, retreat, chase, long.stance, short.stance);
                board.retreated[a][b] += retreat * left;
            }
        }
    }
}

/// The distance after `time` once the long side is in range: it backs off at `retreat` while the
/// short side follows at `chase` until it is at `short`; the long side never leaves `long`.
fn within(distance: f64, time: f64, retreat: f64, chase: f64, long: f64, short: f64) -> f64 {
    let mut distance = distance;
    let mut time = time;
    if distance < short && retreat > 0.0 {
        // The short side does not move while it already reaches.
        let needed = (short - distance) / retreat;
        distance += retreat * time.min(needed);
        time = (time - needed).max(0.0);
    }
    let net = retreat - chase;
    if net > 0.0 {
        (distance + net * time).min(long)
    } else if distance > short {
        (distance + net * time).max(short)
    } else {
        distance
    }
}

/// Dashes close on the target without going past where the one dashing wants to stand. In each
/// pair the longer stance moves first, so neither side is favored by the order of the lists.
pub(crate) fn dashes(
    roster: &Roster,
    board: &mut Board,
    views: &[View; MAX_UNITS],
    lengths: &[[f64; MAX_SIDE]; MAX_UNITS],
) {
    let stance = |i: usize| roster.units[i].stance + views[i].range;
    for (a, i) in roster.team(0).enumerate() {
        for (b, j) in roster.team(1).enumerate() {
            let mut both = [(stance(i), lengths[i][b]), (stance(j), lengths[j][a])];
            if both[0].0 < both[1].0 {
                both.swap(0, 1);
            }
            let distance = &mut board.distance[a][b];
            for (stance, length) in both {
                // A negative length is a blink away, as far as there is room to go.
                if length < 0.0 {
                    *distance = (*distance - length).min(distance.max(2.0 * LEASH));
                } else if *distance > stance {
                    *distance = (*distance - length).max(stance);
                }
            }
        }
    }
}
