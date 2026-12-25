//! The loop: picture, everyone acts, everything lands, measure, until one team is down or the
//! fight is over anyway.

use super::act::act;
use super::aim::{aims, Aim};
use super::board::{Board, Opening};
use super::clock::Clock;
use super::coef::coefs;
use super::constants::{MAX_SIDE, MAX_UNITS};
use super::escape::Leaving;
use super::focus::pulls;
use super::grid::steps;
use super::inbox::Inbox;
use super::ledger::Ledger;
use super::measure::{Measure, Seen};
use super::motion::{advance, dashes};
use super::roster::Roster;
use super::settle::{leech, settle};
use super::shared::hand_out;
use super::smooth::ramp;
use super::standing::standing;
use super::statuses;
use super::step::Step;

use super::tally::Tally;
use super::view::{look, View};

pub(crate) fn run<L: Ledger>(
    roster: &Roster,
    opening: &Opening,
    scale: f64,
    ledger: &mut L,
) -> Measure {
    let mut board = Board::new(roster, opening);
    let (mut grants, mut waiting) = (Vec::new(), Vec::new());
    // Who is within reach, as of the latest step: nobody yet.
    let mut aim = [Aim::default(); MAX_UNITS];
    let mut end = health(roster, &board);
    let mut measure = Measure::new(standing(roster, &board, &end), totals(roster, &end));
    let mut clock = Clock::new(opening.half);
    let mut leaving = Leaving::default();
    let pulls = pulls(roster);
    // Second half of the previous step, still to be walked.
    let mut walked = 0.0;
    for (from, dt) in steps(scale) {
        let before = end;
        // Who had not used a revival yet.
        let unrevived: [bool; MAX_UNITS] = std::array::from_fn(|i| {
            let memory = board.memory.get(i);
            memory.is_some_and(|m| m.revive > 0.0)
        });
        let alive = totals(roster, &before);
        if alive[0] <= 0.0 || alive[1] <= 0.0 || clock.over() {
            break;
        }
        let ready = opening.delay.map(|delay| ramp(from + dt - delay, 0.0, dt));
        let time = from + 0.5 * dt;
        let view = look(roster, &board, time, dt, ready);
        hold_bonus_health(roster, &mut board, &view);
        // Everyone walks to where they stand in the middle of this step, so reach is judged there.
        advance(roster, &mut board, &view, &aim, walked + 0.5 * dt);
        walked = 0.5 * dt;
        aim = aims(roster, &board, &view, &pulls);
        let coef = coefs(roster, &board.state, &view, &aim, time);
        let mut step = Step {
            roster,
            board: &mut board,
            view,
            aim,
            coef,
            inbox: [Inbox::default(); MAX_UNITS],
            grants: &mut grants,
            waiting: &mut waiting,
            control: [0.0; MAX_UNITS],
            impaired: [0.0; MAX_UNITS],
            immobilized: [0.0; MAX_UNITS],
            supported: [0.0; MAX_UNITS],
            dash: [[0.0; MAX_SIDE]; MAX_UNITS],
            under_fire: under_fire(roster, &view, &aim),
            ledger: &mut *ledger,
            dt,
            time,
        };
        for i in 0..roster.units.len() {
            act(&mut step, i);
        }
        hand_out(&mut step);
        let mut tally = Tally::default();
        leech(&step, &mut tally);
        let excess = [0, 1].map(|side| settle(&mut step, side, &mut tally));
        statuses::granted(&mut step);
        let (control, lengths) = (step.control, step.dash);
        let contact = step.under_fire[0].max(step.under_fire[1]);
        dashes(roster, &mut board, &view, &lengths);

        end = health(roster, &board);
        let revived: [bool; MAX_UNITS] = std::array::from_fn(|i| {
            let memory = board.memory.get(i);
            unrevived[i] && memory.is_some_and(|m| m.revive <= 0.0)
        });
        let now = standing(roster, &board, &end);
        let (share, parts) = cut_at_death(roster, &before, &mut end, (&excess, &revived));
        let lost = [0, 1].map(|side| measure.loss(roster, side));
        let touching = contact * dt * share;
        let still = leaving.pass(roster, &board, (&view, &aim), lost, touching);
        let chance = clock.pass(touching);
        let seen = Seen {
            tally: &tally,
            control: &control,
            seconds: dt * share,
            share,
            parts,
            chance: still.map(|still| still * chance),
            so_far: chance,
            clock: &clock,
        };
        let left = totals(roster, &end);
        board.fallen = measure.add(roster, &seen, &now, left);
        ledger.commit(roster.split, seen.chance.map(|c| c * share), &tally.dealt);
        if left[0] <= 0.0 || left[1] <= 0.0 {
            break;
        }
    }
    measure
}

/// Bonus health gained during the fight comes with the health to fill it, and takes only what
/// no longer fits when it goes.
fn hold_bonus_health(roster: &Roster, board: &mut Board, view: &[View; MAX_UNITS]) {
    for (i, state) in board.state.iter_mut().enumerate().take(roster.units.len()) {
        let now = view[i].bonus.health;
        if now == state.extra || state.health <= 0.0 {
            continue;
        }
        state.health += (now - state.extra).max(0.0);
        state.extra = now;
        state.health = state.health.min(roster.units[i].stats.health + now);
    }
}

/// A team that fell did so part of the way through the step: everything stops at that moment.
/// Returns that part, for the step and for the health of each side, and puts `end` as it stood.
fn cut_at_death(
    roster: &Roster,
    before: &[f64; MAX_UNITS],
    end: &mut [f64; MAX_UNITS],
    (excess, revived): (&[f64; 2], &[bool; MAX_UNITS]),
) -> (f64, [f64; 2]) {
    let (alive, after) = (totals(roster, before), totals(roster, end));
    // The share of the step each team lasted.
    let lasted = [0, 1].map(|side| {
        if after[side] > 0.0 {
            1.0
        } else {
            alive[side] / (alive[side] + excess[side])
        }
    });
    let share = lasted[0].min(lasted[1]);
    // A fallen team's end is clamped to zero, so its own death is the measure of time.
    let parts = [0, 1].map(|side| (share / lasted[side]).min(1.0));
    if share < 1.0 {
        for (side, part) in parts.into_iter().enumerate() {
            // Healing stops with the fight as damage does; a revival is kept whole, being owed
            // either way.
            for i in roster.team(side) {
                if !revived[i] || end[i] < before[i] {
                    end[i] = before[i] + (end[i] - before[i]) * part;
                }
            }
        }
    }
    (share, parts)
}

/// How much of each side some enemy can hurt right now.
fn under_fire(roster: &Roster, view: &[View; MAX_UNITS], aim: &[Aim; MAX_UNITS]) -> [f64; 2] {
    [0, 1].map(|side| {
        roster
            .team(1 - side)
            .map(|i| aim[i].open(roster.units[i].reach + view[i].range))
            .fold(0.0, f64::max)
    })
}

fn health(roster: &Roster, board: &Board) -> [f64; MAX_UNITS] {
    let mut health = [0.0; MAX_UNITS];
    for (health, state) in health.iter_mut().zip(&board.state).take(roster.units.len()) {
        *health = state.health;
    }
    health
}

fn totals(roster: &Roster, health: &[f64; MAX_UNITS]) -> [f64; 2] {
    [0, 1].map(|side| roster.team(side).map(|i| health[i]).sum())
}
