//! Rough damage per second of one fighter if it were left to work: what an ally who shields the
//! strongest looks at, and what enemies choose their targets by.

use super::amount::Live;
use super::cast::Cast;
use super::offense::Offense;
use super::payload::Hit;
use crate::input::{BoostStat, Event, Stats};
use crate::rules::pace;
use crate::sim::rhythm::Rhythm;

/// Seconds over which the damage ready at the start is spread.
const FIGHT: f64 = 8.0;

pub(crate) fn by_type(
    stats: &Stats,
    offense: &Offense,
    casts: &[Cast],
    victim: usize,
    rhythm: &Rhythm,
) -> [f64; 3] {
    let mut bonus_ad = 0.0;
    let mut bonus_ap = 0.0;
    let mut bonus_speed = 0.0;
    let mut stacks = 0.0;
    for stack in &offense.stacks {
        for &(stat, each) in &stack.each {
            match stat {
                BoostStat::AttackDamage => bonus_ad += each * stack.max,
                BoostStat::AbilityPower => bonus_ap += each * stack.max,
                BoostStat::AttackSpeed => bonus_speed += each * stack.max,
                _ => {}
            }
        }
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
    let speed = pace::attack_speed(stats.attack_speed, stats.attack_speed_ratio, bonus_speed);
    let mut threat = [0.0; 3];
    let mut add = |hit: &Hit, times: f64| {
        threat[hit.kind] += hit.amount.typical(&live, victim) * times;
    };
    for (_, hit) in &offense.on_hit {
        add(hit, speed * (1.0 + offense.again));
    }
    for (_, hit) in &offense.attack_is {
        add(hit, speed);
    }
    for cast in casts {
        let payload = &cast.payload;
        // What is ready at the start, as often as it is, and what comes back after it: on average
        // the last cooldown is halfway through when the fight stops.
        let back = 2.0 * FIGHT * cast.recharge;
        let again = cast.recharge * back / (back + 1.0);
        let most = again + rhythm.ready(cast.recharge, cast.stored) / FIGHT;
        let rate = match &cast.trigger {
            None => most,
            Some(trigger) => {
                let events = happens(trigger.event, casts, speed);
                if trigger.uncapped {
                    events
                } else {
                    // It waits for its event after each cooldown, and cannot outrun either.
                    events * most / (events + most).max(1.0e-9)
                }
            }
        };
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
        Event::Landed(counted) => {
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
