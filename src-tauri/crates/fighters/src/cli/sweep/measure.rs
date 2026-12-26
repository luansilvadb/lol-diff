//! What is measured of each fighter, and what makes one impossible.

use combat::{
    simulate_tuned, Ability, Aim, DamageType, Delivery, Effect, Fighter, Formula, Packet, PacketEffect, Scene, Stats,
    Tuning,
};
use fighters::worth;

/// `[damage a second, damage of one round of everything, seconds it stands]`.
pub type Measures = [f64; 3];
pub const NAMES: [&str; 3] = ["dps", "combo", "stands"];

/// An ordinary body halfway through a match.
pub fn body() -> Stats {
    Stats {
        health: 2500.0,
        base_health: 1800.0,
        armor: 80.0,
        base_armor: 60.0,
        magic_resist: 55.0,
        base_magic_resist: 45.0,
        attack_speed: 0.8,
        attack_range: 500.0,
        crit_damage: 2.0,
        move_speed: 370.0,
        base_move_speed: 335.0,
        mana: 1000.0,
        ..Stats::default()
    }
}

/// Stands still and is hit, with health enough for what is dealt over time to show.
pub fn dummy() -> Fighter {
    fighter(Stats { health: DUMMY, ..body() }, Vec::new())
}

pub const DUMMY: f64 = 6000.0;

/// Hits back with a bit of everything.
pub fn enemy() -> Fighter {
    let blow = |kind| Packet {
        effect: PacketEffect::Damage(kind),
        amount: Formula::flat(140.0),
        delivery: Delivery::Instant,
        aim: Aim::Enemy,
        crit: false,
    };
    let packets = vec![blow(DamageType::Physical), blow(DamageType::Magic)];
    let blow = Ability { cooldown: 5.0, cast_time: 0.25, range: 600.0, packets, ..Default::default() };
    fighter(Stats { base_attack_damage: 80.0, bonus_attack_damage: 60.0, ..body() }, vec![blow])
}

/// Attacks with criticals, heals and shields itself: what some items are there to answer.
pub fn mender() -> Fighter {
    let to_itself = |effect| Packet {
        effect,
        amount: Formula::flat(180.0),
        delivery: Delivery::Instant,
        aim: Aim::Caster,
        crit: false,
    };
    let shield = PacketEffect::Shield { seconds: 3.0, magic_only: false };
    let packets = vec![to_itself(PacketEffect::Heal), to_itself(shield)];
    let mend = Ability { cooldown: 6.0, cast_time: 0.25, packets, ..Default::default() };
    let stats = Stats { base_attack_damage: 80.0, bonus_attack_damage: 80.0, crit_chance: 0.5, ..body() };
    fighter(stats, vec![mend])
}

fn fighter(stats: Stats, abilities: Vec<Ability>) -> Fighter {
    Fighter { stats, level: 11, current_health: None, current_mana: None, abilities, effects: Vec::new() }
}

pub fn of(fighter: &Fighter) -> Result<Measures, String> {
    possible(fighter)?;
    let fight = |enemy: &Fighter| {
        let sides = (std::slice::from_ref(fighter), std::slice::from_ref(enemy));
        // What a sheet can do is measured, not how much of the time people leave it unused.
        let all_the_time = Tuning { attacking: 1.0, aiming: 0.0, ..Tuning::default() };
        // The one scene whose times are as measured, as long as the shorter one is read.
        simulate_tuned(Scene::TeamFight, sides.0, sides.1, &all_the_time).map_err(|why| why.to_string())
    };
    let still = fight(&dummy())?;
    let mut tireless = enemy();
    tireless.stats.health = DUMMY;
    let back = fight(&tireless)?;
    // The damage of a contribution is weighed by the chance of the fight lasting so long, so the
    // pace comes from the time it takes, which is as if nobody left.
    let measures = [DUMMY / still.time_to_kill.max(0.05), combo(fighter), back.time_to_die];
    match measures.iter().all(|m| m.is_finite() && *m >= 0.0) {
        true => Ok(measures),
        false => Err(format!("measures {measures:?}")),
    }
}

/// Every attribute and amount is a number, and none is negative where that makes no sense.
fn possible(fighter: &Fighter) -> Result<(), String> {
    let s = &fighter.stats;
    let named = [
        ("health", s.health, 300.0, 12000.0),
        ("armor", s.armor, 0.0, 900.0),
        ("magic resist", s.magic_resist, 0.0, 900.0),
        ("attack damage", s.base_attack_damage + s.bonus_attack_damage, 40.0, 900.0),
        ("ability power", s.ability_power, 0.0, 1500.0),
        ("attack speed", s.attack_speed, 0.4, 10.0),
        ("crit chance", s.crit_chance, 0.0, 1.0),
        ("crit damage", s.crit_damage, 1.0, 3.5),
        ("haste", s.ability_haste, 0.0, 500.0),
        ("move speed", s.move_speed, 250.0, 900.0),
        ("life steal", s.life_steal, 0.0, 1.0),
        ("armor penetration", s.armor_pen, 0.0, 1.0),
        ("magic penetration", s.magic_pen, 0.0, 1.0),
        ("mana", s.mana, 0.0, 20000.0),
    ];
    for (name, value, least, most) in named {
        if !(least..=most).contains(&value) {
            return Err(format!("{name} is {value}"));
        }
    }
    for (n, ability) in fighter.abilities.iter().enumerate() {
        let figures = [ability.cooldown, ability.mana_cost, ability.cast_time, ability.range, ability.dash];
        if figures.iter().any(|figure| !figure.is_finite() || *figure < 0.0) {
            return Err(format!("ability {n} has {figures:?}"));
        }
        for packet in &ability.packets {
            let amount = worth(&packet.amount, s, &body());
            // A boost may take away, and an attack's place may be taken by something weaker.
            let taken = matches!(packet.effect, PacketEffect::Boost { .. })
                || matches!(packet.delivery, Delivery::NextAttacks { .. } | Delivery::OnAttacks { .. });
            if !amount.is_finite() || amount < 0.0 && !taken {
                return Err(format!("ability {n} gives {amount} of {:?}", packet.effect));
            }
        }
    }
    Ok(())
}

/// Every ability once and one attack, before resistances.
pub fn combo(fighter: &Fighter) -> f64 {
    let s = &fighter.stats;
    let crits = 1.0 + s.crit_chance * (s.crit_damage - 1.0);
    let attack = (s.base_attack_damage + s.bonus_attack_damage) * crits;
    let on_hit = fighter.effects.iter().map(|effect| match effect {
        Effect::OnHit { damage, .. } => worth(damage, s, &body()).max(0.0),
        _ => 0.0,
    });
    attack + on_hit.sum::<f64>() + fighter.abilities.iter().map(|ability| once(ability, s)).sum::<f64>()
}

pub fn once(ability: &Ability, own: &Stats) -> f64 {
    let hurts = |packets: &[Packet]| -> f64 {
        let damaging = packets.iter().filter(|p| matches!(p.effect, PacketEffect::Damage(_)) && p.aim == Aim::Enemy);
        damaging.map(|packet| worth(&packet.amount, own, &body()).max(0.0) * times(packet.delivery, own)).sum()
    };
    let shots = ability.channel.as_ref().map_or(1.0, |channel| channel.per_second * channel.seconds);
    let again = ability.recast.as_ref().map_or(0.0, |recast| f64::from(recast.times) * hurts(&recast.packets));
    hurts(&ability.packets) * shots.max(1.0) + again
}

fn times(delivery: Delivery, own: &Stats) -> f64 {
    match delivery {
        Delivery::Instant | Delivery::OverTime { .. } => 1.0,
        Delivery::NextAttacks { attacks } => attacks,
        Delivery::OnAttacks { seconds } => (seconds * own.attack_speed).min(4.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A contribution counts by the chance of the fight getting that far; the pace is of a fight
    /// nobody leaves, or whoever fights slower would seem to hit less with every second.
    #[test]
    fn the_pace_is_of_a_fight_nobody_leaves() {
        for attack in [100.0, 400.0] {
            let stats = Stats { base_attack_damage: attack, attack_speed: 1.0, ..body() };
            let [pace, ..] = of(&fighter(stats, Vec::new())).expect("a possible one");
            // 80 armor lets 100 in 180 through. Whoever attacks also walks, dodges and waits.
            let by_hand = attack / 1.8;
            assert!((0.75..=1.05).contains(&(pace / by_hand)), "{pace} against {by_hand}");
        }
    }
}
