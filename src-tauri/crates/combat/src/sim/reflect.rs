//! Damage a defender sends back for each basic attack it takes.

use super::ledger::{Deed, Ledger};
use super::status::wound;
use super::step::Step;
use crate::outcome::Source;
use crate::rules::mitigation::{effective, multiplier};

pub(crate) fn reflect<L: Ledger>(step: &mut Step<L>, i: usize, k: usize, attacks: f64) {
    let j = step.aim[i].first + k;
    let roster = step.roster;
    let holder = &roster.units[j];
    if holder.defense.reflect.is_empty() {
        return;
    }
    let attacker = &roster.units[i];
    let view = &step.view[i];
    let armor = multiplier(effective(
        attacker.stats.armor + view.bonus.armor,
        0.0,
        view.armor_cut,
        holder.stats.armor_pen,
        holder.stats.lethality,
    ));
    let magic = multiplier(effective(
        attacker.stats.magic_resist + view.bonus.magic_resist,
        0.0,
        view.magic_cut,
        holder.stats.magic_pen,
        holder.stats.magic_pen_flat,
    ));
    let live = step.view[j].live();
    let from = roster.local(j);
    let through = attacker.defense.take_all * view.hit;
    for (source, hit) in &holder.defense.reflect {
        let amount = hit.amount.on(hit.amount.user(&live), i, view.missing);
        let raw = amount * attacks * step.view[j].out;
        let dealt = raw * [armor, magic, 1.0][hit.kind] * through;
        let inbox = &mut step.inbox[i];
        inbox.damage[from] += dealt;
        inbox.stays += dealt;
        if hit.kind == 1 {
            inbox.magic += dealt;
        }
        inbox.blocked += (raw - dealt).max(0.0);
        if L::ACTIVE {
            let by = Source::Effect(usize::from(*source));
            step.ledger.add(j, by, Deed::Damage, dealt);
        }
    }
    if holder.defense.reflect_anti_heal > 0.0 {
        wound(step, i, holder.defense.reflect_anti_heal, attacks);
    }
}
