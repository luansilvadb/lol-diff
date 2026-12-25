//! Damage a defender sends back for each basic attack it takes.

use super::marks::wound;
use super::turn::{Step, Turn};
use crate::model::amount::Gained;
use crate::rules::mitigation::{effective, multiplier};

pub(crate) fn reflect(step: &mut Step, turn: &Turn, k: usize, attacks: f64) {
    let j = turn.foes.first + k;
    let holder = &step.roster.units[j];
    if holder.perks.reflect.iter().all(|amount| amount.is_zero()) {
        return;
    }
    let attacker = &step.roster.units[turn.i];
    let view = &step.picture.view[turn.i];
    let armor = multiplier(effective(
        attacker.stats.armor + view.bonus.armor,
        0.0,
        0.0,
        holder.stats.armor_pen,
        holder.stats.lethality,
    ));
    let magic = multiplier(effective(
        attacker.stats.magic_resist + view.bonus.magic_resist,
        0.0,
        0.0,
        holder.stats.magic_pen,
        holder.stats.magic_pen_flat,
    ));
    let gained = Gained {
        ad: step.picture.view[j].bonus.attack_damage,
        ap: step.picture.view[j].bonus.ability_power,
        stacks: step.board.memory[j].stacks.iter().sum(),
    };
    let from = step.roster.local(j);
    for (amount, through) in holder.perks.reflect.iter().zip([armor, magic, 1.0]) {
        let raw = amount.resolve(&gained).on(view.max_health, view.health) * attacks;
        let dealt = raw * through * attacker.perks.take_all;
        let inbox = &mut step.inbox[turn.i];
        inbox.damage[from] += dealt;
        inbox.blocked += raw - dealt;
    }
    if holder.perks.reflect_anti_heal > 0.0 {
        wound(step, turn.i, holder.perks.reflect_anti_heal, attacks);
    }
}
