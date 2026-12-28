//! Per attacker and enemy, what multiplies a point of damage during the step.

use super::aim::Aim;
use super::board::Board;
use super::constants::{CONDITION_BAND, MAX_SIDE, MAX_UNITS};
use super::crowded::{alone, surrounded};
use super::near::accompanied;
use super::roster::Roster;
use super::shred::shredded;
use super::smooth::{ramp, Bounds};
use super::tags::tagged;
use super::view::View;
use crate::input::{Condition, RampBy, Tag};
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
    board: &Board,
    views: &[View; MAX_UNITS],
    aims: &[Aim; MAX_UNITS],
    dt: f64,
    all: &mut [Coef; MAX_UNITS],
) {
    let state = &board.state;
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
        let pierced = (
            stacked(own.armor_pen, gained.armor_pen),
            stacked(own.magic_pen, gained.magic_pen),
        );
        for k in 0..aim.count {
            let j = aim.first + k;
            let target = &roster.units[j];
            let them = &views[j];
            let armor = effective(
                target.stats.armor + them.bonus.armor,
                them.armor_strip,
                1.0 - left[j].0,
                pierced.0,
                own.lethality + gained.lethality,
            );
            let magic = effective(
                target.stats.magic_resist + them.bonus.magic_resist,
                them.magic_strip,
                1.0 - left[j].1,
                pierced.1,
                own.magic_pen_flat + gained.magic_pen_flat,
            );
            // Damage dealt modifiers add up (V26.09).
            // <https://wiki.leagueoflegends.com/en-us/Damage_modifier>
            let mut amp = 1.0 + dealt;
            if !unit.offense.amps.is_empty() {
                let seen = seen(roster, board, views, (i, j), aim.distance[k], dt);
                for (source, share, when) in &unit.offense.amps {
                    amp += share * super::raise::holds_of(*when, usize::from(*source), &seen);
                }
            }
            let raised = amp.at_least(0.0) * finishing;
            let through = (1.0 - them.bonus.damage_reduction.at_most(1.0)) * them.hit;
            let common = raised * target.defense.take_all * through;
            let by_kind = [multiplier(armor), multiplier(magic), 1.0];
            let coef = &mut all[i];
            coef.all[k] = std::array::from_fn(|kind| {
                common * by_kind[kind] * empower.kinds[kind] * target.defense.take_kind[kind]
            });
            let stopped = them.walled * (1.0 - unit.front);
            let missed = (1.0 - them.dodge) * (1.0 - stopped);
            coef.attack[k] = target.defense.take_attacks * empower.attacks * missed;
            coef.raised[k] = raised;
        }
    }
}

/// What the conditions of `i`'s effects can tell about enemy `j`.
pub(crate) fn seen<'a>(
    roster: &'a Roster,
    board: &'a Board,
    views: &'a [View; MAX_UNITS],
    (i, j): (usize, usize),
    distance: f64,
    dt: f64,
) -> Seen<'a> {
    let (mine, theirs) = (&roster.units[i], &roster.units[j]);
    let own = &board.state[i];
    Seen {
        owner: 1.0 - views[i].missing,
        target: 1.0 - views[j].missing,
        distance,
        // By the clock, as whoever wrote the condition counts it, in the middle of the step.
        time: (own.engaged + 0.5 * dt * own.begun) * roster.stretch,
        full: views[i].full,
        bonus_health: theirs.stats.health - theirs.stats.base_health,
        health_difference: theirs.stats.health - mine.stats.health,
        on: (roster, board, dt, j),
        by: (views, i),
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Seen<'a> {
    /// Shares of health.
    pub owner: f64,
    pub target: f64,
    pub distance: f64,
    pub time: f64,
    /// How much the holder's stacks are full.
    pub full: f64,
    pub bonus_health: f64,
    pub health_difference: f64,
    /// Where to look for the tags on the target, which few conditions ask for.
    pub(super) on: (&'a Roster, &'a Board, f64, usize),
    /// And for who is with the holder.
    pub(super) by: (&'a [View; MAX_UNITS], usize),
}

impl Seen<'_> {
    /// Share of the step in which the target carries `tag`.
    fn tagged(&self, tag: Tag) -> f64 {
        let (roster, board, dt, j) = self.on;
        tagged(roster, board, dt, j, tag)
    }

    fn accompanied(&self, radius: f64) -> f64 {
        let (roster, board, ..) = self.on;
        accompanied(roster, board, self.by.0, self.by.1, radius)
    }

    fn alone(&self, radius: f64) -> f64 {
        alone(self.on.0, self.on.1, self.by.0, self.on.3, radius)
    }

    fn surrounded(&self, radius: f64) -> f64 {
        surrounded(self.on.0, self.on.1, self.by.0, self.by.1, radius)
    }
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
        Condition::StacksFull => seen.full,
        Condition::AllyWithin(units) => seen.accompanied(units),
        Condition::TargetAlone(units) => seen.alone(units),
        Condition::Surrounded(units) => seen.surrounded(units),
        Condition::TargetImpaired => seen.tagged(Tag::Impaired),
        Condition::Tagged { tag } => seen.tagged(tag),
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
