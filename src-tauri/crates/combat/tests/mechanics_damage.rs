//! What multiplies damage or takes resistance away.

mod common;

use combat::{Against, Aim, Condition, Delivery, Effect, Fighter, Packet, PacketEffect, Scene};
use common::dummy::{caster, dealt, dummy, gunner, near, packet, turret, versus, with};
use common::{margin, ranged};

#[test]
fn amplifiers_add_their_share() {
    let effect = Effect::Amplify {
        share: 0.1,
        when: Condition::Always,
    };
    near(dealt(&with(turret(), effect)), 3300.0, 1.0e-6);
}

#[test]
fn an_execute_needs_that_much_less_health() {
    let victim = ranged(2000.0, 10.0, 1.0, 1000.0);
    let execute = |ability| {
        let mine = with(
            gunner(5.0),
            Effect::Execute {
                below: 0.1,
                ability,
            },
        );
        versus(&mine, &victim).time_to_kill
    };
    let plain = versus(&gunner(5.0), &victim).time_to_kill;
    let (all, bolt) = (execute(None), execute(Some(0)));
    // All damage finishing targets is worth more than only the bolt doing it.
    assert!(all < bolt && bolt < plain, "{all} {bolt} {plain}");
    // On a dummy, one ability's execute multiplies only that ability: 6 bolts of 100 / 0.9.
    let mine = with(
        gunner(5.0),
        Effect::Execute {
            below: 0.1,
            ability: Some(0),
        },
    );
    near(dealt(&mine) - dealt(&gunner(5.0)), 600.0 / 9.0, 1.0);
}

#[test]
fn shred_lowers_resistance_hit_after_hit() {
    let mut armored = dummy();
    armored.stats.armor = 100.0;
    let effect = Effect::Shred {
        group: None,
        armor: 0.1,
        magic_resist: 0.0,
        max_stacks: 5.0,
    };
    let found = versus(&with(turret(), effect), &armored).mine[0].damage_dealt;
    // Armor 100, 90, 80, 70, 60 and then 50 for 25 attacks.
    let by_hand: f64 = [100.0, 90.0, 80.0, 70.0, 60.0]
        .iter()
        .map(|armor| 100.0 * 100.0 / (100.0 + armor))
        .sum::<f64>()
        + 25.0 * 100.0 * 100.0 / 150.0;
    near(found, by_hand, 0.02 * by_hand);
}

#[test]
fn a_reduction_takes_its_share_of_what_it_is_against() {
    let taken = |against| {
        let guarded = with(
            dummy(),
            Effect::Reduce {
                share: 0.2,
                against,
            },
        );
        versus(&gunner(5.0), &guarded).mine[0].damage_dealt
    };
    near(taken(Against::All), 0.8 * 3600.0, 1.0);
    near(taken(Against::Attacks), 0.8 * 3000.0 + 600.0, 1.0);
    // Without critical strikes there is nothing for the last one to take.
    near(taken(Against::Criticals), 3600.0, 1.0);
}

#[test]
fn critical_strikes_scale_what_says_so() {
    let mut mine = gunner(5.0);
    mine.stats.crit_chance = 0.5;
    mine.stats.crit_damage = 2.0;
    let plain = dealt(&mine) - 1.5 * 3000.0;
    mine.abilities[0].packets[0].crit = true;
    near(dealt(&mine) - 1.5 * 3000.0, 1.5 * plain, 1.0);
}

#[test]
fn reflected_damage_counts_each_attack_taken() {
    let thorns = Effect::Reflect {
        kind: combat::DamageType::True,
        damage: combat::Formula::flat(10.0),
        anti_heal_seconds: 0.0,
    };
    let outcome = versus(&turret(), &with(dummy(), thorns));
    // But for the hair of a chance of having taken down the dummy.
    near(outcome.theirs[0].damage_dealt, 30.0 * 10.0, 1.0e-3);
}

#[test]
fn an_aura_helps_the_allies() {
    let aura = Effect::Aura {
        radius: 0.0,
        each: combat::Bonus {
            damage_share: 0.1,
            ..combat::Bonus::default()
        },
    };
    let enemies = [
        ranged(3000.0, 150.0, 1.0, 1000.0),
        ranged(3000.0, 150.0, 1.0, 1000.0),
    ];
    let ally = turret();
    let without = margin(Scene::TeamFight, &[turret(), ally.clone()], &enemies);
    let with_aura = margin(Scene::TeamFight, &[with(turret(), aura), ally], &enemies);
    assert!(with_aura > without + 0.41, "{without} -> {with_aura}");
}

/// What `mine` does to a dummy that takes 30% off critical strikes.
fn into_a_cut(mine: &Fighter) -> f64 {
    let cut = Effect::Reduce {
        share: 0.3,
        against: Against::Criticals,
    };
    versus(mine, &with(dummy(), cut)).mine[0].damage_dealt
}

#[test]
fn a_cut_on_critical_strikes_takes_from_an_ability_that_strikes_critically() {
    let mut mine = gunner(5.0);
    mine.stats.crit_chance = 0.5;
    mine.abilities[0].packets[0].crit = true;
    // 30 attacks and 6 bolts of 100, half of them critical and those 140 instead of 200.
    near(into_a_cut(&mine), 36.0 * 120.0, 1.0);
}

#[test]
fn a_cut_on_critical_strikes_takes_from_the_whole_of_a_forced_one() {
    let mut mine = caster(10.0, Vec::new());
    mine.abilities[0].packets = vec![Packet {
        delivery: Delivery::NextAttacks { attacks: 3.0 },
        ..packet(PacketEffect::Crit { true_bonus: 0.0 }, 0.8, Aim::Enemy)
    }];
    // Nine of the attacks are forced, at 160 (80% of the 200 of a critical one) that the cut leaves
    // 112 of.
    near(into_a_cut(&mine) - into_a_cut(&turret()), 9.0 * 12.0, 1.0);
    // Half of them would be critical anyway: 140 then and 112 the other times, against the 120 that
    // a plain one averages.
    mine.stats.crit_chance = 0.5;
    let mut plain = turret();
    plain.stats.crit_chance = 0.5;
    near(into_a_cut(&mine) - into_a_cut(&plain), 9.0 * 6.0, 1.0);
}
