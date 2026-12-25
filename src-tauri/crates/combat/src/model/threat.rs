//! Rough damage per second of one fighter if it were left to work: what an ally who shields the
//! strongest looks at, and what enemies choose their targets by.

use super::amount::Live;
use super::cast::Cast;
use super::offense::Offense;
use super::payload::Hit;
use crate::input::Stats;
use crate::rules::pace;

/// Seconds over which the damage ready at the start is spread.
const FIGHT: f64 = 8.0;

pub(crate) fn by_type(stats: &Stats, offense: &Offense, casts: &[Cast], victim: usize) -> [f64; 3] {
    let mut bonus_ad = 0.0;
    let mut bonus_ap = 0.0;
    let mut bonus_speed = 0.0;
    let mut stacks = 0.0;
    for stack in &offense.stacks {
        bonus_ad += stack.each.attack_damage * stack.max;
        bonus_ap += stack.each.ability_power * stack.max;
        bonus_speed += stack.each.attack_speed * stack.max;
        stacks += stack.max;
    }
    let live = Live {
        ad: bonus_ad,
        ap: bonus_ap,
        stacks,
        missing: 0.0,
    };
    let total_ad = stats.base_attack_damage + stats.bonus_attack_damage + bonus_ad;
    let swing = total_ad * (1.0 + stats.crit_chance * (stats.crit_damage - 1.0));
    let speed = pace::attack_speed(stats.attack_speed, stats.attack_speed_ratio, bonus_speed);
    let mut threat = [0.0; 3];
    let mut add = |hit: &Hit, times: f64| {
        threat[hit.kind] += hit.amount.typical(&live, victim) * times;
    };
    for (_, hit) in offense.on_hit.iter().chain(&offense.attack_is) {
        add(hit, speed);
    }
    for cast in casts {
        // What goes off on its own without a cooldown has no rate to speak of.
        if cast.trigger.as_ref().is_some_and(|t| t.uncapped) {
            continue;
        }
        let payload = &cast.payload;
        // What is ready at the start counts too, or a burst would look harmless.
        let rate = cast.recharge + cast.stored / FIGHT;
        for hit in payload.now.damage.iter().chain(&payload.over.damage) {
            add(hit, rate);
        }
        for hit in &payload.next.damage {
            add(hit, payload.attacks * rate);
        }
    }
    if offense.attack_is.is_empty() {
        threat[0] += speed * swing;
    }
    threat
}
