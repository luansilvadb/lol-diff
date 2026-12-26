//! The principle behind each event of a triggered effect. A gunner does 100 a second with its
//! attacks and one bolt of 100 at once and then every ten seconds.

mod common;

use combat::{Against, Control, ControlKind, Counted, Event, Fighter};
use common::body;
use common::dummy::{added, all_of, caster, dummy, gunner, near, procs, turret};

#[test]
fn once_at_the_start_or_as_often_as_the_cooldown_allows() {
    near(
        added(turret(), Event::Start, (200.0, 0.0), &dummy()),
        200.0,
        1.0,
    );
    near(
        added(turret(), Event::Every, (100.0, 5.0), &dummy()),
        600.0,
        1.0,
    );
    // Haste shortens abilities, not an effect's own cooldown.
    let mut hasty = turret();
    hasty.stats.ability_haste = 100.0;
    near(
        added(hasty, Event::Every, (100.0, 5.0), &dummy()),
        600.0,
        1.0,
    );
}

#[test]
fn attacks_and_casts_set_it_off() {
    let attacks = Event::Counted(Counted::ATTACKS);
    near(
        added(turret(), attacks, (50.0, 0.0), &dummy()),
        1500.0,
        20.0,
    );
    near(added(turret(), attacks, (50.0, 10.0), &dummy()), 150.0, 1.0);
    near(
        added(gunner(10.0), Event::Cast(0b1), (50.0, 0.0), &dummy()),
        150.0,
        1.0,
    );
    near(
        added(gunner(10.0), Event::Cast(0b10), (50.0, 0.0), &dummy()),
        0.0,
        1.0e-9,
    );
}

#[test]
fn a_full_bar_of_energy_goes_off_on_an_attack() {
    let energized = Event::Energized {
        per_attack: 25.0,
        per_second: 0.0,
    };
    // Every fourth of thirty attacks.
    near(
        added(turret(), energized, (100.0, 0.0), &dummy()),
        700.0,
        60.0,
    );
}

#[test]
fn damage_done_or_an_enemy_down_sets_it_off() {
    // A thousand damage each time, out of 3000: a hundredth of 100 000 health.
    let dealt_share = Event::HealthDealt {
        share: 0.01,
        within: 0.0,
    };
    near(
        added(turret(), dealt_share, (100.0, 0.0), &body(1.0e5)),
        300.0,
        30.0,
    );
    let total = |mine: &Fighter| {
        // One falls with the other still in reach.
        let team = [body(600.0), body(1.0e6)];
        let mine = std::slice::from_ref(mine);
        all_of(mine, &team).mine[0].damage_dealt
    };
    let blasting = procs(turret(), Event::Takedown, 500.0, 0.0);
    // Going off by the chance of the first being down, part of it is still aimed at that one.
    near(total(&blasting) - total(&turret()), 500.0, 50.0);
}

#[test]
fn what_happens_to_the_holder_sets_it_off() {
    let hurt = Event::Hurt(Against::All);
    // Nothing hurts it against a dummy.
    near(added(turret(), hurt, (100.0, 5.0), &dummy()), 0.0, 1.0e-9);
    near(
        added(turret(), Event::Controlled, (100.0, 5.0), &dummy()),
        0.0,
        1.0e-9,
    );
    let low = Event::HealthBelow(0.5);
    near(added(turret(), low, (100.0, 5.0), &dummy()), 0.0, 1.0e-9);
    let mut shooter = turret();
    shooter.stats.health = 1.0e6;
    // A hundred damage a second is two hundredths of this health.
    let mut tough = turret();
    tough.stats.health = 5000.0;
    assert!(added(tough.clone(), hurt, (100.0, 5.0), &shooter) > 400.0);
    let mut stunning = caster(5.0, Vec::new());
    stunning.stats.health = 1.0e6;
    stunning.abilities[0].controls = vec![Control {
        kind: ControlKind::Stun,
        seconds: 1.0,
    }];
    assert!(added(tough.clone(), Event::Controlled, (100.0, 5.0), &stunning) > 200.0);
    tough.current_health = Some(2000.0);
    // It lasts twenty seconds, and by the end is already dead in many of the fights.
    let found = added(tough, low, (100.0, 5.0), &shooter);
    assert!((200.0..=400.0).contains(&found), "{found:.0}");
}
