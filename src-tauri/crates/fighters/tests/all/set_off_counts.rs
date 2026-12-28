//! What is counted, by what counts it: each rule on the champions that showed it, by hand from the
//! words of the game.

use std::collections::BTreeMap;

use combat::{Aim, BoostStat, Condition, Effect, Event, Fighter, PacketEffect, Rule};
use super::common::{at_11, close, fighter, raised, struck, triggered};

const W: usize = 1;
const E: usize = 2;
const R: usize = 3;

#[test]
fn every_second_attack_counts_while_the_ultimate_of_jax_is_up() {
    let made = fighter(&at_11("Jax"), &[]);
    let hits = made.effects.iter().find_map(|effect| match effect {
        Effect::EveryNth { hits, every: 3, .. } => Some(struck(&made, hits)[1]),
        _ => None,
    });
    let third = hits.expect("the third attack");
    // 130 at rank 2: up to half as much again, for as much of the fight as the ultimate lasts.
    assert!(third > 130.0 * 1.05 && third < 130.0 * 1.5, "{third}");
}

#[test]
fn what_the_third_hit_gives_is_no_key_to_press() {
    let made = fighter(&at_11("Vi"), &[]);
    // Q, E and R: the W is counted on her attacks.
    assert_eq!(made.abilities.len(), 3);
    let cut = triggered(&made)
        .find(|(_, _, does)| does.packets.iter().any(|packet| matches!(packet.effect, PacketEffect::Reduction { .. })));
    assert!(matches!(cut.expect("a fifth of the armor").0, Event::Nth { every: 3, .. }));
    assert!(raised(&made, BoostStat::AttackSpeed).is_some());
}

fn rules(made: &Fighter) -> Vec<&Rule> {
    let rule = |effect: &'_ Effect| matches!(effect, Effect::Rule(_));
    let rules = made.effects.iter().filter(|effect| rule(effect));
    rules.filter_map(|effect| if let Effect::Rule(rule) = effect { Some(rule) } else { None }).collect()
}

#[test]
fn a_count_that_is_never_lost_comes_to_the_fight_almost_full() {
    for (name, every) in [("Annie", 5.0), ("Pantheon", 5.0)] {
        let made = fighter(&at_11(name), &[]);
        let found = rules(&made).into_iter().find_map(|rule| match rule {
            Rule::ComesCounted { already, .. } => Some(*already),
            _ => None,
        });
        close(found.expect("it does"), every - 1.0 - 0.25);
    }
    let lux = fighter(&at_11("Lux"), &[]);
    assert!(!rules(&lux).iter().any(|rule| matches!(rule, Rule::ComesCounted { .. })));
}

#[test]
fn a_key_that_hits_more_than_once_counts_as_many() {
    let hits = |name: &str| {
        let made = fighter(&at_11(name), &[]);
        let found = rules(&made).into_iter().filter_map(|rule| match rule {
            Rule::HitsMore { abilities, hits } => Some((usize::from(abilities.trailing_zeros() as u8), *hits)),
            _ => None,
        });
        found.collect::<Vec<_>>()
    };
    assert_eq!(hits("Kennen"), [(R, 3.0)]);
    assert_eq!(hits("Kaisa"), [(W, 2.0)]);
    assert_eq!(hits("Varus"), [(R, 3.0)]);
    assert_eq!(hits("XinZhao"), [(W, 2.0)]);
}

#[test]
fn the_same_key_is_never_weighted_by_both_rules() {
    // The sheet gives each repeated key one weight; a duplicate CountsTimes would multiply it again.
    let cases: [(&str, &[(usize, f64)]); 12] = [
        ("Brand", &[(R, 3.0)]),
        ("Kennen", &[(R, 3.0)]),
        ("Velkoz", &[(W, 2.0), (R, 3.0)]),
        ("Varus", &[(R, 3.0)]),
        ("Vi", &[]),
        ("Kaisa", &[(W, 2.0)]),
        ("Annie", &[]),
        ("Pantheon", &[]),
        ("XinZhao", &[(W, 2.0)]),
        ("Zac", &[]),
        ("Graves", &[]),
        ("Jax", &[]),
    ];
    for (name, expected) in cases {
        let made = fighter(&at_11(name), &[]);
        let mut more = BTreeMap::new();
        let mut times = BTreeMap::new();
        for rule in rules(&made) {
            match rule {
                Rule::HitsMore { abilities, hits } => {
                    for ability in 0..16 {
                        if abilities & (1 << ability) != 0 {
                            more.entry(ability).and_modify(|known: &mut f64| *known = known.max(*hits)).or_insert(*hits);
                        }
                    }
                }
                Rule::CountsTimes { ability, times: weight } => {
                    times.insert(usize::from(*ability), *weight);
                }
                _ => {}
            }
        }
        assert_eq!(more, expected.iter().copied().collect(), "{name} HitsMore");
        assert!(times.is_empty(), "{name} still has CountsTimes: {times:?}");
    }
}

#[test]
fn the_count_thresholds_match_the_ability_texts() {
    let cases: [(&str, &[u8], &[u16]); 12] = [
        ("Brand", &[3], &[3]),
        ("Kennen", &[3, 5], &[]),
        ("Velkoz", &[3], &[]),
        ("Varus", &[], &[3]),
        ("Vi", &[3], &[]),
        ("Kaisa", &[5], &[]),
        ("Annie", &[5], &[]),
        ("Pantheon", &[5], &[]),
        ("XinZhao", &[3], &[]),
        ("Zac", &[], &[]),
        ("Graves", &[], &[]),
        ("Jax", &[3], &[]),
    ];
    for (name, expected_cycles, expected_stored) in cases {
        let made = fighter(&at_11(name), &[]);
        let mut cycles: Vec<u8> = made.effects.iter().filter_map(|effect| match effect {
            Effect::EveryNth { every, .. } => Some(*every),
            _ => None,
        }).collect();
        let mut stored: Vec<u16> = made.effects.iter().filter_map(|effect| match effect {
            Effect::Stored { max, .. } => Some(*max),
            _ => None,
        }).collect();
        cycles.sort_unstable();
        cycles.dedup();
        stored.sort_unstable();
        stored.dedup();
        assert_eq!(cycles, expected_cycles, "{name} cycle thresholds");
        assert_eq!(stored, expected_stored, "{name} stored thresholds");
    }
}

#[test]
fn stacks_come_from_what_is_counted_and_run_out() {
    let grit = |name: &str| {
        let made = fighter(&at_11(name), &[]);
        let stacks = made.effects.into_iter().find_map(|effect| match effect {
            Effect::Stacks(stacks) => Some(stacks),
            _ => None,
        });
        stacks.expect("it stacks")
    };
    // Quickdraw only: one stack, and another for the three in four dashes that go towards a champion.
    // Damaging champions keeps them, so they do not run out while he fights.
    let graves = grit("Graves");
    assert_eq!((graves.abilities, graves.per_cast, graves.per_attack), (1 << E, 1.75, 0.0));
    close(graves.seconds, 0.0);
    // Every attack of Jax, for two and a half.
    let jax = grit("Jax");
    assert_eq!((jax.abilities, jax.per_cast, jax.per_attack), (0, 0.0, 1.0));
    close(jax.seconds, 2.5);
    // Attacking a champion keeps those of Irelia, and fury only falls after combat.
    for name in ["Irelia", "Tryndamere"] {
        close(grit(name).seconds, 0.0);
    }
}

#[test]
fn the_cloak_of_mordekaiser_comes_only_with_the_third_attack_or_ability() {
    let made = fighter(&at_11("Mordekaiser"), &[]);
    let full = |when: &[Condition]| when == [Condition::StacksFull];
    let cloak = triggered(&made).find(|(on, when, _)| **on == Event::Every && full(when));
    let (.., does) = cloak.expect("a cloak that waits for the count");
    close(does.cooldown, 1.0);
    assert!(does.packets.iter().all(|packet| matches!(packet.aim, Aim::Around { .. })), "{:?}", does.packets);
    let to_three = |effect: &Effect| matches!(effect, Effect::Stacks(count) if count.max == 3.0);
    assert!(made.effects.iter().any(to_three));
}
