//! When a key lands, how long the champion stands still for it and what of it is sure, where the
//! reading of the records alone had it wrong.

mod common;

use combat::{BoostStat, Delivery, Event, PacketEffect};
use common::{at_11, cast, close, fighter, key, later, on, target, triggered};
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::{ControlKind, HitKind, StateKind, Timing, When};

#[test]
fn the_champion_stands_still_for_as_long_as_the_key_takes() {
    let rows = [("Belveth", E, 1.5), ("MonkeyKing", R, 4.0), ("Nunu", W, 3.0), ("Pyke", Q, 1.0), ("Warwick", R, 1.5)];
    for (champion, slot, seconds) in rows {
        assert_eq!(key(champion, slot).cast_time, seconds, "{champion}");
    }
    // The trap arms first, and takes whom it caught again only after a while.
    let trap = key("Caitlyn", W);
    assert_eq!((trap.lands_after, &trap.target_cooldown[..]), (Some(1.0), &[3.0][..]));
}

#[test]
fn what_goes_with_the_next_attack_does_not_land_with_the_key() {
    for (champion, slot) in [("Kled", W), ("Kindred", E), ("Illaoi", W), ("Shen", Q)] {
        let sure = key(champion, slot).hits.iter().filter(|hit| hit.when == When::Always);
        assert!(sure.clone().count() > 0, "{champion}");
        sure.for_each(|hit| assert_eq!(hit.timing, Timing::NextAttack, "{champion} {}", hit.source));
    }
}

#[test]
fn a_second_part_lands_when_its_time_comes() {
    for (champion, place, seconds) in [
        ("Ivern", 3, &[3.0, 6.0, 9.0][..]),
        ("Shaco", 3, &[9.0, 11.0]),
        ("Hwei", 3, &[3.0]),
        ("Sion", 1, &[3.0]),
        ("Tristana", 2, &[4.0]),
    ] {
        assert_eq!(later(&fighter(&at_11(champion), &[]), place), seconds, "{champion}");
    }
    // The ring that heals Fiora is there once the four vitals are struck, and then for five seconds.
    let fiora = fighter(&at_11("Fiora"), &[]);
    assert!(fiora.abilities[3].packets.iter().all(|packet| packet.effect != PacketEffect::Heal));
    assert!(triggered(&fiora).any(|(on, _, does)| {
        matches!(on, Event::Counted(counted) if counted.abilities == 0b1000)
            && does.packets.iter().any(|packet| packet.effect == PacketEffect::Heal)
    }));
}

#[test]
fn half_of_a_drain_is_there_at_once() {
    // Subjugate at rank 2: 25% of the 3000 health of the target, half now and half over four seconds.
    let trundle = fighter(&at_11("Trundle"), &[]);
    let drain = &trundle.abilities[3];
    close(cast(&trundle, drain)[1], 0.25 * target().health);
    let part = |over: bool, heals: bool| -> f64 {
        let packets = drain.packets.iter().filter(|packet| match packet.effect {
            PacketEffect::Heal => heals,
            PacketEffect::Damage(_) => !heals,
            _ => false,
        });
        let timed = packets.filter(|packet| (packet.delivery != Delivery::Instant) == over);
        timed.map(|packet| on(&trundle, &packet.amount)).sum()
    };
    for heals in [false, true] {
        close(part(true, heals), 0.125 * target().health);
        close(part(false, heals), 0.125 * target().health);
    }
}

#[test]
fn whoever_stands_on_bad_ground_walks_out_of_it() {
    // Across 700 units at 380 a second, a third slower: Rumble's burns for five seconds, and a second
    // more on who has left.
    let over = |champion: &str, place: usize| {
        let made = fighter(&at_11(champion), &[]);
        let mut packets = made.abilities[place].packets.iter();
        packets.find_map(|packet| match packet.delivery {
            Delivery::OverTime { seconds } => Some(seconds),
            _ => None,
        })
    };
    let across = 400.0 / (380.0 * (1.0 - 0.35));
    let rumble = over("Rumble", 3).expect("it burns");
    assert!((rumble - (across + 1.0)).abs() < 0.02, "{rumble}");
    for (champion, place, whole) in [("Gangplank", 3, 8.0), ("Cassiopeia", 1, 5.0)] {
        assert!(over(champion, place).expect("it burns") < whole, "{champion}");
    }
}

#[test]
fn what_nobody_sees_from_afar_is_still_hit_up_close() {
    // Camouflage hides from who is far; only an invisible one cannot be aimed at.
    let hidden = |champion, slot| key(champion, slot).states.iter().any(|state| state.kind == StateKind::Invisible);
    for (champion, slot) in [("Akshan", W), ("Pyke", W), ("Rengar", R), ("Senna", E), ("Twitch", Q)] {
        assert!(!hidden(champion, slot), "{champion}");
    }
    for (champion, slot) in [("Akali", W), ("Khazix", R), ("Shaco", Q), ("Talon", R)] {
        assert!(hidden(champion, slot), "{champion}");
    }
    let gone = key("Camille", R).states.iter().find(|state| state.kind == StateKind::Untargetable);
    assert!(gone.is_some(), "she leaps out of reach");
}

#[test]
fn a_prize_that_wants_something_first_is_not_given_for_free() {
    // Singed roots only who he throws into his own glue, and Shen's blade hurts more only through one.
    let roots = |c: &gamedata::kit::Control| c.kind == ControlKind::Root;
    assert!(!key("Singed", E).controls.iter().any(roots));
    // Varus: the missing health is of the arrow that follows the key, not of the key.
    assert!(!key("Varus", W).hits.iter().any(|hit| hit.when == When::Always && hit.timing == Timing::Instant));
    // The bird's speed is for the road: it is taken from her by the first blow.
    assert!(key("Quinn", R).boosts.iter().all(|boost| boost.conditional) && key("Quinn", R).cooldown == [120.0]);
    // Yorick runs at whoever the Mist hit, which it does when it does anything.
    let yorick = fighter(&at_11("Yorick"), &[]);
    assert!(yorick.abilities.iter().flat_map(|key| &key.packets).any(|packet| {
        matches!(packet.effect, PacketEffect::Boost { stat: BoostStat::MoveSpeed, seconds, .. } if seconds == 4.0)
    }));
    // Sett's grit is what he has lost, and none before the first blow.
    let grit = key("Sett", W).hits.iter().filter(|hit| hit.kind == HitKind::True && hit.when == When::Always);
    assert!(grit
        .flat_map(|hit| &hit.formula.terms)
        .any(|term| { term.factors.iter().any(|f| format!("{f:?}").contains("MissingHealth")) }));
}
