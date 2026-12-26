//! The principle behind each new packet and delivery. A gunner does 100 a second with its attacks
//! and one bolt of 100 at once and then every ten seconds.

mod common;

use combat::{Aim, BoostStat, DamageType, Delivery, Fighter, Packet, PacketEffect, Resist};
use common::dummy::{
    all_of, caster, crowd, dealt, dummy, gunner, instant_bolt, near, packet, turret, versus,
};

fn against(mine: &Fighter, theirs: &Fighter) -> f64 {
    versus(mine, theirs).mine[0].damage_dealt
}

/// A dummy with 100 armor: physical damage is halved.
fn armored() -> Fighter {
    let mut fighter = dummy();
    fighter.stats.armor = 100.0;
    fighter
}

/// What the attacks gain over a turret that casts nothing that matters.
fn gained(effect: PacketEffect, amount: f64, aim: Aim, target: &Fighter) -> f64 {
    let with = caster(2.0, vec![packet(effect, amount, aim)]);
    against(&with, target) - against(&turret(), target)
}

#[test]
fn taking_armor_away_or_ignoring_it_raises_attacks_by_hand() {
    let strip = PacketEffect::Strip {
        stat: Resist::Armor,
        seconds: 30.0,
    };
    // 100 armor to 50: two thirds get through instead of half.
    near(gained(strip, 50.0, Aim::Enemy, &armored()), 500.0, 40.0);
    let boost = |stat| PacketEffect::Boost {
        stat,
        seconds: 30.0,
    };
    near(
        gained(boost(BoostStat::Lethality), 50.0, Aim::Caster, &armored()),
        500.0,
        40.0,
    );
    near(
        gained(boost(BoostStat::ArmorPen), 0.5, Aim::Caster, &armored()),
        500.0,
        40.0,
    );
}

#[test]
fn attacks_loaded_to_strike_critically_and_attacks_fed_for_a_while() {
    let mut loaded = caster(10.0, Vec::new());
    loaded.abilities[0].packets = vec![Packet {
        delivery: Delivery::NextAttacks { attacks: 3.0 },
        ..packet(PacketEffect::Crit { true_bonus: 0.0 }, 1.0, Aim::Enemy)
    }];
    // Three casts of three attacks, each with 100 more.
    near(dealt(&loaded) - dealt(&turret()), 900.0, 1.0);

    let mut fed = caster(10.0, Vec::new());
    fed.abilities[0].packets = vec![Packet {
        delivery: Delivery::OnAttacks { seconds: 5.0 },
        ..packet(PacketEffect::Damage(DamageType::True), 100.0, Aim::Enemy)
    }];
    // Half of the thirty seconds.
    near(dealt(&fed) - dealt(&turret()), 1500.0, 100.0);
}

#[test]
fn around_and_splash_reach_the_others() {
    let hit = |aim| {
        caster(
            10.0,
            vec![packet(PacketEffect::Damage(DamageType::True), 100.0, aim)],
        )
    };
    let total = |mine: &Fighter| {
        let team = [dummy(), dummy(), dummy()];
        let mine = std::slice::from_ref(mine);
        all_of(mine, &team).mine[0].damage_dealt
    };
    let alone = total(&turret());
    // In a fight of four people cooldowns come back 1.6 times as fast by the seconds each spends
    // fighting: five casts, on the one they go for and those of the two beside who are there, only on
    // those beside, or only on one of them.
    let beside = 500.0 * crowd(4.0);
    near(
        total(&hit(Aim::Around { radius: 9000.0 })) - alone,
        500.0 + 2.0 * beside,
        5.0,
    );
    near(
        total(&hit(Aim::Splash { targets: 2.0 })) - alone,
        2.0 * beside,
        5.0,
    );
    near(
        total(&hit(Aim::Splash { targets: 1.0 })) - alone,
        beside,
        5.0,
    );
    near(total(&hit(Aim::Around { radius: 0.0 })) - alone, 0.0, 1.0);
}

#[test]
fn mana_and_cooldown_given_back_bring_more_casts() {
    let mut thirsty = gunner(2.0);
    thirsty.stats.mana = 200.0;
    thirsty.current_mana = Some(0.0);
    thirsty.abilities[0].mana_cost = 100.0;
    let mut refill = instant_bolt(0.0, 10.0);
    refill.packets = vec![packet(PacketEffect::Mana, 100.0, Aim::Caster)];
    let mut refilled = thirsty.clone();
    refilled.abilities.push(refill);
    // Nothing to cast with but what is given back: at once and then two more times.
    near(dealt(&refilled) - dealt(&thirsty), 300.0, 20.0);

    let slow = gunner(10.0);
    let mut back = instant_bolt(0.0, 100.0);
    back.lands_after = 4.0;
    let refund = PacketEffect::Refund {
        abilities: 0b1,
        share: false,
    };
    back.packets = vec![packet(refund, 10.0, Aim::Caster)];
    let mut hurried = slow.clone();
    hurried.abilities.push(back);
    // Bolts at 0, 10 and 20 s. A whole cooldown back 4 s after the first brings the second there and
    // the others with it, and makes room for one more.
    near(dealt(&hurried) - dealt(&slow), 100.0, 20.0);
}

#[test]
fn missing_mana_holds_back_only_what_costs_it() {
    let mut dry = gunner(10.0);
    dry.current_mana = Some(0.0);
    dry.abilities[0].mana_cost = 100.0;
    let mut both = dry.clone();
    both.abilities.push(instant_bolt(100.0, 10.0));
    near(dealt(&both) - dealt(&dry), 300.0, 1.0);
}
