//! Rough damage per second of one fighter if it were left to work: what an ally who shields the
//! strongest looks at, and what turns leftover health into seconds.

use super::amount::Live;
use super::cast::{Cast, Hit};
use super::offense::Offense;
use crate::input::Stats;
use crate::rules::pace;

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
        for hit in cast.strikes.iter().chain(&cast.over_time) {
            add(hit, cast.recharge);
        }
        for hit in &cast.empowers {
            add(hit, cast.attacks * cast.recharge);
        }
    }
    if offense.attack_is.is_empty() {
        threat[0] += speed * swing;
    }
    threat
}
