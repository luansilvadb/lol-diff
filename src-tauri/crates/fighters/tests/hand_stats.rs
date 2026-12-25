//! Attributes and attacks, worked out by hand from the wiki's figures (patch 16.24).

mod common;

use common::{attacking, close, fighter, person, TEN_LEVELS};

#[test]
fn attributes_grow_by_the_games_curve() {
    // Garen: 690 +98, 38 +4.2 armor, 69 +4.5 attack damage; ten levels are worth 8.775 of them.
    let garen = fighter(&person("Garen", 11), &[]);
    close(TEN_LEVELS, 8.775);
    close(garen.stats.health, 690.0 + 98.0 * 8.775);
    close(garen.stats.base_attack_damage, 69.0 + 4.5 * 8.775);
    // 0.625 attacks a second, +3.65% a level, on a ratio of 0.625.
    close(garen.stats.attack_speed, 0.625 * (1.0 + 0.0365 * 8.775));
}

#[test]
fn attack_speed_follows_the_ratio_and_not_the_base() {
    // Diana: base 0.625, ratio 0.694, +2% a level and 15% to 35% of her own (27% or so at 11).
    let bare = fighter(&person("Diana", 11), &[]);
    let held = fighter(&person("Diana", 11), &["Berserker's Greaves"]);
    close(held.stats.attack_speed - bare.stats.attack_speed, 0.694 * 0.30);
}

#[test]
fn a_basic_attack_without_crits() {
    // Jinx: 59 + 3 × 8.775 = 85.3 damage, 0.625 × (1 + 0.01 × 8.775) = 0.68 a second, half of it
    // through 100 armor.
    let jinx = fighter(&person("Jinx", 11), &[]);
    let bare = combat::Fighter { effects: Vec::new(), ..jinx };
    let a_second = (59.0 + 3.0 * 8.775) * 0.625 * (1.0 + 0.01 * 8.775);
    let found = attacking(&bare, 100.0);
    assert!((found / (a_second * 0.5) - 1.0).abs() < 0.03, "found {found:.2}, by hand {:.2}", a_second * 0.5);
}

#[test]
fn a_basic_attack_with_crits_and_infinity_edge() {
    // 75 damage, 25% chance, and criticals deal 200% + 30%.
    let jinx = fighter(&person("Jinx", 11), &["Infinity Edge"]);
    close(jinx.stats.crit_chance, 0.25);
    close(jinx.stats.crit_damage, 2.0 + 0.30);
    let bare = combat::Fighter { effects: Vec::new(), ..jinx };
    let hit = (59.0 + 3.0 * 8.775 + 75.0) * (1.0 + 0.25 * (2.3 - 1.0));
    let a_second = hit * 0.625 * (1.0 + 0.01 * 8.775) * 0.5;
    let found = attacking(&bare, 100.0);
    assert!((found / a_second - 1.0).abs() < 0.03, "found {found:.2}, by hand {a_second:.2}");
}

#[test]
fn rabadon_multiplies_all_the_ability_power() {
    // Luden's Echo gives 100 and Rabadon 130; then 30% more of the whole.
    let lux = fighter(&person("Lux", 11), &["Luden's Echo", "Rabadon's Deathcap"]);
    close(lux.stats.ability_power, (100.0 + 130.0) * 1.30);
}

#[test]
fn muramana_turns_mana_into_attack_damage() {
    // Ezreal has 375 + 70 × 8.775 mana and the item 1000; 2% of the whole is attack damage, on
    // top of the 35 it gives.
    let ezreal = fighter(&person("Ezreal", 11), &["Muramana"]);
    let mana = 375.0 + 70.0 * 8.775 + 1000.0;
    close(ezreal.stats.mana, mana);
    close(ezreal.stats.bonus_attack_damage, 35.0 + 0.02 * mana);
}

#[test]
fn archangels_reads_only_the_bonus_mana_and_rabadon_comes_after() {
    // 70 + 1% of the 600 mana the item brings, plus 130; then 30% more.
    let lux = fighter(&person("Lux", 11), &["Archangel's Staff", "Rabadon's Deathcap"]);
    close(lux.stats.ability_power, (70.0 + 6.0 + 130.0) * 1.30);
}

#[test]
fn percentages_that_pierce_multiply_and_lethality_adds() {
    // Lord Dominik's 35%; two lethality items of 18 each.
    let jinx = fighter(&person("Jinx", 11), &["Lord Dominik's Regards", "Umbral Glaive", "Hubris"]);
    close(jinx.stats.armor_pen, 0.35);
    close(jinx.stats.lethality, 36.0);
}

#[test]
fn yasuo_doubles_his_chance_and_turns_the_excess_into_attack_damage() {
    // Three items of 25% are 150% for him: 100%, and 50 points over at 0.5 damage each.
    let build = ["Infinity Edge", "Lord Dominik's Regards", "Phantom Dancer"];
    let yasuo = fighter(&person("Yasuo", 11), &build);
    close(yasuo.stats.crit_chance, 1.0);
    let from_items = 75.0 + 35.0;
    close(yasuo.stats.bonus_attack_damage, from_items + 50.0 * 0.5);
}

#[test]
fn sterak_gives_half_of_the_base_attack_damage() {
    let garen = fighter(&person("Garen", 11), &["Sterak's Gage"]);
    close(garen.stats.bonus_attack_damage, 0.50 * (69.0 + 4.5 * 8.775));
}
