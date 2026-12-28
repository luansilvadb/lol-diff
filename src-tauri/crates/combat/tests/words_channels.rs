//! What holds until something ends it: sleep, which damage breaks, and channels, which a stun does.

mod common;

use combat::{Channel, Channeled, Control, ControlKind, DamageType, Delivery, Fighter};
use common::dummy::{all_of, caster, dummy, gunner, near, turret, versus};
use common::{body, hurt, melee};

/// Holds its target for four seconds at the start of the fight, and does nothing else.
fn holder(kind: ControlKind) -> Fighter {
    let mut fighter = caster(60.0, Vec::new());
    fighter.stats.base_attack_damage = 0.0;
    fighter.stats.health = 1.0e6;
    fighter.abilities[0].controls = vec![Control { kind, seconds: 4.0 }];
    fighter
}

/// Damage the turret does in the whole fight against `mine`.
fn answered(mine: &[Fighter]) -> f64 {
    all_of(mine, &[turret()]).theirs[0].damage_dealt
}

#[test]
fn whoever_sleeps_does_nothing_while_nobody_touches_it() {
    let (stunned, asleep) = (
        answered(&[holder(ControlKind::Stun)]),
        answered(&[holder(ControlKind::Sleep)]),
    );
    near(asleep, stunned, 1.0);
    near(asleep, 2600.0, 60.0);
}

#[test]
fn damage_wakes_who_sleeps_and_not_who_is_stunned() {
    // Someone keeps hitting it, by a tenth of its health a second.
    let mut hitter = turret();
    hitter.stats.base_attack_damage = 500.0;
    hitter.stats.health = 1.0e6;
    let against = |kind| answered(&[holder(kind), hitter.clone()]);
    let free = answered(&[caster(60.0, Vec::new()), hitter.clone()]);
    let [slept, stunned] = [ControlKind::Sleep, ControlKind::Stun].map(against);
    let (asleep, held) = (free - slept, free - stunned);
    assert!(
        asleep > 1.0 && asleep < held / 3.0,
        "{asleep} for {held} of it"
    );
}

#[test]
fn sleep_does_not_add_to_a_stun() {
    let mut both = holder(ControlKind::Stun);
    both.abilities[0].controls.push(Control {
        kind: ControlKind::Sleep,
        seconds: 4.0,
    });
    near(
        answered(&[both]),
        answered(&[holder(ControlKind::Stun)]),
        1.0,
    );
}

/// 300 true damage a second for four seconds, once, held as `channeled`.
fn chanter(channeled: Channeled) -> Fighter {
    let mut fighter = gunner(60.0);
    fighter.stats.base_attack_damage = 0.0;
    fighter.stats.health = 1.0e6;
    let ability = &mut fighter.abilities[0];
    ability.cast_time = 4.0;
    ability.channeled = channeled;
    ability.packets = vec![hurt(DamageType::True, 1200.0)];
    ability.packets[0].delivery = Delivery::OverTime { seconds: 4.0 };
    fighter
}

const BREAKS: Channeled = Channeled {
    after: 0.0,
    stands: true,
    breaks: true,
    tethers: false,
    at_end: false,
};

#[test]
fn a_stun_ends_a_channel_and_a_root_does_not() {
    let done = |channeled: Channeled, against: &Fighter| {
        versus(&chanter(channeled), against).mine[0].damage_dealt
    };
    // Whoever holds it does so once the channel is halfway through.
    let holder = |kind| {
        let mut fighter = holder(kind);
        fighter.abilities[0].lands_after = 2.0;
        fighter
    };
    near(done(BREAKS, &dummy()), 1200.0, 5.0);
    // What was cast already goes on hurting unless it is a channel.
    let stun = holder(ControlKind::Stun);
    near(done(Channeled::default(), &stun), 1200.0, 5.0);
    for kind in [
        ControlKind::Stun,
        ControlKind::Silence,
        ControlKind::Airborne,
        ControlKind::Sleep,
    ] {
        let left = done(BREAKS, &holder(kind));
        near(left, 600.0, 60.0);
    }
    for kind in [ControlKind::Root, ControlKind::Disarm, ControlKind::Ground] {
        near(done(BREAKS, &holder(kind)), 1200.0, 5.0);
    }
}

#[test]
fn what_goes_on_after_its_cast_keeps_the_caster_busy() {
    // Attacks once a second, but for the three seconds after each cast, or the three each takes.
    let attacks = |cast_time: f64, after: f64| {
        let mut fighter = gunner(10.0);
        fighter.abilities[0].packets = vec![hurt(DamageType::True, 1.0)];
        fighter.abilities[0].cast_time = cast_time;
        fighter.abilities[0].channeled = Channeled { after, ..BREAKS };
        versus(&fighter, &dummy()).mine[0].attacks
    };
    let (free, casting, after) = (attacks(0.0, 0.0), attacks(3.0, 0.0), attacks(0.0, 3.0));
    assert!(casting < free - 6.0, "{free} then {casting}");
    near(after, casting, 0.4);
}

#[test]
fn a_stream_of_shots_ends_with_its_channel() {
    let done = |channeled: Channeled| {
        let mut fighter = chanter(channeled);
        let ability = &mut fighter.abilities[0];
        ability.cast_time = 0.0;
        ability.packets = vec![hurt(DamageType::True, 100.0)];
        ability.channel = Some(Channel {
            seconds: 8.0,
            per_second: 2.0,
            on_hit: 0.0,
            replaces_attacks: true,
        });
        let mut stun = holder(ControlKind::Stun);
        stun.abilities[0].lands_after = 2.0;
        versus(&fighter, &stun).mine[0].damage_dealt
    };
    let (goes_on, ends) = (done(Channeled::default()), done(BREAKS));
    // Four of the eight seconds stunned, or all but those before a stun that comes at 2.5 on average.
    near(goes_on, 800.0, 40.0);
    near(ends, 500.0, 40.0);
}

#[test]
fn whoever_channels_stays_where_it_is() {
    // A melee fighter lets a slower one with long arms get away while it stands there.
    let mut runner = body(1.0e6);
    runner.stats.attack_range = 600.0;
    runner.stats.move_speed = 330.0;
    let dealt = |stands: bool, again: f64| {
        let mut chaser = melee(1.0e6, 100.0, 1.0);
        chaser.stats.move_speed = 420.0;
        chaser.abilities = chanter(Channeled {
            stands,
            ..Channeled::default()
        })
        .abilities;
        chaser.abilities[0].packets.clear();
        chaser.abilities[0].cooldown = again;
        versus(&chaser, &runner).mine[0].damage_dealt
    };
    let (walks, stands) = (dealt(false, 6.0), dealt(true, 6.0));
    assert!(stands < walks - 50.0, "{walks} then {stands}");
    // Once it is over, once and for all, it walks like anyone.
    let (walks, stood) = (dealt(false, 60.0), dealt(true, 60.0));
    assert!(stood > 0.5 * walks, "{walks} then {stood}");
}
