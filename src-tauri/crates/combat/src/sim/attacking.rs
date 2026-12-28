//! Basic attacks as a steady stream: attack speed times the time casting did not hold them up.

use super::blow::Blow;
use super::constants::MAX_SIDE;
use super::empowered::empowered;
use super::events::Events;
use super::extras;
use super::haunt;
use super::ledger::Ledger;
use super::on_hit;
use super::reflect::reflect;
use super::smooth::{covered, Bounds};
use super::status::{mark, slow};
use super::step::Step;
use super::swap::{self, Hands};
use crate::input::ControlKind;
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
    let (view, aim) = (&step.view[i], &step.aim[i]);
    let rate = rate(step, i);
    let disarmed = covered(step.board.state[i].held(ControlKind::Disarm), step.dt);
    let able = view.free * view.swinging * (1.0 - disarmed);
    // Only the keys have a place in `used`: what goes off by itself is paid for a step later.
    let (mut held, mut resets, mut channeled) = (0.0, 0.0, 0.0);
    for c in events.wrote.each() {
        let cast = &unit.casts[c];
        let uses = events.used[c] / cast.casts;
        let waited = uses * held_up(cast.cast_time, rate);
        held += waited;
        if cast.breaks {
            channeled += waited;
        }
        // An attack reset is one swing more.
        if cast.resets_attack {
            resets += uses;
        }
    }
    // What is more than the step holds is taken from the next ones.
    let state = &mut step.board.state[i];
    state.busy += held;
    state.broken.busy += channeled;
    let busy = state.busy.at_most(step.dt * able);
    if state.busy > 0.0 {
        state.broken.busy *= 1.0 - busy / state.busy;
    }
    state.busy -= busy;
    // Swings that what triggered during the last step gave to this one.
    let owed = std::mem::take(&mut state.extra_swings);
    let seconds = step.dt * able - busy;
    let fit = |rate: f64| (rate * seconds + (resets + owed) * able) * (1.0 - replaced);
    let swings = fit(rate);
    if swings <= 0.0 {
        return;
    }
    let range = stats.attack_range + view.range;
    let hands = match &unit.offense.second {
        Some(second) => swap::hands(step, i, second, (range, swings), fit),
        None => Hands::first(aim.spread(range).map(|share| share * swings)),
    };
    let counts = hands.swings;
    events.attacks = counts;
    events.swings = counts.iter().sum();
    events.second = hands.second.iter().sum();

    // A flat block takes its cut of the plain attack, whatever replaces it.
    let kept: [f64; MAX_SIDE] = std::array::from_fn(|k| 1.0 - blocked(step, i, k));
    let landing: [f64; MAX_SIDE] =
        std::array::from_fn(|k| (counts[k] - hands.second[k]) * kept[k]);
    if unit.offense.attack_is.is_empty() {
        basic(step, i, &landing);
    } else {
        for (source, hit) in &unit.offense.attack_is {
            let by = Source::Effect(usize::from(*source));
            step.volley(i, std::slice::from_ref(hit), &landing, Blow::ATTACK, by);
        }
    }
    if let Some(second) = &unit.offense.second {
        swap::strike(step, i, second, &hands, &kept);
    }
    let again = unit.offense.again;
    on_hit::apply(step, i, &counts, 1.0 + again, Blow::ATTACK);
    for (more, count) in events.again.iter_mut().zip(counts) {
        *more += count * again;
    }
    // One attack in every magazine is its last one; spread evenly, it never arrives in a lump.
    if let Some(magazine) = &unit.offense.magazine {
        let last = counts.map(|count| count / magazine.shots);
        let by = Source::Effect(usize::from(magazine.source));
        step.volley(i, &magazine.last, &last, Blow::ATTACK, by);
    }
    haunt::blows(step, i, &counts);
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

/// Attacks per second right now.
pub(crate) fn rate<L: Ledger>(step: &Step<L>, i: usize) -> f64 {
    let unit = &step.roster.units[i];
    let stats = &unit.stats;
    let rate = pace::attack_speed(
        stats.attack_speed,
        stats.attack_speed_ratio,
        step.view[i].bonus.attack_speed,
    );
    match &unit.offense.magazine {
        Some(magazine) => {
            magazine.shots / (magazine.shots / rate.at_least(1.0e-9) + magazine.reload)
        }
        None => rate,
    }
}

/// Seconds a cast holds up the attacks for. The time to the next one goes on running meanwhile, and
/// the cast comes at any moment of it: only what is past its end is lost.
pub(crate) fn held_up(cast_time: f64, rate: f64) -> f64 {
    let part = cast_time * rate;
    if part < 1.0 {
        0.5 * part * cast_time
    } else {
        cast_time - 0.5 / rate
    }
}

/// Attack damage, chance to critically strike and its multiplier, with what was gained.
fn sheet<L: Ledger>(step: &Step<L>, i: usize) -> (f64, f64, f64) {
    let stats = &step.roster.units[i].stats;
    let gained = &step.view[i].bonus;
    let damage = stats.base_attack_damage + stats.bonus_attack_damage + gained.attack_damage;
    // Whatever takes attack damage away, an attack never heals.
    let damage = damage.at_least(0.0);
    let chance = (stats.crit_chance + gained.crit_chance).clamp(0.0, 1.0);
    let critical = (stats.crit_damage + gained.crit_damage).at_least(1.0);
    (damage, chance, critical)
}

/// Share of a plain attack on enemy `k` that a flat block takes off.
fn blocked<L: Ledger>(step: &Step<L>, i: usize, k: usize) -> f64 {
    let aim = &step.aim[i];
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
    (off / hit).at_most(*most)
}

/// The attack damage itself, at the average of its critical strikes, with the defender's cut on
/// the critical ones. <https://wiki.leagueoflegends.com/en-us/Critical_strike>
fn basic<L: Ledger>(step: &mut Step<L>, i: usize, counts: &[f64; MAX_SIDE]) {
    let (damage, chance, critical) = sheet(step, i);
    let aim = &step.aim[i];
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
