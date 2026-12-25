//! The picture of the world every fighter acts on during one step.

use super::constants::{DYING_BAND, MAX_UNITS};
use super::roster::{Board, Roster};
use super::smooth::{covered, ramp};
use crate::input::Bonus;
use crate::model::aura;

/// Health share below which a fighter stops drawing attention: it is as good as gone.
const GONE: f64 = 0.005;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct View {
    pub x: f64,
    /// Movement expected during the step; half of it is what reach is judged from.
    pub drift: f64,
    pub middle: f64,
    pub health: f64,
    pub max_health: f64,
    pub share: f64,
    /// 1 while healthy, fading to 0 over the last bit of health; it scales what the fighter does.
    pub alive: f64,
    /// Share of the step spent in stasis or waiting to come back.
    pub hidden: f64,
    /// How much of the fighter can be targeted at all.
    pub open: f64,
    /// Attributes gained from stacks.
    pub bonus: Bonus,
}

pub(crate) struct Picture {
    pub view: [View; MAX_UNITS],
    /// The best `alive` of each team: 0 ends the fight.
    pub team_alive: [f64; 2],
}

pub(crate) fn look(roster: &Roster, board: &Board, dt: f64) -> Picture {
    let mut picture = Picture {
        view: [View::default(); MAX_UNITS],
        team_alive: [0.0; 2],
    };
    for (i, unit) in roster.units.iter().enumerate() {
        let (state, memory) = (&board.state[i], &board.memory[i]);
        let max = unit.stats.health;
        let pending = unit.perks.revive.map_or(0.0, |(_, share)| share * max);
        let waiting = if pending > 0.0 {
            covered(state.revive_left, dt) * (state.revive_health / pending).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let mut bonus = Bonus::default();
        for (stack, now) in unit.perks.stacks.iter().zip(&memory.stacks) {
            // What time alone will add counts from the middle of the step, not from the next one.
            let middle = (now + 0.5 * dt * stack.per_second).min(stack.max);
            aura::add(&mut bonus, &stack.each, middle);
        }
        let hidden = covered(state.stasis_left, dt).max(waiting);
        let whole = (state.health + state.revive_health) / max;
        let alive = ramp(whole, 0.0, DYING_BAND);
        picture.view[i] = View {
            x: state.x,
            drift: dt * state.velocity,
            middle: state.x + 0.5 * dt * state.velocity,
            health: state.health,
            max_health: max,
            share: state.health / max,
            alive,
            hidden,
            open: ramp(whole, 0.0, GONE) * (1.0 - hidden),
            bonus,
        };
        let team = &mut picture.team_alive[roster.side(i)];
        *team = team.max(alive);
    }
    picture
}
