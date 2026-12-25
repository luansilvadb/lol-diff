//! On-hit effects that something other than an attack applies are hits like any other, on whom they
//! land. A turret attacks 30 times in a fight, and a gunner with a 5 s cooldown casts 7 times.

mod common;

use combat::{
    Ability, Aim, Bonus, Counted, DamageType, Effect, Event, Fighter, Formula, PacketEffect, Rule,
};
use common::dummy::{all_of, crowd, dealt, dummy, flat, gunner, near, packet, turret, with};

fn every_third(fighter: Fighter) -> Fighter {
    with(
        fighter,
        Effect::EveryNth {
            counted: Counted::ATTACKS,
            every: 3,
            per_target: true,
            hits: flat(90.0),
            per_stack: Vec::new(),
            crowd: combat::Crowd::default(),
        },
    )
}

fn on_hit(damage: f64) -> Effect {
    Effect::OnHit {
        kind: DamageType::True,
        damage: Formula::flat(damage),
    }
}

fn again(share: f64) -> Effect {
    Effect::Rule(Rule::OnHitAgain { share })
}

#[test]
fn a_hit_applied_again_counts_again() {
    let once = dealt(&every_third(turret()));
    near(once, 3000.0 + 10.0 * 90.0, 1.0);
    // Sixty hits complete twenty cycles.
    let twice = dealt(&every_third(with(turret(), again(1.0))));
    near(twice, 3000.0 + 20.0 * 90.0, 1.0);
}

#[test]
fn an_ability_that_applies_on_hit_effects_counts_as_a_hit() {
    let mut casting = gunner(5.0);
    let without = dealt(&every_third(casting.clone())) - dealt(&casting);
    casting.abilities[0].on_hit = 0.5;
    let with = dealt(&every_third(casting.clone())) - dealt(&casting);
    // Seven more hits, whole ones although at half the strength: 37 of them, 12 cycles.
    near(without, 10.0 * 90.0, 1.0);
    near(with, 12.0 * 90.0, 30.0);
}

#[test]
fn stacks_grow_with_repeated_hits() {
    let stored = |fighter| {
        with(
            fighter,
            Effect::Stored {
                counted: Counted::ATTACKS,
                max: 1000,
                release: None,
                while_held: flat(1.0),
                first: Vec::new(),
                each: Vec::new(),
                at_max: Bonus::default(),
            },
        )
    };
    let held = |fighter: Fighter| dealt(&stored(fighter.clone())) - dealt(&fighter);
    let twice = held(with(turret(), again(1.0)));
    near(twice, 2.0 * held(turret()), 1.0);
}

/// What each of two dummies takes from the on-hit damage of `mine`.
fn on_each(mine: Fighter) -> [f64; 2] {
    let two = [dummy(), dummy()];
    let bare = all_of(std::slice::from_ref(&mine), &two).theirs;
    let hit = all_of(&[with(mine, on_hit(50.0))], &two).theirs;
    [0, 1].map(|k| hit[k].damage_absorbed - bare[k].damage_absorbed)
}

#[test]
fn hits_on_neighbours_land_on_the_neighbours() {
    let beside = |fighter| {
        with(
            fighter,
            Effect::Triggered {
                on: Event::Counted(Counted::ATTACKS),
                when: Vec::new(),
                does: Box::new(Ability {
                    on_hit: 1.0,
                    packets: vec![packet(
                        PacketEffect::Damage(DamageType::True),
                        0.0,
                        Aim::Splash { targets: 1.0 },
                    )],
                    ..Ability::default()
                }),
            },
        )
    };
    // The second dummy is out of reach, so attacks all go to the first.
    let mut mine = turret();
    mine.stats.move_speed = 0.0;
    let alone = on_each(mine.clone());
    let both = on_each(beside(mine));
    // Attention is split, so each takes half of the attacks and what splashes off the other when both
    // are there.
    let beside = crowd(3.0);
    near(alone[0] + alone[1], 1500.0, 1.0);
    near(both[0] + both[1], 1500.0 * (1.0 + beside), 30.0);
    near(both[0] - alone[0], alone[1] * beside, 30.0);
}
