//! The complements: how a champion works, filled with the game's numbers.

mod common;

use common::{ability, at, close, kit};
use gamedata::kit::{Factor, Kit, Mechanic, Slot, Stat, Trigger};

fn found<T>(sheet: &Kit, pick: impl Fn(&Mechanic) -> Option<T>) -> T {
    let found = sheet.mechanics.iter().find_map(pick);
    found.unwrap_or_else(|| panic!("{}: {:#?}", sheet.champion, sheet.mechanics))
}

#[test]
fn no_champion_of_the_recordings_has_a_piece_that_failed() {
    let champions = "kalista draven braum riven lux urgot diana azir zed jhin blitzcrank swain darius \
                     tryndamere morgana yasuo zaahen jarvaniv tahmkench irelia elise";
    for champion in champions.split_whitespace() {
        let failed: Vec<String> = kit(champion).review.into_iter().filter(|l| l.starts_with("complement")).collect();
        assert!(failed.is_empty(), "{champion}: {failed:?}");
    }
}

#[test]
fn spears_stored_until_released() {
    let sheet = kit("kalista");
    let (release, first, each) = found(&sheet, |m| match m {
        Mechanic::Stored { release, first, each, .. } => Some((*release, first.clone(), each.clone())),
        _ => None,
    });
    assert_eq!(release, Some(Slot::E));
    close(at(&first[0].formula, 1, 1), 5.0 + 0.7 * 150.0 + 0.65 * 100.0);
    assert_eq!(each.len(), 1);
    assert!(ability(&sheet, Slot::E).hits.is_empty(), "the mechanic now says when they land");
}

#[test]
fn every_nth_hit_with_its_control() {
    let (every, controls) = found(&kit("braum"), |m| match m {
        Mechanic::EveryNth { every, controls, .. } => Some((*every, controls.len())),
        _ => None,
    });
    assert_eq!((every, controls), (4, 1));
}

#[test]
fn an_axe_that_comes_back_and_a_second_cast() {
    let held = found(&kit("draven"), |m| match m {
        Mechanic::Boomerang { slot: Slot::Q, held, .. } => Some(*held),
        _ => None,
    });
    assert_eq!(held, 2);
    let times = found(&kit("riven"), |m| match m {
        Mechanic::Recast { slot: Slot::Q, times, .. } => Some(*times),
        _ => None,
    });
    assert_eq!(times, 2);
}

#[test]
fn a_mark_and_what_spends_it() {
    let spent = found(&kit("lux"), |m| match m {
        Mechanic::Mark { spent, .. } => Some(spent.clone()),
        _ => None,
    });
    assert!(spent.contains(&Trigger::Attack));
}

#[test]
fn rapid_fire_execute_and_a_hit_on_cooldown() {
    let sheet = kit("urgot");
    let shots = found(&sheet, |m| match m {
        Mechanic::RapidFire { per_second, replaces_attacks, .. } => Some((*per_second, *replaces_attacks)),
        _ => None,
    });
    assert_eq!(shots, (3.0, true));
    let below = found(&sheet, |m| match m {
        Mechanic::Execute { below, .. } => Some(at(below, 1, 11)),
        _ => None,
    });
    close(below, 0.25);
    let legs = found(&sheet, |m| match m {
        Mechanic::EachOnCooldown { count, .. } => Some(*count),
        _ => None,
    });
    assert_eq!(legs, 6);
}

#[test]
fn what_a_critical_strike_and_full_stacks_give() {
    let tryndamere = kit("tryndamere");
    let back = &ability(&tryndamere, Slot::E).refunds;
    let [given] = back.as_slice() else {
        panic!("{back:?}");
    };
    assert_eq!(given.on, Trigger::Attack);
    let seconds = given.refund.seconds.as_ref().expect("in seconds");
    let always_critical = |f: &Factor| f64::from(matches!(f, Factor::Stat(s) if s.stat == Stat::CritChance));
    close(seconds.value(1, 1, &always_critical), 1.5);
    close(seconds.value(1, 1, &|_| 0.0), 0.0);

    let zaahen = kit("zaahen");
    let times = found(&zaahen, |m| match m {
        Mechanic::AtMaxStacks { times, .. } => Some(*times),
        _ => None,
    });
    assert_eq!(times, Some(2.0));
}

#[test]
fn stacks_soldiers_echoes_and_magazines() {
    found(&kit("diana"), |m| matches!(m, Mechanic::Stacking { .. }).then_some(()));
    found(&kit("diana"), |m| matches!(m, Mechanic::Reset { reset: Slot::E, .. }).then_some(()));
    let soldiers = found(&kit("azir"), |m| match m {
        Mechanic::Proxy { max, .. } => Some(*max),
        _ => None,
    });
    assert_eq!(soldiers, 2);
    found(&kit("zed"), |m| matches!(m, Mechanic::Echo { slot: Slot::W, .. }).then_some(()));
    let shots = found(&kit("jhin"), |m| match m {
        Mechanic::Magazine { shots, .. } => Some(*shots),
        _ => None,
    });
    assert_eq!(shots, 4);
    found(&kit("blitzcrank"), |m| matches!(m, Mechanic::WhileReady { slot: Slot::R, .. }).then_some(()));
    found(&kit("swain"), |m| matches!(m, Mechanic::Counter { .. }).then_some(()));
    let bleed = found(&kit("darius"), |m| match m {
        Mechanic::Stored { max, at_max, .. } => Some((*max, at_max.len())),
        _ => None,
    });
    assert_eq!(bleed, (Some(5), 1));
    found(&kit("riven"), |m| matches!(m, Mechanic::AfterCast { .. }).then_some(()));
}
