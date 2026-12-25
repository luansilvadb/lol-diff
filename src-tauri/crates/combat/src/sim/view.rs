//! The picture of the fighters every one of them acts on during one step, so no one moves first.

use super::board::Board;
use super::constants::{FOCUS_FADE, LOST_OUTPUT, MAX_UNITS};
use super::roster::Roster;
use super::smooth::{covered, ramp};
use crate::input::{Bonus, StateKind};
use crate::model::amount::Live;
use crate::model::aura;
use crate::model::cast::ModStat;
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
    /// Movement per second, and the share of normal walking it can do.
    pub speed: f64,
    pub mobility: f64,
    /// How much attention it can draw, and the share of what is aimed at it that lands.
    pub weight: f64,
    pub hit: f64,
    /// Share of controls that take hold.
    pub controllable: f64,
    /// Gained from stacks and temporary changes.
    pub bonus: Bonus,
    pub range: f64,
    /// Percent of armor and magic resistance cut by abilities.
    pub armor_cut: f64,
    pub magic_cut: f64,
    pub stacks: f64,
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
) -> [View; MAX_UNITS] {
    let mut views = [View::default(); MAX_UNITS];
    for (i, unit) in roster.units.iter().enumerate() {
        let (state, memory) = (&board.state[i], &board.memory[i]);
        let share = (state.health / unit.stats.health).clamp(0.0, 1.0);
        let missing = 1.0 - share;
        let team = roster.team(roster.side(i)).len() as f64;
        let view = &mut views[i];
        view.health = state.health;
        view.missing = missing;
        view.out = 1.0 - LOST_OUTPUT * (1.0 - 1.0 / team) * missing * missing;
        let mut bonus = Bonus::default();
        for (stack, now) in unit.offense.stacks.iter().zip(&memory.stacks) {
            // What time alone will add counts from the middle of the step, not from the next one.
            let middle = (now + 0.5 * dt * stack.per_second).min(stack.max);
            aura::add(&mut bonus, &stack.each, middle);
            view.stacks += middle;
        }
        for (stored, on) in unit.offense.stored.iter().zip(&memory.stored) {
            let full = on.iter().map(|&s| ramp(s, stored.max - 1.0, 1.0));
            aura::add(&mut bonus, &stored.at_max, full.fold(0.0, f64::max));
        }
        for (&(left, size), modifier) in memory.mods.iter().zip(&roster.mods) {
            if left <= 0.0 {
                continue;
            }
            let size = size * covered(left, dt);
            match modifier.stat {
                ModStat::AttackDamage => bonus.attack_damage += size,
                ModStat::AbilityPower => bonus.ability_power += size,
                ModStat::AttackSpeed => bonus.attack_speed += size,
                ModStat::MoveSpeed => bonus.move_speed += size,
                ModStat::Armor => bonus.armor += size,
                ModStat::MagicResist => bonus.magic_resist += size,
                ModStat::Reduction => bonus.damage_reduction += size,
                ModStat::Damage => bonus.damage_share += size,
                ModStat::Range => view.range += size,
                ModStat::ArmorCut => view.armor_cut = view.armor_cut.max(size.min(1.0)),
                ModStat::MagicCut => view.magic_cut = view.magic_cut.max(size.min(1.0)),
            }
        }
        view.bonus = bonus;
        let is = |kind: StateKind| covered(state.kinds[kind as usize], dt);
        let stasis = is(StateKind::Stasis);
        let gone = is(StateKind::Untargetable).max(stasis);
        view.free = ready[roster.side(i)] * (1.0 - covered(state.stun, dt)) * (1.0 - stasis);
        let burst: f64 = unit
            .offense
            .speed
            .iter()
            .map(|(share, seconds)| share * ramp(seconds - time + 0.25, 0.0, 0.5))
            .sum();
        let slowed = 1.0 - state.slow_share * covered(state.slow_left, dt);
        let held = (1.0 - covered(state.root, dt)) * view.free;
        let raw = unit.stats.move_speed * (1.0 + view.bonus.move_speed + burst) * slowed;
        view.speed = soft_capped(raw) * held;
        view.mobility = slowed * held;
        // A fighter draws less attention as it runs out of health, but never none while up.
        view.weight = if state.health > 0.0 {
            ramp(share, 0.0, FOCUS_FADE).max(1.0e-6) * (1.0 - gone)
        } else {
            0.0
        };
        view.hit = (1.0 - is(StateKind::Invulnerable)) * (1.0 - gone);
        view.controllable = 1.0 - is(StateKind::CcImmune);
    }
    views
}
