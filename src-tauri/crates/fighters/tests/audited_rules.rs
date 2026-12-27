//! Rules found by reading 133 sheets beside the text of the game, each on the champions that showed it.

mod common;

use combat::{Ability, BoostStat, Effect, Event, Fighter, PacketEffect};
use common::{at_11, close, fighter, item, person, sheets, triggered};
use fighters::{prepare, Person, Why};

const W: usize = 1;
const E: usize = 2;
const R: usize = 3;

/// Seconds the first bonus of that stat lasts.
fn lasts(ability: &Ability, wanted: BoostStat) -> f64 {
    let mut packets = ability.packets.iter();
    let found = packets.find_map(|packet| match packet.effect {
        PacketEffect::Boost { stat, seconds } if stat == wanted => Some(seconds),
        _ => None,
    });
    found.expect("the key gives it")
}

fn told(who: &Person, from: &str, why: Why) -> bool {
    let prepared = prepare(sheets(), who).expect("a sheet");
    let left = prepared.left_out();
    left.iter().any(|left| left.from == from && left.why == why)
}

#[test]
fn what_each_hit_renews_lasts_as_long_as_the_fight() {
    // Ragnarok is said to last three seconds, and two and a half more from each attack.
    close(lasts(&fighter(&at_11("Olaf"), &[]).abilities[R], BoostStat::AttackDamage), 12.0);
    assert!(lasts(fighter(&at_11("Zeri"), &[]).abilities.last().expect("keys"), BoostStat::AttackSpeed) >= 12.0);
    // A takedown comes too seldom for that: it adds its 7 seconds in three uses of every ten.
    close(lasts(&fighter(&at_11("MasterYi"), &[]).abilities[R], BoostStat::AttackSpeed), 9.1);
    assert!(!told(&at_11("MasterYi"), "R", Why::NoWord));
}

#[test]
fn a_burn_that_goes_on_until_stopped_does_not_burn_faster_with_haste() {
    // One use is counted for two seconds of burning: it comes back in two, whatever the haste.
    let haste = |items: &[&str]| fighter(&at_11("Karthus"), items);
    for made in [haste(&[]), haste(&["Malignance", "Ionian Boots of Lucidity"])] {
        close(made.abilities[E].cooldown / (1.0 + made.stats.ability_haste / 100.0), 2.0);
    }
    assert!(item("Malignance").0 > 0);
    close(fighter(&at_11("Amumu"), &[]).abilities[W].cooldown, 2.0);
}

#[test]
fn half_of_a_fight_is_spent_in_each_of_two_forms() {
    // Jayce shreds 30% with the hammer in his hands, and Elise is a spider half of the time.
    let shreds = |made: &Fighter| {
        let packets = made.abilities.iter().flat_map(|key| &key.packets);
        let shares = packets.filter(|packet| matches!(packet.effect, PacketEffect::Reduction { .. }));
        shares.map(|packet| packet.amount.flat).collect::<Vec<_>>()
    };
    assert_eq!(shreds(&fighter(&at_11("Jayce"), &[])), [0.15, 0.15]);
    // The reach she loses as a spider, whole: 425.
    let spider = fighter(&at_11("Elise"), &[]);
    let reach = spider.abilities.iter().flat_map(|key| &key.packets).find_map(|packet| match packet.effect {
        PacketEffect::Boost { stat: BoostStat::AttackRange, .. } => Some(packet.amount.flat),
        _ => None,
    });
    assert!((reach.expect("she comes closer") + 212.5).abs() < 1.0);
    // Rell changes once and stays on foot.
    assert!(fighter(&at_11("Rell"), &[]).abilities[W].packets.iter().any(|packet| {
        matches!(packet.effect, PacketEffect::Boost { stat: BoostStat::AttackRange, .. }) && packet.amount.flat == 75.0
    }));
}

#[test]
fn charges_go_out_one_after_the_other() {
    for (champion, place, charges) in [("Caitlyn", W, 3), ("Corki", R, 4), ("Amumu", 0, 2)] {
        let made = fighter(&at_11(champion), &[]);
        let key = &made.abilities[place];
        assert_eq!(key.charges, charges, "{champion}");
        assert!(key.charge_wait > 0.0 && key.charge_wait < key.cooldown, "{champion}: {}", key.charge_wait);
        // The pause is the game's own, which no haste shortens.
        let hasty = fighter(&at_11(champion), &["Ionian Boots of Lucidity"]);
        assert_eq!(hasty.abilities[place].charge_wait, key.charge_wait, "{champion}");
    }
}

#[test]
fn a_key_for_an_ally_is_not_pressed_alone() {
    for (champion, key) in [("Kalista", "R"), ("Galio", "R"), ("Rakan", "E"), ("Shen", "R")] {
        let pressed = |alone: bool| {
            let who = Person { alone, ..at_11(champion) };
            let (_, origins) = prepare(sheets(), &who).expect("a sheet").explained(&[]);
            origins.abilities.iter().any(|from| from == key)
        };
        assert!(pressed(false) && !pressed(true), "{champion}");
        assert!(told(&at_11(champion), key, Why::NoAlly), "{champion}");
    }
}

#[test]
fn belveth_takes_her_true_form_from_who_dies() {
    let form = |level: u8| {
        let made = fighter(&person("Belveth", level), &[]);
        let health =
            triggered(&made).find_map(|(on, _, does)| (*on == Event::Takedown).then(|| lasts(does, BoostStat::Health)));
        health
    };
    // Not before the ultimate is learned.
    assert_eq!((form(5), form(11)), (None, Some(45.0)));
}

#[test]
fn a_form_with_other_keys_is_told_and_not_fought_in() {
    // Kled on foot and the two that Kayn may become are other champions, and said to be left out.
    for champion in ["Kled", "Kayn"] {
        assert!(told(&at_11(champion), "passive", Why::OtherForm), "{champion}");
    }
    assert!(fighter(&at_11("Kled"), &[]).effects.iter().any(|effect| matches!(effect, Effect::Lifeline { .. })));
}
