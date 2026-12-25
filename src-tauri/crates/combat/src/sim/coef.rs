//! Per attacker and enemy, what multiplies a point of damage during the step.

use super::aim::Aim;
use super::constants::{CONDITION_BAND, MAX_SIDE, MAX_UNITS};
use super::roster::Roster;
use super::smooth::ramp;
use super::state::State;
use super::view::View;
use crate::input::{Condition, RampBy};
use crate::model::aura::stacked;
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
        let (own, gained) = (&unit.stats, &view.bonus);
        let dealt = unit.damage_share + gained.damage_share;
        // An execute is the same damage spread over the whole bar: that much less is needed.
        let finishing = view.out / (1.0 - unit.offense.execute);
        let empower = &unit.offense.empower;
        for k in 0..aim.count {
            let j = aim.first + k;
            let target = &roster.units[j];
            let them = &views[j];
            let armor = effective(
                target.stats.armor + them.bonus.armor,
                them.armor_strip,
                1.0 - left[j].0,
                stacked(own.armor_pen, gained.armor_pen),
                own.lethality + gained.lethality,
            );
            let magic = effective(
                target.stats.magic_resist + them.bonus.magic_resist,
                them.magic_strip,
                1.0 - left[j].1,
                stacked(own.magic_pen, gained.magic_pen),
                own.magic_pen_flat + gained.magic_pen_flat,
            );
            // Damage dealt modifiers add up (V26.09).
            // <https://wiki.leagueoflegends.com/en-us/Damage_modifier>
            let mut amp = 1.0 + dealt;
            if !unit.offense.amps.is_empty() {
                let seen = seen(roster, state, views, (i, j), aim.distance[k], time);
                for (_, share, when) in &unit.offense.amps {
                    amp += share * holds(*when, &seen);
                }
            }
            let raised = amp.max(0.0) * finishing;
            let through = (1.0 - them.bonus.damage_reduction.min(1.0)) * them.hit;
            let common = raised * target.defense.take_all * through;
            let by_kind = [multiplier(armor), multiplier(magic), 1.0];
            let coef = &mut all[i];
            coef.all[k] = std::array::from_fn(|kind| {
                common * by_kind[kind] * empower.kinds[kind] * target.defense.take_kind[kind]
            });
            coef.attack[k] = target.defense.take_attacks * empower.attacks * (1.0 - them.dodge);
            coef.raised[k] = raised;
        }
    }
    all
}

/// What the conditions of `i`'s effects can tell about enemy `j`.
pub(crate) fn seen(
    roster: &Roster,
    state: &[State; MAX_UNITS],
    views: &[View; MAX_UNITS],
    (i, j): (usize, usize),
    distance: f64,
    time: f64,
) -> Seen {
    let (mine, theirs) = (&roster.units[i], &roster.units[j]);
    let them = &state[j];
    let held = them.stun + them.root + them.slow_left;
    Seen {
        owner: 1.0 - views[i].missing,
        target: 1.0 - views[j].missing,
        distance,
        time,
        impaired: held.min(1.0),
        full: views[i].full,
        bonus_health: theirs.stats.health - theirs.stats.base_health,
        health_difference: theirs.stats.health - mine.stats.health,
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Seen {
    /// Shares of health.
    pub owner: f64,
    pub target: f64,
    pub distance: f64,
    pub time: f64,
    /// How much the target is slowed or immobilized, and the holder's stacks are full.
    pub impaired: f64,
    pub full: f64,
    pub bonus_health: f64,
    pub health_difference: f64,
}

/// How much of a condition holds, 0..=1.
pub(crate) fn holds(when: Condition, seen: &Seen) -> f64 {
    let band = CONDITION_BAND;
    let below = |share: f64, line: f64| ramp(line + 0.5 * band - share, 0.0, band);
    let above = |share: f64, line: f64| ramp(share - line + 0.5 * band, 0.0, band);
    match when {
        Condition::Always => 1.0,
        Condition::TargetBelow(line) => below(seen.target, line),
        Condition::TargetAbove(line) => above(seen.target, line),
        Condition::OwnerBelow(line) => below(seen.owner, line),
        Condition::OwnerAbove(line) => above(seen.owner, line),
        Condition::FartherThan(units) => ramp(seen.distance - units + 50.0, 0.0, 100.0),
        Condition::CloserThan(units) => ramp(units + 50.0 - seen.distance, 0.0, 100.0),
        Condition::AfterSeconds(seconds) => ramp(seen.time - seconds + 0.5, 0.0, 1.0),
        Condition::TargetImpaired => seen.impaired,
        Condition::StacksFull => seen.full,
        Condition::Ramp {
            by,
            from,
            to,
            least,
        } => {
            let value = match by {
                RampBy::OwnerHealth => seen.owner,
                RampBy::TargetHealth => seen.target,
                RampBy::TargetBonusHealth => seen.bonus_health,
                RampBy::HealthDifference => seen.health_difference,
                RampBy::Distance => seen.distance,
                RampBy::CombatSeconds => seen.time,
            };
            // `to` may be below `from`: more the less there is.
            let way = if to == from { 1.0e-9 } else { to - from };
            let part = ((value - from) / way).clamp(0.0, 1.0);
            let least = least.clamp(0.0, 1.0);
            least + (1.0 - least) * part
        }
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
