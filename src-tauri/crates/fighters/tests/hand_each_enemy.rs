//! What is counted on each enemy apart, and what grows with how many of them are near. The numbers are
//! the game's, from the values of its files and the words of its tooltips (patch 16.24).

mod common;

use combat::{Condition, Effect, Fighter, NthBeside, PacketEffect, Rule, Stat};
use common::{at_11, fighter, struck, triggered};

/// Q at rank 5, E at 3, R at 2 and W at 1.
fn made(champion: &str) -> Fighter {
    fighter(&at_11(champion), &[])
}

/// How many more hits a use of each key counts for.
fn more_hits(made: &Fighter) -> Vec<(u16, f64)> {
    let hits = made.effects.iter().filter_map(|effect| match effect {
        Effect::Rule(Rule::HitsMore { abilities, hits }) => Some((*abilities, *hits)),
        _ => None,
    });
    hits.collect()
}

#[test]
fn a_key_that_lands_more_than_once_fills_the_count_of_each_enemy() {
    // The rift opens twice; the ray counts three times.
    assert_eq!(more_hits(&made("Velkoz")), vec![(0b10, 2.0), (0b1000, 3.0)]);
    let brand = made("Brand");
    assert!(more_hits(&brand).iter().all(|more| *more == (0b1000, 3.0)));
    let per_target = |effect: &Effect| matches!(effect, Effect::EveryNth { every: 3, per_target: true, .. });
    assert!(brand.effects.iter().any(per_target));
    // The third stack bursts on the victim and around them, for the same.
    let burst = brand.effects.iter().find_map(|effect| match effect {
        Effect::NthBeside(NthBeside { every: 3, targets, hits, .. }) => Some((*targets, struck(&brand, hits))),
        _ => None,
    });
    let own = brand.effects.iter().find_map(|effect| match effect {
        Effect::EveryNth { hits, .. } => Some(struck(&brand, hits)),
        _ => None,
    });
    assert_eq!(burst, own.map(|own| (1.5, own)));
}

#[test]
fn tahm_kench_keeps_more_with_two_enemies_near() {
    let kench = made("TahmKench");
    let near = |when: &&Vec<Condition>| matches!(when.as_slice(), [Condition::Surrounded(_)]);
    let found = triggered(&kench).find(|(_, when, _)| near(when));
    let (_, when, does) = found.expect("a part for when he is surrounded");
    assert_eq!(when, &vec![Condition::Surrounded(2400.0)]);
    let packet = &does.packets[0];
    assert!(matches!(packet.effect, PacketEffect::Shield { .. }));
    // Rank 3: 46% of the health lost instead of 31%.
    let [lost] = packet.amount.terms.as_slice() else { panic!("one term: {:?}", packet.amount) };
    assert_eq!(lost.stat, Stat::MissingHealth);
    assert!((lost.coef - 0.15).abs() < 1.0e-6, "{}", lost.coef);
}
