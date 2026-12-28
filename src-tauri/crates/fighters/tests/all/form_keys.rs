//! What the keys of a second form give only on a condition, as a fighter casts them.

use combat::{Ability, Delivery, Fighter};
use fighters::prepare;
use gamedata::kit::Slot;

use super::common::{at_11, cast, close, flat, plain, read_kits, sheets};

/// Share of the fights in which a key has landed on the same enemy just before.
const COMBO: f64 = 0.6;

/// Both keys of a slot that a champion goes back and forth between, the first form's first.
fn both(champion: &str, slot: Slot) -> (Fighter, Vec<Ability>) {
    let (made, from) = prepare(sheets(), &at_11(champion)).expect("a sheet").explained(&[]);
    let wanted = format!("{slot:?}");
    let keys = from.abilities.iter().zip(&made.abilities).filter(|(name, _)| **name == wanted);
    let keys: Vec<Ability> = keys.map(|(_, ability)| ability.clone()).collect();
    assert_eq!(keys.len(), 2, "{champion} has both forms of {wanted}");
    (made, keys)
}

#[test]
fn the_bite_of_elise_is_stronger_after_she_comes_down_on_an_enemy() {
    let (_, keys) = both("Elise", Slot::E);
    let kit = read_kits().1.remove("elise").expect("a sheet of Elise");
    let spider = kit.abilities.iter().find(|a| a.form.as_deref() == Some("SpiderE")).expect("the spider E");
    let more = spider.hits.iter().find(|hit| hit.source == "PBonusIncrease").expect("the stronger bite");
    // Whole: the key that gives it is the one that brings her down.
    close(flat(&keys[1]), plain(more, 3));
    // For the 5 s of the text, not for good.
    assert!(keys[1].packets.iter().any(|packet| packet.delivery == Delivery::OnAttacks { seconds: 5.0 }));
}

#[test]
fn the_cougar_bites_a_hunted_enemy_harder() {
    let (made, keys) = both("Nidalee", Slot::Q);
    let bites: Vec<f64> = keys[1]
        .packets
        .iter()
        .map(|packet| Ability { packets: vec![packet.clone()], ..Ability::default() })
        .map(|alone| cast(&made, &alone)[1])
        .filter(|dealt| *dealt > 0.0)
        .collect();
    assert_eq!(bites.len(), 2, "{bites:?}");
    // 30% more of the same bite on those the spear or the trap landed on. The bite takes the place
    // of an attack, so its own part is one attack short of it.
    let attack = made.stats.base_attack_damage + made.stats.bonus_attack_damage;
    close(bites[1], 0.3 * COMBO * (bites[0] + attack));
}
