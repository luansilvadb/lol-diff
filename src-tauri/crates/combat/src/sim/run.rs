//! The loop: picture, everyone acts, everything lands, heals, measure.

use super::act::act;
use super::constants::{MAX_UNITS, TOP_PACE};
use super::grid::steps;
use super::inbox::Inbox;
use super::measure::Measure;
use super::recover::recover;
use super::roster::{Board, Roster};
use super::settle::settle;
use super::smooth::ramp;
use super::state::State;
use super::tally::Tally;
use super::turn::Step;
use super::view::look;
use crate::model::memory::Memory;

/// Where each fighter starts and how late each side reacts.
pub(crate) struct Opening {
    pub x: [f64; MAX_UNITS],
    pub delay: [f64; 2],
}

pub(crate) fn run(roster: &Roster, opening: &Opening, scale: f64) -> Measure {
    let mut board = Board {
        state: [State::default(); MAX_UNITS],
        memory: roster.units.iter().map(Memory::new).collect(),
    };
    let mut health = [0.0; 2];
    for (i, unit) in roster.units.iter().enumerate() {
        let state = &mut board.state[i];
        state.health = unit.start_health;
        state.mana = unit.start_mana;
        state.x = opening.x[i];
        state.start_x = opening.x[i];
        health[roster.side(i)] += unit.start_health;
    }
    let mut measure = Measure::new(health);
    // How much of the fight is still going on: the weaker team's last bit of life.
    let mut ongoing = 1.0_f64;

    for (time, dt) in steps(scale) {
        let picture = look(roster, &board, dt);
        let now = ongoing
            .min(picture.team_alive[0])
            .min(picture.team_alive[1]);
        measure.close(roster, &board, ongoing - now);
        ongoing = now;
        if ongoing <= 0.0 {
            break;
        }
        let mut before = [0.0; MAX_UNITS];
        for (before, state) in before.iter_mut().zip(&board.state) {
            *before = state.health + state.revive_health;
        }
        let mut inbox = [Inbox::default(); MAX_UNITS];
        let mut control = [0.0; MAX_UNITS];
        let mut step = Step {
            roster,
            board: &mut board,
            picture: &picture,
            inbox: &mut inbox,
            control: &mut control,
        };
        let ready = opening.delay.map(|delay| ramp(time + dt - delay, 0.0, dt));
        let mut x = [0.0; MAX_UNITS];
        for (i, x) in x.iter_mut().enumerate().take(roster.units.len()) {
            *x = act(&mut step, i, time, dt, ready[roster.side(i)]);
        }
        let mut tally = Tally::default();
        settle(&mut step, 0, dt, &mut tally);
        settle(&mut step, 1, dt, &mut tally);
        recover(&mut step, dt, &mut tally);
        for (state, x) in step.board.state.iter_mut().zip(x).take(roster.units.len()) {
            // A dash is not a pace to be kept up.
            let pace = ((x - state.x) / dt).clamp(-TOP_PACE, TOP_PACE);
            // Averaged with the last one, or two fighters can take turns stepping back and forth.
            state.velocity = 0.5 * (state.velocity + pace);
            state.x = x;
        }
        measure.add(&step, &tally, &before, dt);
    }
    measure.close(roster, &board, ongoing);
    measure
}
