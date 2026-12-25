//! Basic attacks as a steady stream: attack speed times the time not spent casting.

use super::marks::{mark, slow};
use super::reflect::reflect;
use super::spread::spread;
use super::strike::{strike, volley};
use super::turn::{Step, Turn};
use crate::rules::pace;

/// Returns how many attacks were made this step.
pub(crate) fn attack(step: &mut Step, turn: &mut Turn, seconds: f64) -> f64 {
    let roster = step.roster;
    let unit = &roster.units[turn.i];
    let stats = &unit.stats;
    if stats.attack_speed <= 0.0 || seconds <= 0.0 {
        return 0.0;
    }
    let bonus = step.picture.view[turn.i].bonus.attack_speed;
    let rate = pace::attack_speed(stats.attack_speed, stats.attack_speed_ratio, bonus);
    let mut counts = spread(&turn.foes, stats.attack_range, 1.0);
    let mut swings = 0.0;
    for count in &mut counts {
        *count *= rate * seconds;
        swings += *count;
    }
    if swings <= 0.0 {
        return 0.0;
    }

    let damage = unit.attack.resolve(&turn.gained).flat;
    let (chance, critical) = (stats.crit_chance, stats.crit_damage);
    for (k, count) in counts.iter().enumerate().take(turn.foes.count) {
        let perks = &roster.units[turn.foes.first + k].perks;
        // The average hit: 1 + chance * (multiplier - 1), with the defender's cut on the
        // critical ones. <https://wiki.leagueoflegends.com/en-us/Critical_strike>
        let expected = 1.0 - chance + chance * critical * perks.take_crit;
        strike(step, turn, k, 0, damage * expected * count, true);
        step.inbox[turn.foes.first + k].blocked +=
            damage * chance * critical * (1.0 - perks.take_crit) * count;
    }
    volley(step, turn, &unit.perks.on_hit, &counts, 1.0, true);

    for (c, cast) in unit.casts.iter().enumerate() {
        let waiting = &mut step.board.memory[turn.i].casts[c].empowered;
        let used = waiting.min(swings);
        if used > 0.0 {
            *waiting -= used;
            volley(step, turn, &cast.on_attacks, &counts, used / swings, true);
        }
    }

    mark(step, turn, &counts);
    for (k, count) in counts.iter().enumerate().take(turn.foes.count) {
        if *count <= 0.0 {
            continue;
        }
        turn.landed[k] += count;
        if let Some((share, lasts)) = unit.perks.slow_on_hit {
            slow(step, turn.foes.first + k, share, lasts, *count);
        }
        reflect(step, turn, k, *count);
    }
    swings
}
