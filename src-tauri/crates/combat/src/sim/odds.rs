//! Per enemy, what multiplies this attacker's damage during the step.

use super::foes::Foes;
use super::roster::{Board, Roster};
use super::smooth::ramp;
use super::view::Picture;
use crate::input::Condition;
use crate::rules::mitigation::{effective, multiplier};

pub(crate) fn fill(
    roster: &Roster,
    board: &Board,
    picture: &Picture,
    i: usize,
    time: f64,
    foes: &mut Foes,
) {
    let attacker = &roster.units[i];
    let dealt = attacker.damage_share + picture.view[i].bonus.damage_share;
    for k in 0..foes.count {
        let j = foes.first + k;
        let view = &picture.view[j];
        let stats = &roster.units[j].stats;
        let (armor_left, magic_left) = shredded(roster, board, j);
        foes.physical[k] = multiplier(effective(
            stats.armor + view.bonus.armor,
            0.0,
            1.0 - armor_left,
            attacker.stats.armor_pen,
            attacker.stats.lethality,
        ));
        foes.magic[k] = multiplier(effective(
            stats.magic_resist + view.bonus.magic_resist,
            0.0,
            1.0 - magic_left,
            attacker.stats.magic_pen,
            attacker.stats.magic_pen_flat,
        ));
        let distance = foes.distance[k];
        // Damage dealt modifiers add up (V26.09).
        // <https://wiki.leagueoflegends.com/en-us/Damage_modifier>
        let extra: f64 = attacker
            .perks
            .amps
            .iter()
            .map(|(share, when)| share * holds(*when, view.share, distance, time))
            .sum();
        foes.amp[k] = (1.0 + dealt + extra).max(0.0);
    }
}

fn holds(when: Condition, share: f64, distance: f64, time: f64) -> f64 {
    match when {
        Condition::Always => 1.0,
        Condition::TargetBelow(line) => ramp(line + 0.05 - share, 0.0, 0.1),
        Condition::TargetAbove(line) => ramp(share - line + 0.05, 0.0, 0.1),
        Condition::FartherThan(units) => ramp(distance - units + 50.0, 0.0, 100.0),
        Condition::AfterSeconds(seconds) => ramp(time - seconds + 0.5, 0.0, 1.0),
    }
}

/// Share of the armor and magic resistance left on `j` after the shred stacks on it.
fn shredded(roster: &Roster, board: &Board, j: usize) -> (f64, f64) {
    let mut left = (1.0, 1.0);
    for m in roster.foes(j) {
        let perks = &roster.units[m].perks;
        if perks.shred_stacks > 0.0 {
            let stacks = board.state[j].shred[roster.local(m)];
            left.0 *= 1.0 - (perks.shred_armor * stacks).min(1.0);
            left.1 *= 1.0 - (perks.shred_magic * stacks).min(1.0);
        }
    }
    left
}
