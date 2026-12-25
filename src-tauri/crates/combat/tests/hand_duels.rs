//! Simple duels checked against sums done by hand.
//!
//! Both fighters can hit from where they start (range 1000), so there is no approach. With the
//! loser dying at `T = health / damage per second`, the margin is how long the winner would still
//! last: `winner health / loser dps - 0.967 T`. The 0.967 is the dying band: over its last 5 % of
//! health the loser fades out, which spares the winner a third of 0.05 T.

mod common;

use combat::{Bonus, DamageType, Effect, Fighter, Formula, Scene};
use common::{bolt, margin, melee, ranged};

const SPARED: f64 = 0.967;
/// One step of the grid around ten seconds in.
const STEP: f64 = 0.5;

/// 100 attack damage once a second.
fn shooter(health: f64) -> Fighter {
    ranged(health, 100.0, 1.0, 1000.0)
}

fn expect(mine: Fighter, theirs: Fighter, by_hand: f64, tolerance: f64) {
    let found = margin(Scene::TeamFight, &[mine], &[theirs]);
    assert!(
        (found - by_hand).abs() <= tolerance,
        "by hand {by_hand:.2}, simulated {found:.2}"
    );
}

#[test]
fn equals_end_even() {
    expect(shooter(1500.0), shooter(1500.0), 0.0, 1e-9);
}

#[test]
fn more_health_wins_by_the_time_it_buys() {
    // They die at 1000 / 100 = 10 s; I still had 1500 / 100 = 15 s of life in me.
    expect(shooter(1500.0), shooter(1000.0), 15.0 - SPARED * 10.0, STEP);
}

#[test]
fn armor_divides_attack_damage() {
    // 100 armor halves my damage: I would need 20 s, they need 10 s.
    let mut armored = shooter(1000.0);
    armored.stats.armor = 100.0;
    // Their 1000 health against my 50 per second is 20 s; I die at 10 s.
    expect(shooter(1000.0), armored, -(20.0 - SPARED * 10.0), STEP);
}

#[test]
fn percent_penetration_then_lethality() {
    // 100 armor, 30 % penetration leaves 70, 20 lethality leaves 50: 100 / 150 of my damage.
    // 66.7 per second kills their 1000 in 15 s, as their 100 per second kills my 1500.
    let mut mine = shooter(1500.0);
    mine.stats.armor_pen = 0.3;
    mine.stats.lethality = 20.0;
    let mut armored = shooter(1000.0);
    armored.stats.armor = 100.0;
    expect(mine, armored, 0.0, STEP);
}

#[test]
fn magic_resist_divides_magic_damage() {
    // My attacks deal 150 magic on hit against 50 magic resist: 150 * 100 / 150 = 100 per second.
    let mut mine = ranged(1500.0, 0.0, 1.0, 1000.0);
    mine.effects = vec![Effect::OnHit {
        kind: DamageType::Magic,
        damage: Formula::flat(150.0),
    }];
    let mut resistant = shooter(1000.0);
    resistant.stats.magic_resist = 50.0;
    expect(mine, resistant, 15.0 - SPARED * 10.0, STEP);
}

#[test]
fn criticals_count_at_their_average() {
    // Half the attacks deal double: 150 per second kills 1000 in 6.67 s.
    let mut mine = shooter(1000.0);
    mine.stats.crit_chance = 0.5;
    mine.stats.crit_damage = 2.0;
    expect(mine, shooter(1000.0), 10.0 - SPARED * 1000.0 / 150.0, STEP);
}

#[test]
fn haste_shortens_the_wait_between_casts() {
    // 200 true damage, 5 s of cooldown, 100 haste: 2.5 s. One cast at once, then 80 per second:
    // their 1000 health lasts (1000 - 200) / 80 = 10 s.
    let mut mine = melee(2000.0, 0.0, 0.0);
    mine.stats.attack_range = 1000.0;
    mine.stats.ability_haste = 100.0;
    mine.abilities = vec![bolt(DamageType::True, 200.0, 5.0, 1000.0)];
    expect(mine, shooter(1000.0), 20.0 - SPARED * 10.0, STEP);
}

#[test]
fn stacks_that_give_damage_ramp_up() {
    // A stack a second, up to 10, each worth 10 attack damage: 100 + 10 t per second for 10 s.
    // Damage by T is 100 T + 5 T^2 = 1500 at T = 10 s, when their 1500 health is gone.
    let mut mine = shooter(2000.0);
    mine.effects = vec![Effect::Stacking {
        per_attack: 0.0,
        per_second: 1.0,
        max: 10.0,
        each: Bonus {
            attack_damage: 10.0,
            ..Bonus::default()
        },
    }];
    expect(mine, shooter(1500.0), 20.0 - SPARED * 10.0, STEP);
}

#[test]
fn the_longer_range_shoots_first() {
    // 900 apart, both move 340. I hit from about 600 (0.44 s in) and stop closing at 540; then
    // I back off at 55 % while they advance, closing 153 per second, and they hit from about 175
    // (2.9 s in). My head start is some 2.5 s of damage, which they never get back.
    let mine = ranged(1000.0, 100.0, 1.0, 550.0);
    let theirs = melee(1000.0, 100.0, 1.0);
    let head_start = 2.5;
    expect(mine, theirs, 10.0 - SPARED * (10.0 - head_start), STEP);
}
