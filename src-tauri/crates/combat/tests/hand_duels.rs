//! Simple duels checked against sums done by hand.
//!
//! Both fighters can hit from where they start (range 1000), so there is no approach, and the
//! fight is one nobody leaves. The loser dies at `T = health / damage per second`: it lost its bar
//! and a death, and the winner the part `q` of its own that the loser took off by then, with the
//! chance `q^4` of having died to it. A fighter deals all its damage until the moment it dies, as
//! in the game, and that moment is found inside the step: the sums come out exact.

mod common;

use combat::{Bonus, DamageType, Effect, Fighter, Formula};
use common::dummy::{near, versus};
use common::{bolt, melee, ranged};

const EXACT: f64 = 1.0e-6;

/// 100 attack damage once a second.
fn shooter(health: f64) -> Fighter {
    ranged(health, 100.0, 1.0, 1000.0)
}

/// The margin of a duel whose winner lost this part of its bar, at 10 s a bar.
fn won(part: f64) -> f64 {
    10.0 * (2.0 - part - part.powi(4))
}

/// `lead` is how much longer than them I would last at the pace of the fight.
fn expect(mine: Fighter, theirs: Fighter, lead: f64, margin: f64) {
    let found = versus(&mine, &theirs);
    near(found.time_to_die - found.time_to_kill, lead, EXACT);
    near(found.margin, margin, EXACT);
}

#[test]
fn equals_end_even() {
    expect(shooter(1500.0), shooter(1500.0), 0.0, 0.0);
}

#[test]
fn more_health_wins_by_what_is_left_of_it() {
    // They die at 1000 / 100 = 10 s, with 1000 of my 1500 gone; I had 15 s of life in me.
    let margin = won(2.0 / 3.0);
    expect(shooter(1500.0), shooter(1000.0), 15.0 - 10.0, margin);
}

#[test]
fn armor_divides_attack_damage() {
    // 100 armor halves my damage: I would need 20 s, they need 10 s.
    let mut armored = shooter(1000.0);
    armored.stats.armor = 100.0;
    // Their 1000 health against my 50 per second is 20 s; I die at 10 s, half of them left.
    expect(shooter(1000.0), armored, -(20.0 - 10.0), -won(0.5));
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
    expect(mine, armored, 0.0, 0.0);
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
    expect(mine, resistant, 15.0 - 10.0, won(2.0 / 3.0));
}

#[test]
fn criticals_count_at_their_average() {
    // Half the attacks deal double: 150 per second kills 1000 in 6.67 s.
    let mut mine = shooter(1000.0);
    mine.stats.crit_chance = 0.5;
    mine.stats.crit_damage = 2.0;
    let kill = 1000.0 / 150.0;
    expect(mine, shooter(1000.0), 10.0 - kill, won(kill / 10.0));
}

#[test]
fn haste_shortens_the_wait_between_casts() {
    // 200 true damage, 5 s of cooldown, 100 haste: 2.5 s. One cast at once, then 80 per second:
    // their 1000 health lasts (1000 - 200) / 80 = 10 s.
    let mut mine = melee(2000.0, 0.0, 0.0);
    mine.stats.attack_range = 1000.0;
    mine.stats.ability_haste = 100.0;
    mine.abilities = vec![bolt(DamageType::True, 200.0, 5.0, 1000.0)];
    expect(mine, shooter(1000.0), 20.0 - 10.0, won(0.5));
}

#[test]
fn stacks_that_give_damage_ramp_up() {
    // A stack a second, up to 10, each worth 10 attack damage: 100 + 10 t per second for 10 s.
    // Damage by T is 100 T + 5 T^2 = 1500 at T = 10 s, when their 1500 health is gone.
    let mut mine = shooter(2000.0);
    mine.effects = vec![Effect::Stacking {
        per_attack: 0.0,
        per_cast: 0.0,
        per_second: 1.0,
        max: 10.0,
        each: Bonus {
            attack_damage: 10.0,
            ..Bonus::default()
        },
    }];
    expect(mine, shooter(1500.0), 20.0 - 10.0, won(0.5));
}

#[test]
fn the_longer_range_shoots_first() {
    // 900 apart, both move 340. I hit from about 600 (0.44 s in) and stop closing at 540; then
    // I back off at 55 % while they advance, closing 153 per second, and they hit from about 175
    // (2.9 s in). My head start is some 2.5 s of damage, which they never get back: of the 10 s
    // it takes me to kill them, they hit me for 7.5.
    let mine = ranged(1000.0, 100.0, 1.0, 550.0);
    let theirs = melee(1000.0, 100.0, 1.0);
    let found = versus(&mine, &theirs);
    near(found.mine[0].damage_absorbed, 750.0, 50.0);
    near(found.margin, won(0.75), 1.5);
}
