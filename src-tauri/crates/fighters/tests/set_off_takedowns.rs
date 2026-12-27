//! What a takedown sets off: each rule on the champions that showed it, by hand from the words of the
//! game.

mod common;

use combat::{Ability, BoostStat, Event, Fighter, PacketEffect};
use common::{at_11, close, fighter, given_back, on, raised, triggered};

const W: usize = 1;
const R: usize = 3;

#[test]
fn a_takedown_gives_katarina_fifteen_seconds_of_every_key_back() {
    let made = fighter(&at_11("Katarina"), &[]);
    assert_eq!(given_back(&made, |on| *on == Event::Takedown), [(0b1111, false, 15.0)]);
}

#[test]
fn a_takedown_nearby_fills_the_count_of_alistar() {
    let made = fighter(&at_11("Alistar"), &[]);
    let heals = |does: &Ability| does.packets.iter().any(|packet| packet.effect == PacketEffect::Heal);
    assert!(triggered(&made).any(|(on, _, does)| *on == Event::Takedown && heals(does)));
}

#[test]
fn a_takedown_excites_jinx_and_avenges_varus() {
    let jinx = fighter(&at_11("Jinx"), &[]);
    assert_eq!(raised(&jinx, BoostStat::MoveSpeed).map(|(on, ..)| on), Some(Event::Takedown));
    let speed = |made: &Fighter| {
        let given = triggered(made).filter(|(on, ..)| **on == Event::Takedown);
        let packets = given.flat_map(|(_, _, does)| &does.packets);
        packets
            .filter_map(|packet| match packet.effect {
                PacketEffect::Boost { stat: BoostStat::AttackSpeed, seconds } => {
                    Some((on(made, &packet.amount), seconds))
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(speed(&jinx), [(0.25, 6.0)]);
    // For a champion, not the 15% of a minion: 30%, for 9 seconds at level 11.
    assert_eq!(speed(&fighter(&at_11("Varus"), &[])), [(0.3, 9.0)]);
}

#[test]
fn a_key_that_comes_back_for_a_takedown_does_so_as_often_as_it_makes_it() {
    let back = |name: &str| given_back(&fighter(&at_11(name), &[]), |on| *on == Event::Takedown);
    // Darius has to finish them with it; Naafiri only has to be there.
    assert!(back("Darius").contains(&(1 << R, true, 0.5)));
    assert!(back("Darius").contains(&(1 << W, true, 0.25)));
    assert!(back("Naafiri").contains(&(1 << R, true, 1.0)));
}

/// Seconds of the first bonus of that stat a key gives.
fn lasts(key: &Ability, wanted: BoostStat) -> f64 {
    let found = key.packets.iter().find_map(|packet| match packet.effect {
        PacketEffect::Boost { stat, seconds } if stat == wanted => Some(seconds),
        _ => None,
    });
    found.expect("the key gives it")
}

#[test]
fn a_takedown_while_it_lasts_makes_an_ultimate_longer() {
    // By 5, 7 and 4 seconds, in three uses of every ten.
    for (name, stat, own, more) in [
        ("Aatrox", BoostStat::AttackDamage, 10.0, 5.0),
        ("MasterYi", BoostStat::AttackSpeed, 7.0, 7.0),
        ("Vayne", BoostStat::AttackDamage, 10.0, 4.0),
    ] {
        close(lasts(fighter(&at_11(name), &[]).abilities.last().expect("keys"), stat), own + 0.3 * more);
    }
}
