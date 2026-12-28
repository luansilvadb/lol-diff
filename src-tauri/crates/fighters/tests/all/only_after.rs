//! What a key does after another one, to whoever is dying, or past the armor of its target: the
//! simulator sees when, and nobody has to guess how often.

use combat::{BoostStat, Condition, ControlKind as Held, Effect, Event, Fighter, PacketEffect};
use fighters::Person;
use crate::common::{at_11, close, fighter, flat, key, on, plain, pressed, struck, triggered};
use gamedata::kit::Slot::{self, E, Q};

/// The figure of a blow at the third rank.
fn of_the_sheet(champion: &str, slot: Slot, source: &str) -> f64 {
    plain(key(champion, slot).hits.iter().find(|hit| hit.source == source).expect("the blow"), 3)
}

#[test]
fn the_second_key_of_a_combo_does_more_only_after_the_first() {
    let (jarvan, lance) = pressed(&at_11("JarvanIV"), Q);
    assert_eq!(lance.controls, []);
    let thrown = |made: &Fighter| {
        made.effects.iter().any(|effect| match effect {
            Effect::Mark { crowd, .. } => crowd.controls.iter().any(|control| control.kind == Held::Airborne),
            _ => false,
        })
    };
    assert!(thrown(&jarvan) && thrown(&fighter(&at_11("Rammus"), &[])));
    // Frostbite bites once, and again on whoever was chilled.
    let (anivia, bite) = pressed(&at_11("Anivia"), E);
    let once = of_the_sheet("Anivia", E, "TotalDamage");
    close(flat(&bite), once);
    let again = anivia.effects.iter().find_map(|effect| match effect {
        Effect::Mark { hits, .. } => Some(struck(&anivia, hits)[1]),
        _ => None,
    });
    close(again.expect("the chill"), once);
}

#[test]
fn what_is_only_for_who_is_dying_waits_for_that() {
    let ekko = fighter(&at_11("Ekko"), &[]);
    let line = Condition::TargetBelow(0.3);
    let hits = triggered(&ekko)
        .filter(|(on, when, _)| matches!(on, Event::Counted(counted) if counted.attacks) && when.contains(&line));
    assert_eq!(hits.count(), 1);
}

#[test]
fn armor_and_life_that_only_one_key_takes_are_that_keys() {
    // The wind's armor is ignored by critical strikes alone, and only what is bonus of it: 20 of 80.
    let yasuo = fighter(&at_11("Yasuo"), &["Infinity Edge"]);
    let ignored = yasuo.abilities[3].packets.iter().find_map(|packet| match packet.effect {
        PacketEffect::Boost { stat: BoostStat::ArmorPen, .. } => Some(on(&yasuo, &packet.amount)),
        _ => None,
    });
    close(ignored.expect("the armor"), 0.6 * 0.25 * yasuo.stats.crit_chance);
    let (_, gangplank) = pressed(&at_11("Gangplank"), E);
    let barrel = of_the_sheet("Gangplank", E, "BonusDamageToChampions");
    // 40% of the 80 armor of an ordinary fighter.
    close(flat(&gangplank), barrel * 180.0 / 148.0);
    let samira = fighter(&at_11("Samira"), &["Bloodthirster"]);
    let steals = samira.abilities[3].packets.iter().find_map(|packet| match packet.effect {
        PacketEffect::Boost { stat: BoostStat::Omnivamp, .. } => Some(on(&samira, &packet.amount)),
        _ => None,
    });
    close(steals.expect("the ten shots heal"), samira.stats.life_steal);
}

#[test]
fn a_repeat_follows_its_own_first_cast() {
    // The note sung again roots whom the first one slowed: for sure, so whole, a third of the times
    // for the third of the basic keys it is.
    let seraphine = fighter(&at_11("Seraphine"), &[]);
    let echoed: Vec<(Held, f64)> = seraphine
        .effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::EveryNth { crowd, .. } => Some(&crowd.controls),
            _ => None,
        })
        .flatten()
        .map(|control| (control.kind, control.seconds))
        .collect();
    assert_eq!(echoed.len(), 1, "{echoed:?}");
    assert_eq!(echoed[0].0, Held::Root);
    close(echoed[0].1, 1.3 / 3.0);
}

#[test]
fn a_poison_cuts_healing_only_while_the_potion_is_drunk() {
    let cut = |ranks| {
        let made = fighter(&Person { ranks: Some(ranks), ..at_11("Singed") }, &[]);
        let found = made.abilities[0].packets.iter().find(|packet| {
            matches!(packet.effect, PacketEffect::Boost { stat: BoostStat::HealingReceived, seconds } if seconds == 3.0)
        });
        found.map(|packet| on(&made, &packet.amount))
    };
    assert_eq!(cut([3, 1, 1, 0]), None, "not learned");
    // Its 25 s outlast a fight, and of the 100 s it takes to come back, 60 pass between two fights.
    close(cut([5, 1, 3, 2]).expect("learned"), 0.4 * 0.6);
}
