//! The picture of the fighters every one of them acts on during one step, so no one moves first.

use super::board::Board;
use super::constants::{FOCUS_FADE, LAST_BREATH, LOST_OUTPUT, MAX_UNITS};
use super::lasting::{lasting, pooled};
use super::roster::Roster;
use super::smooth::{covered, ramp};
use crate::input::{Bonus, BoostStat, StateKind};
use crate::model::amount::Live;
use crate::model::aura;
use crate::model::modifier::{apply, ModStat};
use crate::rules::movement::soft_capped;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct View {
    pub health: f64,
    /// Share of health missing, 0..=1.
    pub missing: f64,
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
    pub hit: f64,
    /// Share of controls that take hold.
    pub controllable: f64,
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
    pub stacks: f64,
    /// Whether its stacks are at their most.
    pub full: f64,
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

/// `ready` is the share of the step each side has left after its reaction delay.
pub(crate) fn look(
    roster: &Roster,
    board: &Board,
    time: f64,
    dt: f64,
    ready: [f64; 2],
    views: &mut [View; MAX_UNITS],
) {
    for (i, unit) in roster.units.iter().enumerate() {
        let (state, memory) = (&board.state[i], &board.memory[i]);
        // In the fights in which it still stands: what the others see and what it acts on.
        let up = state.up;
        let share = state
            .standing_share(unit.stats.health + state.extra)
            .clamp(0.0, 1.0);
        let missing = 1.0 - share;
        let team = roster.team(roster.side(i)).len() as f64;
        views[i] = View::default();
        let view = &mut views[i];
        view.health = share * (unit.stats.health + state.extra);
        view.missing = missing;
        // Whoever fell for want of something not ready is as good as one with nothing left.
        let spent = up * missing * missing + 1.0 - up;
        view.out = 1.0 - LOST_OUTPUT * (1.0 - 1.0 / team) * spent;
        let mut bonus = Bonus::default();
        let (mut held, mut most) = (0.0, 0.0);
        for (stack, now) in unit.offense.stacks.iter().zip(&memory.stacks) {
            // What time alone will add counts from the middle of the step, not from the next one.
            let middle = (now + 0.5 * dt * stack.per_second).min(stack.max);
            aura::add(&mut bonus, &stack.each, middle);
            view.stacks += middle;
            held += middle;
            most += stack.max;
        }
        view.full = if most > 0.0 {
            ramp(held / most, 0.9, 0.1)
        } else {
            0.0
        };
        for (stored, on) in unit.offense.stored.iter().zip(&memory.stored) {
            let full = on.iter().map(|&s| ramp(s, stored.max - 1.0, 1.0));
            aura::add(&mut bonus, &stored.at_max, full.fold(0.0, f64::max));
        }
        for (&(left, size), modifier) in memory.mods.iter().zip(&roster.mods) {
            if left <= 0.0 || modifier.pooled {
                continue;
            }
            let size = size * covered(left, dt);
            match modifier.stat {
                ModStat::Stat(BoostStat::AttackRange) => view.range += size,
                ModStat::Stat(stat) => apply(&mut bonus, stat, size),
                ModStat::ArmorCut => view.armor_cut = view.armor_cut.max(size.min(1.0)),
                ModStat::MagicCut => view.magic_cut = view.magic_cut.max(size.min(1.0)),
                ModStat::ArmorStrip => view.armor_strip = view.armor_strip.max(size),
                ModStat::MagicStrip => view.magic_strip = view.magic_strip.max(size),
                ModStat::ShieldBreak => view.shield_break = view.shield_break.max(size),
            }
        }
        for pool in &roster.pools {
            let size = pooled(pool, roster, memory, dt);
            match pool.stat {
                BoostStat::AttackRange => view.range += size,
                stat => apply(&mut bonus, stat, size),
            }
        }
        view.bonus = bonus;
        let is = |kind: StateKind| covered(state.kinds[kind as usize], dt);
        // Who had no stasis ready stayed, and is there to be hit all along.
        let away = 1.0 - state.stayed;
        let still = is(StateKind::Stasis);
        let stasis = still * away;
        let gone = is(StateKind::Untargetable).max(stasis);
        let stunned = covered(state.stun, dt);
        // The fights in which it fell go on only while someone else is up.
        let others = roster.team(roster.side(i)).filter(|&j| j != i);
        let slack = LAST_BREATH * unit.stats.health;
        let allies = ramp(others.map(|j| board.state[j].health).sum(), 0.0, slack);
        let lasts = lasting(roster, board, i, dt, allies);
        view.lasts = lasts;
        let idle = covered(state.kinds[StateKind::Stasis as usize] + state.owed, dt) * away;
        let able = ready[roster.side(i)] * (1.0 - stunned) * lasts;
        view.free = able * (up * (1.0 - idle) + (1.0 - up) * allies);
        // What it owes for having acted too long is not paid by standing still.
        let moves = able * (up * (1.0 - stasis) + (1.0 - up) * allies);
        view.dodge = is(StateKind::Evasive);
        view.undying = is(StateKind::Undying);
        let burst: f64 = unit
            .offense
            .speed
            .iter()
            .map(|(share, seconds)| share * ramp(seconds - time + 0.25, 0.0, 0.5))
            .sum();
        let slowed = 1.0 - state.slow_share * covered(state.slow_left, dt);
        let held = (1.0 - covered(state.root, dt)) * moves;
        let base = unit.stats.move_speed + view.bonus.flat_move_speed;
        let raw = base * (1.0 + view.bonus.move_speed + burst);
        view.pace = soft_capped(raw);
        view.speed = soft_capped(raw * slowed) * held;
        view.mobility = slowed * held;
        view.unheld = held;
        // A fighter draws less attention as it runs out of health, but never none while up.
        view.helped = if state.health > 0.0 {
            ramp(share, 0.0, FOCUS_FADE).max(1.0e-6) * (1.0 - gone) * up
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
        // Of what is aimed at it. In the fights it stayed in all of that lands, and in the others
        // what is aimed at someone leaving may come late.
        let landing = state.stayed + away * (1.0 - still).powi(2);
        let landing = landing / (1.0 - stasis).max(1.0e-9);
        view.hit = (1.0 - is(StateKind::Invulnerable)) * landing.min(1.0);
        if is(StateKind::Untargetable) > stasis {
            view.hit *= 1.0 - gone;
        }
        view.controllable = 1.0 - is(StateKind::CcImmune);
    }
}
