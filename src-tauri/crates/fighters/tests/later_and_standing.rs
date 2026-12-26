//! What a key does a while after it, forms a fight brings, and how long shields and fields last.

mod common;

use combat::{Ability, Counted, Delivery, Effect, Event, Fighter, PacketEffect, Shape};
use common::{at_11, cast, close, fighter, item, sheets};
use fighters::{prepare, Person};
use gamedata::kit::{Mechanic, Slot};

/// What casting or landing the key at that place sets off with damage in it.
fn after_key(fighter: &Fighter, key: usize) -> Vec<&Ability> {
    let of = |on: &Event| match on {
        Event::Cast(abilities) | Event::Counted(Counted { attacks: false, abilities }) => *abilities == 1 << key,
        _ => false,
    };
    let does = fighter.effects.iter().filter_map(|effect| match effect {
        Effect::Triggered { on, does, .. } if of(on) => Some(&**does),
        _ => None,
    });
    does.filter(|does| does.packets.iter().any(|packet| matches!(packet.effect, PacketEffect::Damage(_)))).collect()
}

#[test]
fn a_part_that_comes_later_waits_and_can_be_walked_out_of() {
    let morgana = fighter(&at_11("Morgana"), &[]);
    // The key itself no longer deals both halves at once.
    close(cast(&morgana, &morgana.abilities[3])[1], 275.0);
    let [burst] = after_key(&morgana, 3)[..] else { panic!("{:?}", morgana.effects) };
    close(burst.lands_after, 3.0);
    close(burst.width, 625.0);
    assert!(burst.aimed);
    close(cast(&morgana, burst)[1], 275.0);
    // Two blooms, each with a wait of its own.
    let neeko = fighter(&at_11("Neeko"), &[]);
    let mut waits: Vec<f64> = after_key(&neeko, 0).iter().map(|bloom| bloom.lands_after).collect();
    waits.sort_by(f64::total_cmp);
    assert_eq!(waits, [0.75, 1.5]);
}

#[test]
fn a_part_that_stuck_to_the_target_is_not_walked_out_of() {
    // The plague reaches whoever it reaches at once, and hurts them four seconds later.
    let vladimir = fighter(&at_11("Vladimir"), &[]);
    let [plague] = after_key(&vladimir, 3)[..] else { panic!("{:?}", vladimir.effects) };
    assert_eq!(plague.lands_after, 0.0);
    assert!(matches!(plague.shape, Shape::Area { .. }));
    let hurts = plague.packets.iter().find(|packet| matches!(packet.effect, PacketEffect::Damage(_)));
    assert!(hurts.is_some_and(|packet| packet.delivery == Delivery::OverTime { seconds: 4.0 }), "{plague:?}");
}

#[test]
fn a_part_of_a_champion_nobody_wrote_is_read_the_same() {
    // The wait and the way out come from the sheet, whoever it is.
    let (_, kits) = common::read_kits();
    let laters = kits.values().flat_map(|kit| &kit.mechanics);
    let mut keys = laters.filter_map(|mechanic| match mechanic {
        Mechanic::Later { slot, seconds, within, .. } => Some((*slot, *seconds, *within)),
        _ => None,
    });
    // The longest is the box Shaco's double leaves behind: nine seconds of double and two to arm.
    assert!(keys.all(|(slot, seconds, within)| {
        slot != Slot::P && seconds > 0.0 && seconds <= 11.0 && within.is_none_or(|radius| radius > 0.0)
    }));
}

#[test]
fn a_big_gnar_fights_beside_friends_and_a_small_one_alone() {
    let small = fighter(&at_11("Gnar"), &[]);
    let big = fighter(&Person { alone: false, ..at_11("Gnar") }, &[]);
    assert!(big.stats.health > small.stats.health + 100.0);
    assert!(big.stats.attack_range < small.stats.attack_range);
    // Only the big one has the ultimate: 300 at the second rank, and half the bonus attack damage.
    let throws = |gnar: &Fighter| gnar.abilities.iter().any(|key| cast(gnar, key)[0] > 300.0 && key.cooldown > 50.0);
    assert!(throws(&big) && !throws(&small));
}

#[test]
fn a_mark_that_wants_a_friend_waits_for_one() {
    let share = |alone: bool| {
        let kalista = fighter(&Person { alone, ..at_11("Kalista") }, &[]);
        let sets_off = |effect: &Effect| match effect {
            Effect::EveryNth { hits, .. } => common::struck(&kalista, hits)[1],
            _ => 0.0,
        };
        kalista.effects.iter().map(sets_off).sum::<f64>()
    };
    assert_eq!(share(true), 0.0);
    assert!(share(false) > 0.0);
}

fn lifeline(name: &str) -> f64 {
    let held = fighter(&at_11("Darius"), &[name]);
    let found = held.effects.iter().find_map(|effect| match effect {
        Effect::Lifeline { seconds, .. } => Some(*seconds),
        _ => None,
    });
    found.unwrap_or_else(|| panic!("{name} saves nobody"))
}

#[test]
fn a_shield_that_stands_whole_takes_as_much_as_one_that_fades_for_twice_as_long() {
    // Three seconds whole; the other one is said to decay over its four and a half.
    close(lifeline("Immortal Shieldbow"), 6.0);
    close(lifeline("Sterak's Gage"), 4.5);
    let janna = fighter(&Person { alone: false, ..at_11("Janna") }, &[]);
    let mut packets = janna.abilities.iter().flat_map(|key| &key.packets);
    let shield = packets.find_map(|packet| match packet.effect {
        PacketEffect::Shield { seconds, .. } => Some(seconds),
        _ => None,
    });
    close(shield.expect("she shields"), 2.0 * 4.0);
}

#[test]
fn a_field_slows_only_until_one_walks_out_of_it() {
    // 300 units at 340 less a quarter for a champion who attacks from near, and less an eighth and
    // half the slow for one from afar; not the two seconds the field lies there.
    let slowed = |champion: &str| {
        let held = fighter(&at_11(champion), &["Iceborn Gauntlet"]);
        let found = held.effects.iter().find_map(|effect| match effect {
            Effect::AfterCast { crowd, .. } => crowd.slows.first().map(|slow| slow.seconds),
            _ => None,
        });
        found.expect("the field slows")
    };
    assert!(slowed("Darius") < 1.3 && slowed("Darius") > slowed("Ashe"));
}

#[test]
fn a_burst_of_speed_that_wears_off_is_half_of_it() {
    // 35% at first and nothing three seconds later.
    let bare = prepare(sheets(), &at_11("Darius")).expect("a sheet");
    let held = bare.with(&[item("Stridebreaker")]);
    let mut packets = held.abilities.iter().flat_map(|key| &key.packets);
    let speed =
        packets.find(|packet| matches!(packet.effect, PacketEffect::Boost { stat: combat::BoostStat::MoveSpeed, .. }));
    close(speed.expect("the button makes one faster").amount.flat, 0.175);
}
