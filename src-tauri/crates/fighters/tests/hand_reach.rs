//! When a key lands, how far each part of it reaches and what moves a champion along with something
//! else, worked out by hand.

mod common;

use combat::{Ability, BoostStat, Effect, Event, Fighter, PacketEffect};
use common::{at_11, cast, close, fighter, later, on, person};
use fighters::Person;

const Q: usize = 0;
const W: usize = 1;
const E: usize = 2;
const R: usize = 3;

fn triggered(made: &Fighter) -> impl Iterator<Item = (&Event, &Ability)> {
    made.effects.iter().filter_map(|effect| match effect {
        Effect::Triggered { on, does, .. } => Some((on, &**does)),
        _ => None,
    })
}

fn heals(ability: &Ability) -> bool {
    ability.packets.iter().any(|packet| packet.effect == PacketEffect::Heal)
}

#[test]
fn what_takes_its_time_lands_later() {
    let lands = |champion: &str, key: usize| fighter(&at_11(champion), &[]).abilities[key].lands_after;
    for (champion, key, seconds) in [
        ("Volibear", E, 2.0),
        ("Leona", R, 0.63),
        ("Chogath", Q, 0.625),
        ("Karthus", Q, 0.5),
        ("Xerath", W, 0.5),
        ("Veigar", W, 1.2),
    ] {
        close(lands(champion, key), seconds);
    }
    // A missile is timed by its speed, and what strikes at once by nothing.
    for (champion, key) in [("Ezreal", Q), ("Lux", Q), ("Annie", Q), ("Garen", E)] {
        assert_eq!(lands(champion, key), 0.0, "{champion}");
    }
}

#[test]
fn what_sticks_goes_off_when_its_time_comes() {
    for (champion, key, seconds) in [("Fizz", R, 2.0), ("Zilean", Q, 3.0), ("Vladimir", R, 4.0)] {
        let made = fighter(&at_11(champion), &[]);
        assert_eq!(later(&made, key), [seconds], "{champion}");
        // The key itself does none of it.
        assert_eq!(cast(&made, &made.abilities[key]), [0.0; 3], "{champion}");
    }
}

#[test]
fn a_hop_with_each_attack_is_ground_covered_between_them() {
    // 240 units without boots, up to 300 with the 65 of the best ones: two attacks a second would
    // cover it twice. What the simulator walks while attacking is 55% of the speed.
    for (items, distance) in [(&[][..], 240.0), (&["Berserker's Greaves"], 240.0 + 60.0 * 45.0 / 65.0)] {
        let kalista = fighter(&at_11("Kalista"), items);
        let hop = triggered(&kalista).find_map(|(when, does)| match when {
            Event::Counted(counted) if counted.attacks => does
                .packets
                .iter()
                .find(|packet| matches!(packet.effect, PacketEffect::Boost { stat: BoostStat::FlatMoveSpeed, .. })),
            _ => None,
        });
        let more = on(&kalista, &hop.expect("she hops").amount);
        let speed = (kalista.stats.move_speed + more) * 0.55;
        assert!((speed / (distance * kalista.stats.attack_speed) - 1.0).abs() < 0.02, "{speed:.0} with {items:?}");
    }
}

#[test]
fn a_dash_with_each_key_comes_with_all_of_them() {
    let ambessa = fighter(&at_11("Ambessa"), &[]);
    let dash = triggered(&ambessa).find(|(_, does)| does.dash > 0.0).expect("she dashes");
    assert_eq!((dash.0, dash.1.dash), (&Event::Cast(0b1111), 350.0));
}

#[test]
fn a_heal_with_the_fury_of_a_fight_is_not_one_with_a_full_bar() {
    // Bloodlust at rank 5: 70, and 2.3 for each point of fury up to 100.
    let tryndamere = fighter(&at_11("Tryndamere"), &[]);
    let heals = tryndamere.abilities[Q].packets.iter().filter(|packet| packet.effect == PacketEffect::Heal);
    let healed: f64 = heals.map(|packet| on(&tryndamere, &packet.amount)).sum();
    assert!(healed > 70.0 + 2.3 * 7.0 && healed < 70.0 + 2.3 * 100.0, "{healed}");
}

#[test]
fn a_friend_healed_by_attacks_is_healed_in_the_fight() {
    let yuumi = fighter(&Person { alone: false, ..at_11("Yuumi") }, &[]);
    assert!(triggered(&yuumi).any(|(when, does)| *when == Event::Every && heals(does)));
    let alone = fighter(&at_11("Yuumi"), &[]);
    assert!(!triggered(&alone).any(|(when, does)| *when == Event::Every && heals(does)));
}

#[test]
fn an_ultimate_grows_with_what_was_gathered_for_it() {
    // Locke kills under 10% and a little more for each one sealed before; at level 6 there are none.
    let below = |level: u8| {
        let locke = fighter(&Person { ranks: Some([5, 1, 3, 2]), ..person("Locke", level) }, &[]);
        locke.effects.iter().find_map(|effect| match effect {
            Effect::Execute { below, .. } => Some(*below),
            _ => None,
        })
    };
    let (early, late) = (below(6).expect("an execution"), below(18).expect("an execution"));
    assert!(early < late && late < 0.3, "{early} and {late}");
    // Cannon Barrage at rank 2: twelve waves of 70, half as many again once Fire at Will is bought.
    // Whoever is under it walks out: across its 1050 at 380 a second, slowed by 30%, is 3.95 of its
    // eight seconds.
    let under = 3.95 / 8.0;
    let waves = |minute: f64| {
        let made = fighter(&Person { minute, ..at_11("Gangplank") }, &[]);
        cast(&made, &made.abilities[R])[1]
    };
    close(waves(9.0), 12.0 * 70.0 * under);
    close(waves(17.6), 18.0 * 70.0 * under);
    // Each upgrade is bought once, which the check of the sheets has to count by.
    let (_, kits) = common::read_kits();
    let odd = kits["gangplank"].review.iter().find(|line| line.contains("implausible"));
    assert_eq!(odd, None);
}

#[test]
fn an_aura_reaches_less_far_than_the_heal_of_its_key() {
    let sona = fighter(&Person { alone: false, ..at_11("Sona") }, &[]);
    let shields = |ability: &Ability| ability.packets.iter().any(|p| matches!(p.effect, PacketEffect::Shield { .. }));
    // The heal finds an ally 1000 away; the shield is for who stands within 400 of her.
    assert!(heals(&sona.abilities[W]) && !shields(&sona.abilities[W]));
    assert_eq!(sona.abilities[W].range, 1000.0);
    let aura = triggered(&sona).find(|(_, does)| shields(does)).expect("the aura shields");
    assert_eq!(*aura.0, Event::Cast(1 << W));
    assert_eq!((aura.1.range, aura.1.width), (0.0, 400.0));
}
