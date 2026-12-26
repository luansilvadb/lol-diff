//! Rough damage per second of one fighter if it were left to work: what an ally who shields the
//! strongest looks at, what enemies choose their targets by, and how much of its time goes to
//! attacking.

use super::amount::Live;
use super::cast::Cast;
use super::offense::Offense;
use super::payload::Hit;
use crate::input::{Event, Stats};
use crate::rules::pace;
use crate::sim::rhythm::Rhythm;

/// Seconds over which the damage ready at the start is spread.
const FIGHT: f64 = 8.0;

/// Whoever does this share of its damage or more with attacks looks for the next one whenever it can.
/// Who does less lets more time go by, in proportion: a mage stays where its abilities reach and its
/// attacks do not. Read off how often each of 98 champions attacks in recorded fights, before and
/// after 14 minutes, against the same share.
const LIVES_OFF: f64 = 0.35;

/// The threat of someone who does not attack all the time, and the share of it in which it does.
pub(crate) fn paced(
    stats: &Stats,
    offense: &Offense,
    casts: &[Cast],
    against: (usize, &Rhythm),
    attacking: f64,
) -> ([f64; 3], f64) {
    let (all, swung) = by_type(stats, offense, casts, against, 1.0);
    let all: f64 = all.iter().sum();
    // Whose damage is nothing at all does not neglect its attacks for the rest.
    let share = if all > 0.0 { swung / all } else { 1.0 };
    let lost = (1.0 / attacking.clamp(0.01, 1.0) - 1.0) * (LIVES_OFF / share.max(1.0e-9)).max(1.0);
    let often = 1.0 / (1.0 + lost);
    (by_type(stats, offense, casts, against, often).0, often)
}

/// By type and, of all of it, what attacks do, by someone who attacks `often` of the time.
fn by_type(
    stats: &Stats,
    offense: &Offense,
    casts: &[Cast],
    (victim, rhythm): (usize, &Rhythm),
    often: f64,
) -> ([f64; 3], f64) {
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
    let total_ad = (stats.base_attack_damage + stats.bonus_attack_damage + bonus_ad).max(0.0);
    let swing = total_ad * (1.0 + stats.crit_chance * (stats.crit_damage - 1.0));
    let speed =
        pace::attack_speed(stats.attack_speed, stats.attack_speed_ratio, bonus_speed) * often;
    let (mut threat, mut swung) = ([0.0; 3], 0.0);
    let mut add = |hit: &Hit, times: f64, by_attack: f64| {
        let hurts = hit.amount.typical(&live, victim) * times;
        threat[hit.kind] += hurts;
        swung += hurts * by_attack;
    };
    for (_, hit) in &offense.on_hit {
        add(hit, speed * (1.0 + offense.again), 1.0);
    }
    for (_, hit) in &offense.attack_is {
        add(hit, speed, 1.0);
    }
    for cast in casts {
        let payload = &cast.payload;
        // What is ready at the start, as often as it is, and what comes back after it: on average
        // the last cooldown is halfway through when the fight stops.
        let back = 2.0 * FIGHT * cast.recharge;
        let again = cast.recharge * back / (back + 1.0);
        let most = again + rhythm.ready(cast.recharge, cast.stored) / FIGHT;
        // Of what sets it off, how much is attacks.
        let mut by_attack = 0.0;
        let rate = match &cast.trigger {
            None => most,
            Some(trigger) => {
                let events = happens(trigger.event, casts, speed);
                if events > 0.0 {
                    by_attack = 1.0 - happens(trigger.event, casts, 0.0) / events;
                }
                if trigger.uncapped {
                    events
                } else {
                    // It waits for its event after each cooldown, and cannot outrun either.
                    events * most / (events + most).max(1.0e-9)
                }
            }
        };
        for hit in payload.now.damage.iter().chain(&payload.over.damage) {
            add(hit, rate, by_attack);
        }
        for hit in &payload.next.damage {
            add(hit, payload.attacks * rate, 1.0);
        }
    }
    if offense.attack_is.is_empty() {
        threat[0] += speed * swing;
        swung += speed * swing;
    }
    (threat, swung)
}

/// About how many times a second an event comes in a fight, for someone who attacks at `speed`.
fn happens(event: Event, casts: &[Cast], speed: f64) -> f64 {
    let keyed = || casts.iter().take_while(|cast| cast.trigger.is_none());
    let used = |mask: u16| -> f64 {
        let named = keyed()
            .enumerate()
            .filter(|(c, _)| *c < 16 && mask & (1 << c) != 0);
        named.map(|(_, cast)| cast.recharge * cast.casts).sum()
    };
    let that = |does: &dyn Fn(&Cast) -> bool| -> f64 {
        keyed()
            .filter(|cast| does(cast))
            .map(|cast| cast.recharge)
            .sum()
    };
    let holds = |cast: &Cast| !cast.payload.controls.is_empty();
    match event {
        Event::Every => 1.0,
        Event::Counted(counted) => {
            used(counted.abilities) + if counted.attacks { speed } else { 0.0 }
        }
        Event::Cast(mask) => used(mask),
        Event::Impair => that(&|cast| holds(cast) || !cast.payload.slows.is_empty()),
        Event::Immobilize => that(&holds),
        Event::Support => that(&|cast| cast.aid > 0.0 && cast.pick.is_some()),
        Event::Energized {
            per_attack,
            per_second,
        } => (per_attack.max(0.0) * speed + per_second.max(0.0)).min(100.0 * speed) / 100.0,
        // Being hit is most of a fight; the others come about once in it.
        Event::Hurt(_) => 0.5,
        Event::Start
        | Event::Controlled
        | Event::Shielded
        | Event::Takedown
        | Event::HealthBelow(_)
        | Event::HealthDealt { .. }
        | Event::HurtBy { .. } => 1.0 / FIGHT,
        Event::Nth { counted, every, .. } => {
            let hits = used(counted.abilities) + if counted.attacks { speed } else { 0.0 };
            hits / f64::from(every.max(1))
        }
    }
}
