//! The loop: picture, everyone acts, everything lands, measure, until one team is down.

use super::act::act;
use super::aim::{aims, Aim};
use super::board::{Board, Opening};
use super::coef::coefs;
use super::constants::{MAX_SIDE, MAX_UNITS};
use super::grid::steps;
use super::inbox::Inbox;
use super::ledger::Ledger;
use super::measure::Measure;
use super::motion::{advance, dashes};
use super::roster::Roster;
use super::settle::{leech, settle};
use super::smooth::ramp;
use super::statuses;
use super::step::Step;
use super::surplus::surplus;
use super::tally::Tally;
use super::view::{look, View};

pub(crate) fn run<L: Ledger>(
    roster: &Roster,
    opening: &Opening,
    scale: f64,
    ledger: &mut L,
) -> Measure {
    let mut board = Board::new(roster, opening);
    let mut grants = Vec::new();
    // Who is within reach, as of the latest step: nobody yet.
    let mut aim = [Aim::default(); MAX_UNITS];
    let mut measure = Measure::new(totals(roster, &health(roster, &board)));
    let mut end = health(roster, &board);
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
        if alive[0] <= 0.0 || alive[1] <= 0.0 {
            break;
        }
        let ready = opening.delay.map(|delay| ramp(from + dt - delay, 0.0, dt));
        let time = from + 0.5 * dt;
        let view = look(roster, &board, time, dt, ready);
        hold_bonus_health(roster, &mut board, &view);
        // Everyone walks to where they stand in the middle of this step, so reach is judged there.
        advance(roster, &mut board, &view, &aim, walked + 0.5 * dt);
        walked = 0.5 * dt;
        aim = aims(roster, &board, &view);
        let coef = coefs(roster, &board.state, &view, &aim, time);
        let mut step = Step {
            roster,
            board: &mut board,
            view,
            aim,
            coef,
            inbox: [Inbox::default(); MAX_UNITS],
            grants: &mut grants,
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
        let share = cut_at_death(roster, &before, &mut end, (&excess, &revived));
        board.fallen = [0, 1].map(|side| {
            let team = roster.team(side);
            let died = team.filter(|&i| before[i] > 0.0 && end[i] <= 0.0);
            died.count() as f64
        });
        let left = totals(roster, &end);
        measure.add(roster, &tally, &control, left, contact, (dt, share));
        ledger.commit(share, &tally.dealt);
        let done = totals(roster, &end);
        if done[0] <= 0.0 || done[1] <= 0.0 {
            break;
        }
    }
    measure.surplus = [0, 1].map(|side| surplus(roster, &board, &end, side));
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
/// Returns that part, and puts `end` as it stood then.
fn cut_at_death(
    roster: &Roster,
    before: &[f64; MAX_UNITS],
    end: &mut [f64; MAX_UNITS],
    (excess, revived): (&[f64; 2], &[bool; MAX_UNITS]),
) -> f64 {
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
    if share < 1.0 {
        for side in 0..2 {
            // A fallen team's end is clamped to zero, so its own death is the measure of time.
            let part = if after[side] > 0.0 {
                share
            } else {
                (share / lasted[side]).min(1.0)
            };
            // Healing stops with the fight as damage does; a revival is kept whole, being owed
            // either way.
            for i in roster.team(side) {
                if !revived[i] || end[i] < before[i] {
                    end[i] = before[i] + (end[i] - before[i]) * part;
                }
            }
        }
    }
    share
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
