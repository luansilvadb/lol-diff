//! Items that go off when their owner heals or shields an ally: who sets them off and what each time
//! is worth, by the wording of the game ("Healing or Shielding an ally").

mod common;

use combat::{simulate, Ability, Aim, Effect, Event, Fighter, PacketEffect, Scene};
use common::{close, fighter, on, person};
use fighters::Person;

const SETS_OFF: [&str; 3] = ["Echoes of Helia", "Staff of Flowing Water", "Ardent Censer"];

fn in_team(champion: &str, items: &[&str]) -> Fighter {
    fighter(&Person { alone: false, ..person(champion, 13) }, items)
}

fn on_support(made: &Fighter) -> Vec<&Ability> {
    let gift = |effect: &'_ Effect| matches!(effect, Effect::Triggered { on: Event::Support, .. });
    let found = made.effects.iter().filter(|effect| gift(effect));
    found.filter_map(|effect| if let Effect::Triggered { does, .. } = effect { Some(&**does) } else { None }).collect()
}

/// How a fight of three against three goes with what the item sets off, and without it.
fn matters(champion: &str, item: &str) -> bool {
    let holder = in_team(champion, &[item]);
    assert!(!on_support(&holder).is_empty(), "{item} says nothing of helping an ally");
    let mut plain = holder.clone();
    plain.effects.retain(|effect| !matches!(effect, Effect::Triggered { on: Event::Support, .. }));
    let friends = [in_team("Ornn", &[]), in_team("Jinx", &[])];
    let foes = [in_team("Garen", &[]), in_team("Ashe", &[]), in_team("Annie", &[])];
    let goes = |one: Fighter| {
        let ours = [one, friends[0].clone(), friends[1].clone()];
        simulate(Scene::TeamFight, &ours, &foes).expect("both sides stand")
    };
    format!("{:?}", goes(holder)) != format!("{:?}", goes(plain))
}

#[test]
fn a_mage_with_nothing_for_an_ally_never_sets_them_off() {
    // Viktor shields and Swain heals nobody but himself.
    for champion in ["Viktor", "Swain", "Ahri", "Syndra"] {
        for item in SETS_OFF {
            assert!(!matters(champion, item), "{champion} with {item}");
        }
    }
}

#[test]
fn a_mage_who_shields_allies_does() {
    for (champion, item) in [("Lux", SETS_OFF[0]), ("Lux", SETS_OFF[2]), ("Seraphine", SETS_OFF[1])] {
        assert!(matters(champion, item), "{champion} with {item}");
    }
}

#[test]
fn echoes_of_helia_heals_no_more_than_was_stored() {
    for champion in ["Lux", "Soraka", "Sona"] {
        let made = in_team(champion, &["Echoes of Helia"]);
        let [heal] = on_support(&made)[..] else { panic!("one thing goes off") };
        let packet = heal.packets.iter().find(|packet| packet.effect == PacketEffect::Heal).expect("it heals");
        // The owner is no ally of its own.
        assert!(matches!(packet.aim, Aim::Ally(_)), "{champion}: {:?}", packet.aim);
        // 80 to 270 charges by level is all that can be there, and it takes damage to get them back.
        let each = on(&made, &packet.amount);
        assert!(each <= 80.0 + 10.0 * 12.0, "{champion}: {each}");
        assert!(heal.cooldown > 1.0, "{champion}: {} s", heal.cooldown);
    }
}

#[test]
fn what_the_staff_and_the_censer_give() {
    let boosts = |item: &str| {
        let made = in_team("Lulu", &[item]);
        let mut out: Vec<(Aim, combat::BoostStat, f64)> = Vec::new();
        for packet in on_support(&made).iter().flat_map(|ability| &ability.packets) {
            if let PacketEffect::Boost { stat, seconds } = packet.effect {
                close(seconds, 6.0);
                out.push((packet.aim, stat, on(&made, &packet.amount)));
            }
        }
        out
    };
    // The owner and the one helped get it, once each.
    for (item, stat, size) in [
        (SETS_OFF[1], combat::BoostStat::AbilityPower, 40.0),
        (SETS_OFF[1], combat::BoostStat::AbilityHaste, 15.0),
        (SETS_OFF[2], combat::BoostStat::AttackSpeed, 0.25),
    ] {
        let given: Vec<_> = boosts(item).into_iter().filter(|(_, of, _)| *of == stat).collect();
        assert_eq!(given.len(), 2, "{item}: {given:?}");
        assert!(given.iter().any(|(aim, ..)| *aim == Aim::Caster));
        assert!(given.iter().any(|(aim, ..)| matches!(aim, Aim::Ally(_))));
        given.iter().for_each(|(.., found)| close(*found, size));
    }
}
