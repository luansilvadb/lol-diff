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
    made(champion, alone).abilities[key].packets.iter().filter(helps).map(|packet| packet.aim).collect()
}

const NEEDIEST: Aim = Aim::Ally(AllyPick::Neediest);
const STRONGEST: Aim = Aim::Ally(AllyPick::Strongest);
const ALL: Aim = Aim::Ally(AllyPick::All);

#[test]
fn a_heal_goes_to_who_needs_it_and_a_shield_to_who_matters() {
    assert_eq!(aims("Nami", false, W), [NEEDIEST]);
    assert_eq!(aims("Lulu", false, E), [STRONGEST]);
    assert_eq!(aims("Orianna", false, E), [STRONGEST]);
    assert_eq!(aims("Ivern", false, E), [STRONGEST]);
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
    assert_eq!(aims("Kayle", false, W), [NEEDIEST, Aim::Caster]);
    assert_eq!(aims("Kayle", true, W), [Aim::Caster]);
}

#[test]
fn what_is_only_for_another_is_worth_nothing_alone() {
    for (champion, key, to) in [("Soraka", W, NEEDIEST), ("Shen", R, STRONGEST), ("TahmKench", R, STRONGEST)] {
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
    assert!(!hurts(&made("Lulu", false)));
}

/// How far a key goes in, and how far it takes the champion away.
fn moves(champion: &str, key: &str) -> (f64, f64) {
    let prepared = prepare(common::sheets(), &person(champion, 16)).expect("a sheet");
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
    // To a friend only: there is no such word, and it says so.
    assert_eq!(moves("Shen", "R"), (0.0, 0.0));
}

#[test]
fn a_dash_and_the_range_left_make_the_whole_reach() {
    let leona = made("Leona", true);
    let blade = &leona.abilities[E];
    assert!(blade.aimed && blade.width > 0.0);
    assert!((blade.range + blade.dash - 875.0).abs() < 50.0, "{} + {}", blade.range, blade.dash);
}
