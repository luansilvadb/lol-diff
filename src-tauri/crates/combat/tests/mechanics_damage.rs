//! What multiplies damage or takes resistance away.

mod common;

use combat::{Against, Condition, Effect, Scene};
use common::dummy::{dealt, dummy, gunner, near, turret, versus, with};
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
        ranged(3000.0, 300.0, 1.0, 1000.0),
        ranged(3000.0, 300.0, 1.0, 1000.0),
    ];
    let mut ally = turret();
    ally.stats.base_attack_damage = 200.0;
    let without = margin(Scene::TeamFight, &[ally.clone(), ally.clone()], &enemies);
    let with_aura = margin(
        Scene::TeamFight,
        &[with(ally.clone(), aura), ally],
        &enemies,
    );
    assert!(with_aura > without + 0.25, "{without} -> {with_aura}");
}
