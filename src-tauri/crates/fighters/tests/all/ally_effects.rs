use combat::{Aim, AllyPick, BoostStat, Delivery, Effect, Packet, PacketEffect, Rule};
use fighters::{prepare, Person};

use super::common;

fn person(champion: &str, alone: bool) -> Person {
    Person { alone, ..common::at_11(champion) }
}

fn key(champion: &str, key: &str, alone: bool) -> combat::Ability {
    let (fighter, origins) =
        prepare(common::sheets(), &person(champion, alone)).expect("champion sheet").explained(&[]);
    let at = origins.abilities.iter().position(|origin| origin == key).expect("ability key");
    fighter.abilities[at].clone()
}

fn enemy_damage(packet: &&Packet) -> bool {
    matches!(packet.effect, PacketEffect::Damage(_)) && packet.aim == Aim::Enemy
}

#[test]
fn projectile_screens_cover_the_other_allies() {
    for (champion, slot) in [("Braum", "E"), ("Yasuo", "W")] {
        let screen = key(champion, slot, false);
        let guards = screen.packets.iter().filter(|packet| {
            matches!(packet.effect, PacketEffect::Boost { stat: BoostStat::DamageReduction, .. })
                && packet.aim == Aim::Ally(AllyPick::Others)
        });
        assert_eq!(guards.count(), 1, "{champion} {slot}: {:?}", screen.packets);
    }
}

#[test]
fn galio_lands_his_r_damage_once_and_keeps_the_ally_shield() {
    let r = key("Galio", "R", false);
    assert_eq!(r.packets.iter().filter(enemy_damage).count(), 1, "{r:?}");
    assert!(r.packets.iter().any(|packet| {
        matches!(packet.effect, PacketEffect::Shield { .. }) && packet.aim == Aim::Ally(AllyPick::Others)
    }));
}

#[test]
fn milio_passive_is_one_count_for_each_ally_hit() {
    let fighter = common::fighter(&person("Milio", false), &[]);
    let found = fighter.effects.iter().find_map(|effect| match effect {
        Effect::EveryNth { counted, every: 1, per_target: false, hits, .. } => Some((counted, hits)),
        _ => None,
    });
    let (counted, hits) = found.expect("one passive count per supported ability");
    assert!(!counted.attacks && counted.abilities != 0);
    // The one trigger carries both parts of the passive: burst and burn.
    assert_eq!(hits.len(), 2);
}

#[test]
fn nami_e_is_one_empowerment_per_ally_strike() {
    let e = key("Nami", "E", false);
    let damage: Vec<&Packet> = e.packets.iter().filter(enemy_damage).collect();
    assert_eq!(damage.len(), 1, "{e:?}");
    assert!(matches!(damage[0].delivery, Delivery::OverTime { .. }), "{damage:?}");
}

#[test]
fn a_bond_heals_off_the_allys_damage_within_the_record_reach() {
    let bonds = |alone| {
        let made = common::fighter(&person("Braum", alone), &["Knight's Vow"]);
        let rules = made.effects.into_iter().filter_map(|effect| match effect {
            Effect::Rule(rule @ (Rule::Redirect { .. } | Rule::AllyVamp { .. })) => Some(rule),
            _ => None,
        });
        rules.collect::<Vec<_>>()
    };
    let of = AllyPick::Strongest;
    let redirect = Rule::Redirect { share: 0.14, of, within: 1250.0 };
    let vamp = Rule::AllyVamp { share: 0.12, of, within: 1250.0 };
    let found = bonds(false);
    assert!(found.len() == 2 && found.contains(&redirect) && found.contains(&vamp), "{found:?}");
    assert!(bonds(true).is_empty());
}
