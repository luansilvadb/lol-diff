//! Basic attacks as a steady stream: attack speed times the time not spent casting.

use super::constants::MAX_SIDE;
use super::events::Events;
use super::extras;
use super::ledger::Ledger;
use super::reflect::reflect;
use super::smooth::covered;
use super::status::{mark, slow};
use super::step::Step;
use crate::outcome::Source;
use crate::rules::pace;

/// `replaced` is the share of the step in which something else strikes instead.
pub(crate) fn attack<L: Ledger>(step: &mut Step<L>, i: usize, events: &mut Events, replaced: f64) {
    let roster = step.roster;
    let unit = &roster.units[i];
    let stats = &unit.stats;
    if stats.attack_speed <= 0.0 {
        return;
    }
    let (view, aim) = (step.view[i], step.aim[i]);
    let mut rate = pace::attack_speed(
        stats.attack_speed,
        stats.attack_speed_ratio,
        view.bonus.attack_speed,
    );
    if let Some(magazine) = &unit.offense.magazine {
        rate = magazine.shots / (magazine.shots / rate.max(1.0e-9) + magazine.reload);
    }
    let able = view.free * (1.0 - covered(step.board.state[i].disarm, step.dt));
    let seconds = (step.dt * able - events.spent).max(0.0);
    // An attack reset is one swing more.
    let resets: f64 = unit
        .casts
        .iter()
        .enumerate()
        .filter(|(_, cast)| cast.resets_attack)
        .map(|(c, cast)| events.used[c] / cast.casts)
        .sum();
    let swings = (rate * seconds + resets * able) * (1.0 - replaced);
    if swings <= 0.0 {
        return;
    }
    let mut counts = aim.spread(stats.attack_range + view.range);
    counts.iter_mut().for_each(|count| *count *= swings);
    events.attacks = counts;
    events.swings = counts.iter().sum();

    if unit.offense.attack_is.is_empty() {
        basic(step, i, &counts);
    } else {
        for (source, hit) in &unit.offense.attack_is {
            let by = Source::Effect(usize::from(*source));
            step.volley(i, std::slice::from_ref(hit), &counts, true, by);
        }
    }
    for (source, hit) in &unit.offense.on_hit {
        let by = Source::Effect(usize::from(*source));
        step.volley(i, std::slice::from_ref(hit), &counts, true, by);
    }
    // One attack in every magazine is its last one; spread evenly, it never arrives in a lump.
    if let Some(magazine) = &unit.offense.magazine {
        let last = counts.map(|count| count / magazine.shots);
        let by = Source::Effect(usize::from(magazine.source));
        step.volley(i, &magazine.last, &last, true, by);
    }
    empowered(step, i, events);
    extras::while_ready(step, i, &counts);
    mark(step, i, &counts);
    for (k, &count) in counts.iter().enumerate().take(aim.count) {
        if count <= 0.0 {
            continue;
        }
        if let Some((share, lasts)) = unit.offense.slow_on_hit {
            slow(step, aim.first + k, share, lasts, count * view.out);
        }
        reflect(step, i, k, count);
    }
}

/// The attack damage itself, at the average of its critical strikes, with the defender's cut on
/// the critical ones. <https://wiki.leagueoflegends.com/en-us/Critical_strike>
fn basic<L: Ledger>(step: &mut Step<L>, i: usize, counts: &[f64; MAX_SIDE]) {
    let stats = &step.roster.units[i].stats;
    let damage =
        stats.base_attack_damage + stats.bonus_attack_damage + step.view[i].bonus.attack_damage;
    let (chance, critical) = (stats.crit_chance, stats.crit_damage);
    let aim = step.aim[i];
    for (k, &count) in counts.iter().enumerate().take(aim.count) {
        if count <= 0.0 {
            continue;
        }
        let j = aim.first + k;
        let cut = step.roster.units[j].defense.take_crit;
        let expected = 1.0 - chance + chance * critical * cut;
        step.strike(i, k, 0, damage * expected * count, true, Source::Attack);
        step.inbox[j].blocked += damage * chance * critical * (1.0 - cut) * count;
    }
}

/// Attacks an earlier cast left loaded.
fn empowered<L: Ledger>(step: &mut Step<L>, i: usize, events: &Events) {
    let roster = step.roster;
    for (c, cast) in roster.units[i].casts.iter().enumerate() {
        if cast.empowers.is_empty() {
            continue;
        }
        let waiting = &mut step.board.memory[i].casts[c].empowered;
        let used = waiting.min(events.swings);
        if used > 0.0 {
            *waiting -= used;
            let on = events.attacks.map(|count| count * used / events.swings);
            let by = Source::Ability(usize::from(cast.source));
            step.volley(i, &cast.empowers, &on, true, by);
        }
    }
}
