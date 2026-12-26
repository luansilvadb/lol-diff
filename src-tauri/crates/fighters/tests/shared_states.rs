//! States of an enemy that a whole team makes use of: who leaves them, who waits for them and who
//! finishes what another began.

mod common;

use combat::{Condition, Event, Fighter, Hitters, PacketEffect, Tag};
use common::{at_11, cast, close, fighter, on_hits, person, triggered};
use fighters::Person;

const E: usize = 2;
const R: usize = 3;

/// The marks its keys and its passive put on enemies, and for how long.
fn leaves(made: &Fighter, tag: Tag) -> Vec<f64> {
    let own = made.abilities.iter().flat_map(|key| &key.packets);
    let passive = triggered(made).flat_map(|(_, _, does)| &does.packets);
    let marks = own.chain(passive).filter_map(|packet| match packet.effect {
        PacketEffect::Tag { tag: left, seconds } if left == tag => Some(seconds),
        _ => None,
    });
    marks.collect()
}

#[test]
fn whoever_poisons_leaves_the_poison_for_the_others() {
    for (champion, keys) in [("Cassiopeia", 2), ("Singed", 1), ("Teemo", 2), ("Twitch", 2)] {
        let left = leaves(&fighter(&at_11(champion), &[]), Tag::Poisoned);
        assert_eq!(left.len(), keys, "{champion}: {left:?}");
        assert!(left.iter().all(|seconds| (0.5..=5.0).contains(seconds)), "{champion}: {left:?}");
    }
    // A burn or a wound is no poison.
    for champion in ["Brand", "Darius", "Malzahar"] {
        assert!(leaves(&fighter(&at_11(champion), &[]), Tag::Poisoned).is_empty(), "{champion}");
    }
}

#[test]
fn the_fangs_hurt_more_only_who_is_poisoned() {
    // Twin Fang at rank 3: 52 at first and 4 a level, and 70 more on the poisoned.
    let made = fighter(&Person { ranks: Some([1, 3, 5, 2]), ..person("Cassiopeia", 11) }, &[]);
    let plain = cast(&made, &made.abilities[E])[1];
    let more = triggered(&made).find(|(_, when, _)| when.contains(&Condition::Tagged { tag: Tag::Poisoned }));
    let (on, _, does) = more.expect("the poisoned take more");
    assert!(matches!(on, Event::Counted(counted) if !counted.attacks && counted.abilities == 1 << E));
    close(cast(&made, does)[1], 120.0);
    assert!(plain < 120.0, "the rest does not count it again: {plain}");
}

#[test]
fn an_ultimate_that_wants_an_enemy_in_the_air_waits_for_one() {
    let needs = |champion: &str| fighter(&at_11(champion), &[]).abilities[R].needs;
    assert_eq!(needs("Yasuo"), Some(Tag::Airborne));
    // Those that lift the target themselves wait for nobody.
    for champion in ["Yone", "Malphite", "Alistar", "Vi"] {
        assert_eq!(needs(champion), None, "{champion}");
    }
}

#[test]
fn samira_leaps_at_whoever_is_held() {
    let samira = fighter(&at_11("Samira"), &[]);
    let leap = triggered(&samira).find(|(_, _, does)| does.needs == Some(Tag::Immobilized));
    let (on, _, does) = leap.expect("she leaps");
    assert_eq!((on, does.range + does.dash), (&Event::Every, 650.0));
    // Not sooner than she attacks again.
    close(does.cooldown, 1.0 / samira.stats.attack_speed);
}

#[test]
fn friends_finish_what_braum_begins() {
    let braum = |alone: bool| fighter(&Person { alone, ..at_11("Braum") }, &[]);
    let with_friends = braum(false);
    let nth = triggered(&with_friends).find_map(|(on, when, does)| match on {
        Event::Nth { counted, by, every, .. } => Some((*counted, *by, *every, when.clone(), does.clone())),
        _ => None,
    });
    let (counted, by, every, when, does) = nth.expect("the team counts");
    // Four hits in all: his own first one leaves the mark, and the attacks of anybody are the rest.
    assert!(counted.attacks && by == Hitters::Team && every == 3);
    let [Condition::Tagged { tag: tag @ Tag::Mark(_) }] = when[..] else { panic!("only on the marked: {when:?}") };
    assert_eq!(leaves(&with_friends, tag).len(), 1);
    assert!(!does.controls.is_empty() && cast(&with_friends, &does)[1] > 0.0);
    // By himself he lands all four, as before.
    assert!(!triggered(&braum(true)).any(|(on, ..)| matches!(on, Event::Nth { .. })));
    assert_eq!(on_hits(&with_friends), on_hits(&braum(true)));
}
