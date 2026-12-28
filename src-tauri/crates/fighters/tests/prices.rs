//! What abilities are paid with: a reserve of energy, or the champion's own health.

mod common;

use combat::{Ability, Aim, DamageType, Delivery, Fighter, Packet, PacketEffect};
use common::{at_11, close, fighter, triggered};
use fighters::Person;

const Q: usize = 0;
const W: usize = 1;
const E: usize = 2;
const R: usize = 3;

#[test]
fn energy_is_a_reserve_of_its_own() {
    // Reserve, and the costs at rank 5 of the Q, 1 of the W and 3 of the E.
    let champions = [
        ("Akali", 200.0, [70.0, 0.0, 30.0]),
        ("Kennen", 200.0, [40.0, 40.0, 80.0]),
        ("LeeSin", 200.0, [50.0, 50.0, 50.0]),
        ("Shen", 400.0, [100.0, 40.0, 150.0]),
        ("Zed", 200.0, [55.0, 40.0, 40.0]),
    ];
    for (champion, reserve, costs) in champions {
        // Mana of an item is no energy, and what reads mana finds none.
        for items in [&[][..], &["Seraph's Embrace", "Rod of Ages"]] {
            let made = fighter(&at_11(champion), items);
            assert_eq!((made.stats.mana, made.stats.mana_per_5), (reserve, 50.0), "{champion} {items:?}");
            for (key, cost) in costs.into_iter().enumerate() {
                assert_eq!(made.abilities[key].mana_cost, cost, "{champion} {key}");
            }
        }
    }
    for champion in ["Garen", "Katarina", "Riven", "Tryndamere"] {
        let made = fighter(&at_11(champion), &[]);
        assert_eq!(made.stats.mana, 0.0, "{champion}");
        assert!(made.abilities.iter().all(|key| key.mana_cost == 0.0), "{champion}");
    }
}

#[test]
fn a_rune_gives_back_what_the_champion_uses() {
    // Presence of Mind: 6 energy, or 20 mana at 11 in melee; the other of the two is not given.
    let mana = |champion: &str, runes: Vec<u32>| {
        let made = fighter(&Person { runes, ..at_11(champion) }, &[]);
        let packets = triggered(&made).flat_map(|(_, _, does)| does.packets.clone());
        let mana = packets.filter(|packet| packet.effect == PacketEffect::Mana);
        mana.map(|packet| packet.amount.flat).collect::<Vec<f64>>()
    };
    // What the champion's own kit gives back is there without the rune too.
    let given = |champion: &str| {
        let own = mana(champion, Vec::new());
        mana(champion, vec![8009]).into_iter().filter(|given| !own.contains(given)).fold(0.0, f64::max)
    };
    assert_eq!(given("LeeSin"), 6.0);
    assert!(given("Hecarim") > 6.0);
    assert_eq!(given("Garen"), 0.0);
}

/// What is left of the health in the middle of a fight, where `fighters::worth` reads amounts.
const LEFT: f64 = 0.6;

/// The health one use of a key takes from a champion halfway through a fight.
fn paid(made: &Fighter, key: &Ability) -> f64 {
    let price = |packet: &&Packet| packet.aim == Aim::Caster && packet.effect == PacketEffect::Damage(DamageType::True);
    let paid = key.packets.iter().filter(price);
    paid.map(|packet| fighters::worth(&packet.amount, &made.stats, &made.stats)).sum()
}

#[test]
fn some_keys_are_paid_with_health() {
    let costs = |champion: &str| {
        let made = fighter(&at_11(champion), &[]);
        let keys = [Q, W, E, R].map(|key| paid(&made, &made.abilities[key]));
        (made.stats, keys)
    };
    let check = |champion: &str, wanted: &dyn Fn(&combat::Stats) -> [f64; 4]| {
        let (stats, keys) = costs(champion);
        keys.into_iter().zip(wanted(&stats)).for_each(|(found, wanted)| close(found, wanted));
    };
    // Shares of current health, and of the most of it for the Tides of Blood.
    check("Vladimir", &|s| [0.0, 0.15 * LEFT * s.health, 0.08 * s.health, 0.0]);
    check("Briar", &|s| [0.05 * LEFT * s.health; 4]);
    check("Zac", &|s| [0.08 * LEFT * s.health, 0.04 * LEFT * s.health, 0.04 * LEFT * s.health, 0.0]);
    check("DrMundo", &|s| [90.0, 0.08 * LEFT * s.health, 40.0, 0.0]);
    check("Olaf", &|s| [0.0, 0.0, 64.0 + 0.2 * (s.base_attack_damage + s.bonus_attack_damage), 0.0]);
    // 2% a second for five.
    check("Locke", &|s| [0.0, 0.1 * LEFT * s.health, 0.0, 0.0]);
    check("Garen", &|_| [0.0; 4]);
    check("Mordekaiser", &|_| [0.0; 4]);
}

#[test]
fn a_cost_that_goes_on_is_paid_as_it_does() {
    let locke = fighter(&at_11("Locke"), &[]);
    let over = locke.abilities[W].packets.iter().find(|packet| packet.effect == PacketEffect::Damage(DamageType::True));
    assert_eq!(over.map(|packet| packet.delivery), Some(Delivery::OverTime { seconds: 5.0 }));
    assert_eq!(locke.abilities[W].mana_cost, 60.0);
}

#[test]
fn the_part_of_a_cost_another_key_spares_is_not_paid() {
    // A tenth of her health, less 80% of it for 2.5 of the seconds her Q takes to come back.
    let soraka = fighter(&Person { alone: false, ..at_11("Soraka") }, &[]);
    let whole = 0.1 * soraka.stats.health;
    close(paid(&soraka, &soraka.abilities[W]), whole * (1.0 - 0.8 * 2.5 / soraka.abilities[Q].cooldown));
}
