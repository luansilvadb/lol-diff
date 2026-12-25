//! Per attacker and enemy, what multiplies a point of damage during the step.

use super::aim::Aim;
use super::constants::{CONDITION_BAND, MAX_SIDE, MAX_UNITS};
use super::roster::Roster;
use super::smooth::ramp;
use super::state::State;
use super::view::View;
use crate::input::Condition;
use crate::rules::mitigation::{effective, multiplier};

/// What one attacker's damage is multiplied by on each enemy.
#[derive(Clone, Copy, Default)]
pub(crate) struct Coef {
    /// By damage type, everything included.
    pub all: [[f64; 3]; MAX_SIDE],
    /// The further cut that only basic attacks meet.
    pub attack: [f64; MAX_SIDE],
    /// The part that is the attacker's doing: what resistances are measured against.
    pub raised: [f64; MAX_SIDE],
}

pub(crate) fn coefs(
    roster: &Roster,
    state: &[State; MAX_UNITS],
    views: &[View; MAX_UNITS],
    aims: &[Aim; MAX_UNITS],
    time: f64,
) -> [Coef; MAX_UNITS] {
    let mut all = [Coef::default(); MAX_UNITS];
    let mut left = [(1.0, 1.0); MAX_UNITS];
    for (j, left) in left.iter_mut().enumerate().take(roster.units.len()) {
        *left = shredded(roster, state, j);
        left.0 *= 1.0 - views[j].armor_cut;
        left.1 *= 1.0 - views[j].magic_cut;
    }
    for (i, unit) in roster.units.iter().enumerate() {
        let (view, aim) = (&views[i], &aims[i]);
        let dealt = unit.damage_share + view.bonus.damage_share;
        // An execute is the same damage spread over the whole bar: that much less is needed.
        let finishing = view.out / (1.0 - unit.offense.execute);
        for k in 0..aim.count {
            let j = aim.first + k;
            let target = &roster.units[j];
            let them = &views[j];
            let armor = effective(
                target.stats.armor + them.bonus.armor,
                0.0,
                1.0 - left[j].0,
                unit.stats.armor_pen,
                unit.stats.lethality,
            );
            let magic = effective(
                target.stats.magic_resist + them.bonus.magic_resist,
                0.0,
                1.0 - left[j].1,
                unit.stats.magic_pen,
                unit.stats.magic_pen_flat,
            );
            // Damage dealt modifiers add up (V26.09).
            // <https://wiki.leagueoflegends.com/en-us/Damage_modifier>
            let mut amp = 1.0 + dealt;
            for (_, share, when) in &unit.offense.amps {
                amp += share * holds(*when, 1.0 - them.missing, aim.distance[k], time);
            }
            let raised = amp.max(0.0) * finishing;
            let through = (1.0 - them.bonus.damage_reduction.min(1.0)) * them.hit;
            let common = raised * target.defense.take_all * through;
            let coef = &mut all[i];
            coef.all[k] = [
                common * multiplier(armor),
                common * multiplier(magic),
                common,
            ];
            coef.attack[k] = target.defense.take_attacks;
            coef.raised[k] = raised;
        }
    }
    all
}

pub(crate) fn holds(when: Condition, share: f64, distance: f64, time: f64) -> f64 {
    let band = CONDITION_BAND;
    match when {
        Condition::Always => 1.0,
        Condition::TargetBelow(line) => ramp(line + 0.5 * band - share, 0.0, band),
        Condition::TargetAbove(line) => ramp(share - line + 0.5 * band, 0.0, band),
        Condition::FartherThan(units) => ramp(distance - units + 50.0, 0.0, 100.0),
        Condition::AfterSeconds(seconds) => ramp(time - seconds + 0.5, 0.0, 1.0),
    }
}

/// Share of the armor and magic resistance left on `j` after the shred stacks on it.
fn shredded(roster: &Roster, state: &[State; MAX_UNITS], j: usize) -> (f64, f64) {
    let mut left = (1.0, 1.0);
    for m in roster.foes(j) {
        let (armor, magic, max) = roster.units[m].offense.shred;
        if max > 0.0 {
            let stacks = state[j].shred[roster.local(m)];
            left.0 *= 1.0 - (armor * stacks).min(1.0);
            left.1 *= 1.0 - (magic * stacks).min(1.0);
        }
    }
    left
}
