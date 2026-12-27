//! Who of a team stands near whom. A fight keeps how far each one is from each enemy, and that is
//! all there is to tell two of a team apart.

use super::board::Board;
use super::constants::{MAX_SIDE, MAX_UNITS};
use super::roster::Roster;
use super::view::View;
use crate::model::cast::Zone;
use crate::model::geometry::beside;

/// Share of its walk by which someone in a fight moves off a spot it has no reason to leave.
const DRIFT: f64 = 0.35;
/// How much farther an enemy that is barely there counts as standing.
const ABSENT: f64 = 2000.0;

/// How sure it is that someone of the team of `i` who still fights stands within `radius` of it.
pub(crate) fn accompanied(
    roster: &Roster,
    board: &Board,
    views: &[View; MAX_UNITS],
    i: usize,
    radius: f64,
) -> f64 {
    let depths = depths(roster, board, views, i);
    let own = depths[roster.local(i)];
    let others = roster.team(roster.side(i)).zip(depths);
    let missing = others.filter(|&(j, _)| j != i).map(|(j, depth)| {
        let near = beside(radius, (depth - own).abs());
        1.0 - views[j].helped * near
    });
    1.0 - missing.product::<f64>()
}

/// How much of an area's use gets to each ally of `i`: by how far apart they stand, and by the
/// time it gives them to be somewhere else.
pub(crate) fn within(
    roster: &Roster,
    board: &Board,
    views: &[View; MAX_UNITS],
    i: usize,
    zone: Zone,
) -> [f64; MAX_SIDE] {
    let team = roster.team(roster.side(i));
    let depths = depths(roster, board, views, i);
    let own = depths[roster.local(i)];
    let centre = match zone.range {
        None => own,
        // Put down where most of those who need it are, as far as it can be thrown.
        Some(range) => {
            let (mut sum, mut all) = (0.0, 0.0);
            for (depth, j) in depths.iter().zip(team.clone()) {
                let need = views[j].helped * (0.1 + views[j].missing);
                sum += need * depth;
                all += need;
            }
            let best = if all > 0.0 { sum / all } else { own };
            best.clamp(own - range, own + range)
        }
    };
    let mut near = [0.0; MAX_SIDE];
    for ((near, depth), j) in near.iter_mut().zip(depths).zip(team) {
        let caster = j == i && zone.range.is_none();
        let gone = if caster {
            0.0
        } else {
            DRIFT * views[j].speed * zone.delay / zone.radius.max(1.0)
        };
        let reached = if caster {
            1.0
        } else {
            beside(zone.radius, (depth - centre).abs())
        };
        *near = reached / (1.0 + gone * gone);
    }
    near
}

/// How much each of the team of `i` is within `radius` of it.
pub(super) fn tethered(
    roster: &Roster,
    board: &Board,
    views: &[View; MAX_UNITS],
    i: usize,
    radius: f64,
) -> [f64; MAX_SIDE] {
    let zone = Zone {
        radius,
        range: None,
        delay: 0.0,
    };
    within(roster, board, views, i, zone)
}

/// How far each member of the team of `i` stands from the enemy closest to it. Two of a team are
/// at least as far apart as their depths are.
pub(super) fn depths(
    roster: &Roster,
    board: &Board,
    views: &[View; MAX_UNITS],
    i: usize,
) -> [f64; MAX_SIDE] {
    let side = roster.side(i);
    let mut depths = [0.0; MAX_SIDE];
    for (a, depth) in depths.iter_mut().enumerate().take(roster.team(side).len()) {
        let closest = roster.foes(i).enumerate().map(|(b, j)| {
            let apart = if side == 0 {
                board.distance[a][b]
            } else {
                board.distance[b][a]
            };
            apart + ABSENT * (1.0 - views[j].weight.min(1.0))
        });
        *depth = closest.fold(f64::INFINITY, f64::min);
    }
    depths
}
