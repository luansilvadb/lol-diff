//! Basic attacks as a steady stream: attack speed times the time not spent casting.

use super::blow::Blow;
use super::constants::MAX_SIDE;
use super::deliver::{gifts, strikes, Dose};
use super::events::Events;
use super::extras;
use super::ledger::Ledger;
use super::reflect::reflect;
use super::release::dealt_by;
use super::smooth::covered;
use super::status::{mark, slow};
use super::step::Step;
use crate::input::AllyPick;
use crate::model::payload::Bundle;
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
    // Time and swings that what triggered during the last step took from this one.
    let state = &mut step.board.state[i];
    let busy = state.busy.min((step.dt * able - events.spent).max(0.0));
    state.busy -= busy;
    let owed = std::mem::take(&mut state.extra_swings);
    let seconds = (step.dt * able - events.spent - busy).max(0.0);
    // An attack reset is one swing more.
    let resets: f64 = unit
        .casts
        .iter()
        .enumerate()
        .filter(|(_, cast)| cast.resets_attack)
        .map(|(c, cast)| events.used[c] / cast.casts)
        .sum();
    let swings = (rate * seconds + (resets + owed) * able) * (1.0 - replaced);
    if swings <= 0.0 {
        return;
    }
    let mut counts = aim.spread(stats.attack_range + view.range);
    counts.iter_mut().for_each(|count| *count *= swings);
    events.attacks = counts;
    events.swings = counts.iter().sum();

    // A flat block takes its cut of the plain attack, whatever replaces it.
    let kept: [f64; MAX_SIDE] = std::array::from_fn(|k| 1.0 - blocked(step, i, k));
    let landing: [f64; MAX_SIDE] = std::array::from_fn(|k| counts[k] * kept[k]);
    if unit.offense.attack_is.is_empty() {
        basic(step, i, &landing);
    } else {
        for (source, hit) in &unit.offense.attack_is {
            let by = Source::Effect(usize::from(*source));
            step.volley(i, std::slice::from_ref(hit), &landing, Blow::ATTACK, by);
        }
    }
    for (source, hit) in &unit.offense.on_hit {
        let by = Source::Effect(usize::from(*source));
        step.volley(i, std::slice::from_ref(hit), &counts, Blow::ATTACK, by);
    }
    // One attack in every magazine is its last one; spread evenly, it never arrives in a lump.
    if let Some(magazine) = &unit.offense.magazine {
        let last = counts.map(|count| count / magazine.shots);
        let by = Source::Effect(usize::from(magazine.source));
        step.volley(i, &magazine.last, &last, Blow::ATTACK, by);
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
            step.impaired[i] += count;
        }
        reflect(step, i, k, count);
    }
}

/// Attack damage, chance to critically strike and its multiplier, with what was gained.
fn sheet<L: Ledger>(step: &Step<L>, i: usize) -> (f64, f64, f64) {
    let stats = &step.roster.units[i].stats;
    let gained = &step.view[i].bonus;
    let damage = stats.base_attack_damage + stats.bonus_attack_damage + gained.attack_damage;
    let chance = (stats.crit_chance + gained.crit_chance).clamp(0.0, 1.0);
    let critical = (stats.crit_damage + gained.crit_damage).max(1.0);
    (damage, chance, critical)
}

/// Share of a plain attack on enemy `k` that a flat block takes off.
fn blocked<L: Ledger>(step: &Step<L>, i: usize, k: usize) -> f64 {
    let aim = step.aim[i];
    if k >= aim.count {
        return 0.0;
    }
    let Some((flat, most)) = &step.roster.units[aim.first + k].defense.block else {
        return 0.0;
    };
    let (damage, chance, critical) = sheet(step, i);
    let coef = &step.coef[i];
    let hit = damage * (1.0 - chance + chance * critical) * coef.all[k][0] * coef.attack[k];
    if hit <= 0.0 {
        return 0.0;
    }
    let j = aim.first + k;
    let off = flat.on(flat.user(&step.view[j].live()), i, step.view[i].missing);
    (off / hit).min(*most)
}

/// The attack damage itself, at the average of its critical strikes, with the defender's cut on
/// the critical ones. <https://wiki.leagueoflegends.com/en-us/Critical_strike>
fn basic<L: Ledger>(step: &mut Step<L>, i: usize, counts: &[f64; MAX_SIDE]) {
    let (damage, chance, critical) = sheet(step, i);
    let aim = step.aim[i];
    for (k, &count) in counts.iter().enumerate().take(aim.count) {
        if count <= 0.0 {
            continue;
        }
        let j = aim.first + k;
        let cut = step.roster.units[j].defense.take_crit;
        let expected = 1.0 - chance + chance * critical * cut;
        step.strike(
            i,
            k,
            0,
            damage * expected * count,
            Blow::ATTACK,
            Source::Attack,
        );
        step.inbox[j].blocked += damage * chance * critical * (1.0 - cut) * count;
    }
}

/// Attacks an earlier cast left loaded, and those it keeps enhancing for a while.
fn empowered<L: Ledger>(step: &mut Step<L>, i: usize, events: &Events) {
    let roster = step.roster;
    for (c, cast) in roster.units[i].casts.iter().enumerate() {
        let payload = &cast.payload;
        let by = cast.by;
        if !payload.next.is_empty() {
            let waiting = &mut step.board.memory[i].casts[c].empowered;
            let used = waiting.min(events.swings);
            if used > 0.0 {
                *waiting -= used;
                carry(step, i, (&payload.next, cast.pick, by), events, used);
            }
        }
        if !payload.lasting.is_empty() {
            let dt = step.dt;
            let left = &mut step.board.memory[i].casts[c].lasting;
            let standing = covered(*left, dt);
            *left = (*left - dt).max(0.0);
            let used = events.swings * standing;
            if used > 0.0 {
                carry(step, i, (&payload.lasting, cast.pick, by), events, used);
            }
        }
    }
}

/// `used` of the step's attacks carry `bundle`.
fn carry<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    (bundle, pick, by): (&Bundle, Option<AllyPick>, Source),
    events: &Events,
    used: f64,
) {
    let on = events.attacks.map(|count| count * used / events.swings);
    let before = dealt_by(step, i);
    strikes(step, i, bundle, &on, Blow::ATTACK, by);
    let dealt = dealt_by(step, i) - before;
    let dose = Dose {
        uses: used,
        on,
        dealt,
    };
    gifts(step, i, bundle, pick, by, dose);
}
