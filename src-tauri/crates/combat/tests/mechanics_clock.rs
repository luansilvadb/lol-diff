//! In a large fight each one spends only part of the time fighting: what runs by the clock, what does
//! not, and who is there when something goes off. Against sums done by hand.

mod common;

use combat::{
    Aim, AllyPick, BoostStat, Control, ControlKind, Effect, Fighter, PacketEffect, Shape,
};
use common::body;
use common::dummy::{
    all_of, caster, crowd, dealt, dummy, gunner, instant_bolt, near, packet, stretch, turret, with,
    FIGHT,
};

/// Damage `mine` does to `foes` dummies in a whole fight.
fn among(mine: &Fighter, foes: usize) -> f64 {
    all_of(std::slice::from_ref(mine), &vec![dummy(); foes]).mine[0].damage_dealt
}

#[test]
fn a_control_and_a_boost_run_out_by_the_clock() {
    let held = |foes: usize| {
        let mut mine = gunner(1000.0);
        mine.abilities[0].controls = vec![Control {
            kind: ControlKind::Root,
            seconds: 2.0,
        }];
        all_of(&[mine], &vec![dummy(); foes]).mine[0].control_seconds
    };
    near(held(1), 2.0, 0.01);
    near(held(4), 2.0 / stretch(5.0), 0.01);
    // Twice the damage for ten seconds of the clock, on a hundred a second.
    let boost = PacketEffect::Boost {
        stat: BoostStat::Damage,
        seconds: 10.0,
    };
    let raised = caster(1000.0, vec![packet(boost, 1.0, Aim::Caster)]);
    let gained = |foes| among(&raised, foes) - among(&turret(), foes);
    near(gained(1), 1000.0, 60.0);
    near(gained(4), 1000.0 / stretch(5.0), 60.0);
}

#[test]
fn only_a_long_cooldown_gains_from_the_time_spent_out_of_the_fight() {
    let uses = |cooldown: f64| (among(&gunner(cooldown), 5) - among(&turret(), 5)) / 100.0;
    // Six people: 2.2 seconds go by for each one fought, and the long one gets them all.
    let clock = FIGHT * stretch(6.0);
    near(uses(24.0), 1.0 + (clock / 24.0).floor(), 0.15);
    // Whoever comes back finds one use of the short one, however long they were away: one more for
    // each eight seconds of fighting.
    let short = 1.0 + ((FIGHT / 2.0) + (FIGHT / 8.0)).floor();
    near(uses(2.0), short, 0.4);
}

#[test]
fn bullets_are_put_back_by_the_clock() {
    let reloading = with(
        turret(),
        Effect::Magazine {
            shots: 4,
            reload_seconds: 4.0,
            last: Vec::new(),
        },
    );
    // Four shots in four seconds, and four more, on the clock, to put them back.
    let cycle = 4.0 + 4.0 / stretch(6.0);
    near(dealt(&reloading), 1500.0, 60.0);
    near(among(&reloading, 5), 100.0 * FIGHT * 4.0 / cycle, 60.0);
}

#[test]
fn a_shield_for_everyone_is_spent_by_those_fighting_and_a_heal_is_kept() {
    // All of it is used up: 100 for each of three, under far more than that.
    let kept = |effect: PacketEffect, foes: usize| {
        let mut giver = caster(
            1000.0,
            vec![packet(effect, 100.0, Aim::Ally(AllyPick::All))],
        );
        // However far apart they stand.
        giver.abilities[0].range = 0.0;
        giver.stats.health = 1.0e5;
        let mut ally = body(1.0e5);
        ally.stats.attack_range = 1000.0;
        ally.current_health = Some(5.0e4);
        let mut foe = turret();
        foe.stats.base_attack_damage = 400.0;
        foe.stats.health = 1.0e6;
        all_of(&[giver, ally.clone(), ally], &vec![foe; foes]).mine[0].damage_prevented
    };
    let shield = PacketEffect::Shield {
        seconds: 10.0,
        magic_only: false,
    };
    near(kept(PacketEffect::Heal, 3), 300.0, 3.0);
    near(kept(shield, 3), 100.0 + 200.0 / stretch(6.0), 6.0);
    // For one alone the caster picks the moment, and it is spent in full.
    let one = |pick| {
        let mut giver = caster(1000.0, vec![packet(shield, 100.0, Aim::Ally(pick))]);
        giver.stats.health = 1.0e5;
        let mut foe = turret();
        foe.stats.base_attack_damage = 400.0;
        all_of(&[giver, body(1.0e5)], &[foe.clone(), foe]).mine[0].damage_prevented
    };
    near(one(AllyPick::Neediest), 100.0, 3.0);
}

#[test]
fn an_area_gets_the_one_it_is_aimed_at_and_some_of_the_others() {
    let mut wide = gunner(1000.0);
    wide.abilities[0] = instant_bolt(100.0, 1000.0);
    wide.abilities[0].shape = Shape::Area { targets: 5.0 };
    let one = |foes| among(&wide, foes) - among(&turret(), foes);
    near(one(1), 100.0, 0.5);
    near(one(3), 100.0 + 200.0 * crowd(4.0), 2.0);
}
