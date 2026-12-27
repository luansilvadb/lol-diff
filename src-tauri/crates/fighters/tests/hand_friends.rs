//! Who gets the heals and shields of a champion, alone and with friends, and where its dashes go.

mod common;

use combat::{Aim, AllyPick, Fighter, Packet, PacketEffect};
use common::{fighter, person};
use fighters::{prepare, Person, Why};

const Q: usize = 0;
const W: usize = 1;
const E: usize = 2;
const R: usize = 3;

fn with_friends(champion: &str) -> Person {
    Person { alone: false, ..person(champion, 16) }
}

fn made(champion: &str, alone: bool) -> Fighter {
    fighter(&Person { alone, ..with_friends(champion) }, &[])
}

fn helps(packet: &&Packet) -> bool {
    matches!(packet.effect, PacketEffect::Heal | PacketEffect::Shield { .. })
}

/// Whom the heals and shields of a key go to, in order.
fn aims(champion: &str, alone: bool, key: usize) -> Vec<Aim> {
    let who = Person { alone, ..with_friends(champion) };
    let (fighter, origins) = prepare(common::sheets(), &who).expect("a sheet").explained(&[]);
    // A key for an ally has no place in a fight without one, so the ones after it move up.
    let place = origins.abilities.iter().position(|from| from == ["Q", "W", "E", "R"][key]);
    let packets = place.map(|place| fighter.abilities[place].packets.clone()).unwrap_or_default();
    packets.iter().filter(helps).map(|packet| packet.aim).collect()
}

/// For a heal the champion may keep, and for one only for another.
const NEEDIEST: Aim = Aim::Ally(AllyPick::NeediestOrCaster);
const NEEDIEST_OTHER: Aim = Aim::Ally(AllyPick::Neediest);
/// The same for what protects.
const IN_DANGER: Aim = Aim::Ally(AllyPick::StrongestInDangerOrCaster);
const IN_DANGER_OTHER: Aim = Aim::Ally(AllyPick::StrongestInDanger);
const ALL: Aim = Aim::Ally(AllyPick::All);

#[test]
fn a_heal_goes_to_who_needs_it_and_a_shield_to_who_matters() {
    assert_eq!(aims("Nami", false, W), [NEEDIEST]);
    assert_eq!(aims("Lulu", false, E), [IN_DANGER]);
    assert_eq!(aims("Orianna", false, E), [IN_DANGER]);
    assert_eq!(aims("Ivern", false, E), [IN_DANGER]);
    // The champion is an ally of its own when nobody else is there.
    for (champion, key) in [("Nami", W), ("Orianna", E), ("Ivern", E)] {
        assert_eq!(aims(champion, true, key), [Aim::Caster], "{champion}");
    }
}

#[test]
fn what_reaches_everyone_reaches_the_champion_too() {
    for (champion, key) in [("Lux", W), ("Senna", Q), ("Senna", R), ("Renata", E), ("Rakan", Q), ("Soraka", R)] {
        assert_eq!(aims(champion, false, key), [ALL], "{champion}");
        assert_eq!(aims(champion, true, key), [Aim::Caster], "{champion}");
    }
}

#[test]
fn an_ally_and_the_champion_both_get_their_part() {
    assert_eq!(aims("Kayle", false, W), [NEEDIEST_OTHER, Aim::Caster]);
    assert_eq!(aims("Kayle", true, W), [Aim::Caster]);
}

#[test]
fn what_is_only_for_another_is_worth_nothing_alone() {
    for (champion, key, to) in
        [("Soraka", W, NEEDIEST_OTHER), ("Shen", R, IN_DANGER_OTHER), ("TahmKench", R, IN_DANGER_OTHER)]
    {
        assert!(aims(champion, false, key).contains(&to), "{champion}");
        assert_eq!(aims(champion, true, key), [], "{champion}");
        let left = prepare(common::sheets(), &person(champion, 16)).expect("a sheet").left_out().to_vec();
        assert!(left.iter().any(|left| left.why == Why::NoAlly), "{champion}: {left:?}");
    }
}

#[test]
fn one_key_with_two_uses_helps_a_friend_or_hurts_an_enemy() {
    let hurts = |fighter: &Fighter| {
        let mut packets = fighter.abilities[E].packets.iter();
        packets.any(|packet| packet.aim == Aim::Enemy)
    };
    assert!(hurts(&made("Lulu", true)) && aims("Lulu", true, E).is_empty());
    // With friends each use goes one way or the other: both are there, for a share of the uses.
    assert!(hurts(&made("Lulu", false)) && !aims("Lulu", false, E).is_empty());
}

/// How far a key goes in, and how far it takes the champion away.
fn moves(champion: &str, key: &str) -> (f64, f64) {
    moves_with(&person(champion, 16), key)
}

fn moves_with(who: &Person, key: &str) -> (f64, f64) {
    let prepared = prepare(common::sheets(), who).expect("a sheet");
    // A key that does nothing in a fight has no place, so the ones after it move up.
    let (fighter, origins) = prepared.explained(&[]);
    let place = origins.abilities.iter().position(|from| from == key).expect("the key is there");
    let ability = &fighter.abilities[place];
    let away = ability.packets.iter().filter(|packet| packet.effect == PacketEffect::Retreat);
    (ability.dash, away.map(|packet| packet.amount.flat).sum())
}

#[test]
fn a_way_out_is_not_a_way_in() {
    for (champion, key) in [("Caitlyn", "E"), ("Graves", "R"), ("Quinn", "E")] {
        let (closes, wins) = moves(champion, key);
        assert!(closes == 0.0 && wins > 0.0, "{champion}: {closes} {wins}");
    }
    for (champion, key) in [("Leona", "E"), ("Alistar", "W"), ("Irelia", "Q"), ("Riven", "E")] {
        let (closes, wins) = moves(champion, key);
        assert!(closes > 0.0 && wins == 0.0, "{champion}: {closes} {wins}");
    }
}

#[test]
fn a_dash_to_a_friend_is_a_way_out_only_with_a_friend() {
    // Braum's W goes to an ally and no other way.
    assert_eq!(moves("Braum", "W"), (0.0, 0.0));
    let (closes, wins) = moves_with(&with_friends("Braum"), "W");
    assert!(closes == 0.0 && wins > 0.0, "{closes} {wins}");
    let told = prepare(common::sheets(), &person("Braum", 16)).expect("a sheet").left_out().to_vec();
    assert!(told.iter().any(|left| left.from == "W" && left.why == Why::NoAlly), "{told:?}");
}

#[test]
fn a_dash_that_needs_somebody_there_says_so() {
    let needs = |champion: &str, key: usize| made(champion, true).abilities[key].dash_needs_enemy;
    for (champion, key) in [("Irelia", Q), ("Yasuo", E), ("Alistar", W), ("MasterYi", Q)] {
        assert!(needs(champion, key), "{champion}");
    }
    // These go wherever they are pointed.
    for (champion, key) in [("Ahri", R), ("Riven", E), ("Graves", E)] {
        assert!(!needs(champion, key), "{champion}");
    }
}

#[test]
fn a_dash_and_the_range_left_make_the_whole_reach() {
    let leona = made("Leona", true);
    let blade = &leona.abilities[E];
    assert!(blade.aimed && blade.width > 0.0);
    assert!((blade.range + blade.dash - 875.0).abs() < 50.0, "{} + {}", blade.range, blade.dash);
}
