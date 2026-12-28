//! The picture of the fighters every one of them acts on during one step, so no one moves first.

use super::board::Board;
use super::constants::{FOCUS_FADE, LAST_BREATH, LOST_OUTPUT, MAX_UNITS};
use super::haunt;
use super::lasting::lasting;
use super::raise::{boost, raise};
use super::roster::Roster;
use super::smooth::{covered, ramp, Bounds};
use super::state::{EGG, WOUND};
use crate::input::{Bonus, ControlKind, StateKind};
use crate::model::amount::Live;
use crate::rules::movement::soft_capped;
use crate::rules::sustain::wounded;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct View {
    pub health: f64,
    /// Share of health missing, 0..=1.
    pub missing: f64,
    /// The same with no help from the others, and by how much all of theirs would lower it.
    pub need: f64,
    pub eased: f64,
    /// Share of full output: a team loses some as its members run out of health.
    pub out: f64,
    /// Share of the step in which it can act (present, not stunned, already reacting).
    pub free: f64,
    /// Share of the step it was expected to act in before falling or leaving.
    pub lasts: f64,
    /// Movement per second, and the share of normal walking it can do.
    pub speed: f64,
    /// The same with nothing slowing or holding it.
    pub pace: f64,
    pub mobility: f64,
    /// Share of the step in which nothing keeps it from moving.
    pub unheld: f64,
    /// How much its allies can still do for it, how much attention of the enemies it can draw, and
    /// the share of what is aimed at it that lands.
    pub helped: f64,
    pub weight: f64,
    /// Share of the step in which there is someone to aim at: 0 when dead or out of reach.
    pub there: f64,
    /// Share of the damage aimed at it that is not ignored.
    pub hit: f64,
    /// Share of the step in which it can be hit, by what does not wait for it to be back.
    pub caught: f64,
    /// Share of controls that take hold, and of the healing it gets that Grievous Wounds leave.
    pub controllable: f64,
    pub healed: f64,
    /// How much of the step it is an egg: no ally heals it and nothing binds it.
    pub egg: f64,
    /// Gained from stacks and temporary changes.
    pub bonus: Bonus,
    pub range: f64,
    /// Percent of armor and magic resistance cut by abilities.
    pub armor_cut: f64,
    pub magic_cut: f64,
    /// Points of armor and magic resistance taken away, and the share off shields gained.
    pub armor_strip: f64,
    pub magic_strip: f64,
    pub shield_break: f64,
    /// Share of the step in which its health cannot be taken below the last sliver.
    pub undying: f64,
    /// Share of the basic attacks aimed at it that miss.
    pub dodge: f64,
    /// Share of the step in which what flies at it is stopped, and in which only those near touch it.
    pub walled: f64,
    pub shrouded: f64,
    pub stacks: f64,
    /// Whether its stacks are at their most.
    pub full: f64,
    /// What is left of its casts and attacks, where it goes on past death with only one of them.
    pub casting: f64,
    pub swinging: f64,
}

impl View {
    pub fn live(&self) -> Live {
        Live {
            ad: self.bonus.attack_damage,
            ap: self.bonus.ability_power,
            stacks: self.stacks,
            missing: self.missing,
        }
    }
}

/// `from` is when the step begins, `ready` the share of it each side has left after its reaction
/// delay.
pub(crate) fn look(
    roster: &Roster,
    board: &Board,
    from: f64,
    dt: f64,
    ready: [f64; 2],
    views: &mut [View; MAX_UNITS],
) {
    views[..roster.units.len()].fill(View::default());
    boost(views, roster, &board.mods, dt);
    for (i, unit) in roster.units.iter().enumerate() {
        let (state, memory) = (&board.state[i], &board.memory[i]);
        // In the fights in which it still stands: what the others see and what it acts on.
        let up = state.up;
        // Halfway through the step, at the pace it has been going.
        let ahead = (0.5 * dt * state.losing).at_most(0.5 * (state.health - state.shelter));
        let share = state
            .standing_share(state.health - ahead, unit.stats.health + state.extra)
            .clamp(0.0, 1.0);
        let missing = 1.0 - share;
        let team = roster.team(roster.side(i)).len() as f64;
        let view = &mut views[i];
        view.health = share * (unit.stats.health + state.extra);
        view.missing = missing;
        view.need = missing;
        let nursed = board.nursed[roster.side(i)];
        if nursed > 0.0 {
            let half = 0.5 * board.longer / (unit.stats.health + state.extra);
            view.need += half * state.spared;
            view.eased = half * nursed;
        }
        // Whoever fell for want of something not ready is as good as one with nothing left.
        let past = board.haunt[i].uses;
        (view.casting, view.swinging) = haunt::able(unit, past);
        let spent = (up * missing * missing + 1.0 - up - past).at_least(0.0);
        view.out = 1.0 - LOST_OUTPUT * (1.0 - 1.0 / team) * spent;
        raise(view, roster, board, i, dt);
        let is = |kind: StateKind| covered(state.kinds.left[kind as usize], dt);
        // Who had no stasis ready stayed, and is there to be hit all along.
        let away = 1.0 - state.stayed;
        let still = is(StateKind::Stasis);
        let stasis = still * away;
        let gone = is(StateKind::Untargetable).at_least(stasis);
        let stunned = covered(state.stunned(), dt);
        // The fights in which it fell go on only while someone else is up.
        let others = roster.team(roster.side(i)).filter(|&j| j != i);
        let slack = LAST_BREATH * unit.stats.health;
        let allies = ramp(others.map(|j| board.state[j].health).sum(), 0.0, slack);
        let lasts = lasting(roster, board, i, dt);
        view.lasts = lasts;
        let idle = covered(
            state.kinds.left[StateKind::Stasis as usize] + state.owed,
            dt,
        ) * away;
        let able = ready[roster.side(i)] * (1.0 - stunned) * lasts;
        view.free = able * (up * (1.0 - idle) + (1.0 - up) * allies);
        // What it owes for having acted too long is not paid by standing still.
        let moves = able * (up * (1.0 - stasis) + (1.0 - up) * allies);
        view.dodge = is(StateKind::Evasive);
        view.walled = is(StateKind::Walled);
        view.shrouded = is(StateKind::Shrouded);
        view.undying = is(StateKind::Undying);
        let burst: f64 = unit
            .offense
            .speed
            .iter()
            .map(|(share, seconds)| share * covered(seconds - from, dt))
            .sum();
        let slowed = 1.0 - state.slow_share * covered(state.slowed(), dt);
        let rooted = covered(state.held(ControlKind::Root), dt);
        let held = (1.0 - rooted) * (1.0 - state.planted.share(dt)) * moves;
        let base = unit.stats.move_speed + view.bonus.flat_move_speed;
        let raw = base * (1.0 + view.bonus.move_speed + burst);
        view.pace = soft_capped(raw);
        view.speed = soft_capped(raw * slowed) * held;
        view.mobility = slowed * held;
        view.unheld = held;
        // A fighter draws less attention as it runs out of health, but never none while up. With
        // another life to come it is not running out of it yet.
        let lives = memory.revives.iter().zip(&unit.defense.revives);
        let more: f64 = lives.map(|(unused, life)| unused * life.share).sum();
        view.helped = if state.health > 0.0 {
            ramp(share + more, 0.0, FOCUS_FADE).at_least(1.0e-6) * (1.0 - gone) * up
        } else {
            0.0
        };
        view.weight = view.helped * (1.0 - 0.8 * is(StateKind::Invisible));
        // Not scaled by health: a hit shrunk to nothing would never get through a shield.
        view.there = if state.health > 0.0 {
            (1.0 - gone) * up
        } else {
            0.0
        };
        // Being out of reach starts as a step does, so whoever picks a target in this one picks it
        // once it is back, and all of that lands. What was on its way or burning did not wait.
        view.hit = 1.0 - is(StateKind::Invulnerable);
        view.caught = 1.0 - gone;
        view.controllable = 1.0 - is(StateKind::CcImmune);
        view.egg = covered(state.kinds.left[EGG], dt);
        view.healed = wounded(covered(state.holds.left[WOUND], dt)) * (1.0 - view.egg);
    }
}
