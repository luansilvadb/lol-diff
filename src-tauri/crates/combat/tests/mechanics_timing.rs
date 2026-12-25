//! When things come out and come back: uses in so many seconds, what casting takes from the attacks,
//! and damage that lands after its cast.

mod common;

use combat::{Channel, Delivery, Effect, Event, Fighter};
use common::body;
use common::dummy::{added, dealt, dummy, gunner, instant_bolt, near, turret, versus};

/// Bolts of 100 in thirty seconds.
fn uses(mine: &Fighter) -> f64 {
    let mut quiet = mine.clone();
    quiet.stats.base_attack_damage = 0.0;
    dealt(&quiet) / 100.0
}

#[test]
fn one_at_once_and_one_a_cooldown_after_and_no_more() {
    // At 0, c, 2c... for as long as the thirty seconds last.
    for (cooldown, by_hand) in [(4.0, 8.0), (6.5, 5.0), (8.0, 4.0), (12.0, 3.0), (40.0, 1.0)] {
        near(uses(&gunner(cooldown)), by_hand, 0.1);
        near(
            added(turret(), Event::Every, (100.0, cooldown), &dummy()) / 100.0,
            by_hand,
            0.1,
        );
    }
}

#[test]
fn charges_come_back_one_at_a_time() {
    // Three at once, then at 8, 16 and 24 s.
    let mut mine = gunner(8.0);
    mine.abilities[0].charges = 3;
    near(uses(&mine), 6.0, 0.1);
}

#[test]
fn stored_charges_go_out_no_faster_than_their_wait() {
    // At 0, 5, 10, 15, 20 and 25 s, of the twelve it could use at once.
    let mut mine = gunner(1000.0);
    mine.abilities[0].charges = 12;
    near(uses(&mine), 12.0, 0.1);
    mine.abilities[0].charge_wait = 5.0;
    near(uses(&mine), 6.0, 0.1);
    // Haste does not shorten it.
    mine.stats.ability_haste = 100.0;
    near(uses(&mine), 6.0, 0.1);
}

#[test]
fn the_later_part_of_a_key_waits_on_its_own() {
    // Half at once and half two seconds after the cast, on its own way there.
    let mut mine = turret();
    mine.stats.base_attack_damage = 0.0;
    mine.abilities = vec![instant_bolt(500.0, 1000.0)];
    let mut later = instant_bolt(500.0, 0.0);
    later.lands_after = 2.0;
    let on_cast = |later: &combat::Ability| {
        common::dummy::with(
            mine.clone(),
            Effect::Triggered {
                on: Event::Cast(1),
                when: Vec::new(),
                does: Box::new(later.clone()),
            },
        )
    };
    let both = on_cast(&later);
    let first = versus(&both, &body(499.0)).time_to_kill;
    near(versus(&both, &body(999.0)).time_to_kill - first, 2.0, 0.6);
    // Only that part can be walked out of, and it is the one seen coming.
    (later.aimed, later.width) = (true, 100.0);
    let landed = dealt(&on_cast(&later));
    assert!((510.0..800.0).contains(&landed), "{landed:.0}");
}

#[test]
fn a_cooldown_given_back_is_one_use_more_and_no_more_than_were_spent() {
    // The small one at 0, 8, 16 and 24 s brings the other back each time.
    let mut mine = gunner(8.0);
    mine.abilities.push(instant_bolt(100.0, 1000.0));
    let without = uses(&mine);
    near(without, 5.0, 0.1);
    mine.effects = vec![Effect::Reset { by: 0, reset: 1 }];
    near(uses(&mine) - without, 4.0, 0.3);
}

#[test]
fn casting_only_delays_an_attack_by_what_goes_past_the_next_one() {
    let lost = |cast_time: f64, attack_speed: f64| {
        let mut mine = gunner(10.0);
        mine.stats.attack_speed = attack_speed;
        mine.abilities[0].packets.clear();
        let without = dealt(&mine);
        mine.abilities[0].cast_time = cast_time;
        // Three casts of attacks of 100.
        (without - dealt(&mine)) / 300.0
    };
    // A quarter of a second in the second between two attacks: the next one is due during it a
    // quarter of the times, and then waits for half of it. All of it would be 0.25.
    near(1000.0 * lost(0.25, 1.0), 31.2, 1.0);
    // Half a second at 0.6 a second: 0.3 of the times, 0.25 s of 0.6 attacks.
    near(1000.0 * lost(0.5, 0.6), 45.0, 1.0);
    // Longer than the wait, all but half of one is lost.
    near(lost(2.0, 1.0), 2.0 - 0.5, 0.1);
}

fn sweeping(seconds: f64) -> Fighter {
    let mut mine = turret();
    mine.stats.base_attack_damage = 0.0;
    let mut ability = instant_bolt(100.0, 1000.0);
    ability.channel = Some(Channel {
        seconds,
        per_second: 5.0,
        on_hit: 0.0,
        replaces_attacks: true,
    });
    mine.abilities = vec![ability];
    mine
}

#[test]
fn a_channel_hurts_from_its_first_second_to_its_last() {
    // 1500 damage over three seconds; a use comes out within one.
    let mine = sweeping(3.0);
    near(dealt(&mine), 1500.0, 1.0);
    let half = versus(&mine, &body(750.0)).time_to_kill;
    assert!((1.4..2.6).contains(&half), "{half:.2}");
    let whole = versus(&mine, &body(1499.0)).time_to_kill;
    assert!((2.9..4.1).contains(&whole), "{whole:.2}");
}

/// Seconds until 1000 damage that lands `after` its cast has brought down someone with 999.
fn falls(after: f64, delivery: Delivery) -> f64 {
    let mut mine = turret();
    mine.stats.base_attack_damage = 0.0;
    let mut ability = instant_bolt(1000.0, 1000.0);
    ability.lands_after = after;
    ability.packets[0].delivery = delivery;
    mine.abilities = vec![ability];
    versus(&mine, &body(999.0)).time_to_kill
}

#[test]
fn a_blow_that_takes_its_time_hurts_only_then() {
    let at_once = falls(0.0, Delivery::Instant);
    for after in [0.75, 2.0, 4.0] {
        near(falls(after, Delivery::Instant) - at_once, after, 0.6);
    }
    // Hurting over time begins then too.
    let over = Delivery::OverTime { seconds: 3.0 };
    near(falls(2.0, over) - falls(0.0, over), 2.0, 0.6);
}

#[test]
fn what_is_on_its_way_lands_though_its_caster_fell() {
    let mut mine = body(100.0);
    mine.stats.attack_range = 1000.0;
    mine.abilities = vec![instant_bolt(500.0, 1000.0)];
    mine.abilities[0].lands_after = 5.0;
    let mut quick = body(1.0e6);
    quick.stats.attack_range = 1000.0;
    quick.abilities = vec![instant_bolt(300.0, 1000.0)];
    // Its own takes longer to leave the hand than theirs would to end it.
    quick.abilities[0].lands_after = 2.5;
    // Someone else keeps the fight going.
    let team = [mine, turret()];
    let found = common::dummy::all_of(&team, &[quick.clone(), quick]);
    assert!(found.mine[0].deaths > 0.9);
    near(found.mine[0].damage_dealt, 500.0, 20.0);
}
