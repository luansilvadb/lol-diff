//! Simple duels checked against sums done by hand.
//!
//! Both fighters can hit from where they start (range 1000), so there is no approach, and the
//! fight is one nobody leaves. The loser's bar runs out at `T = health / damage per second`, and
//! the winner has lost the part `q` of its own by then. On the way there each is dead in some of the
//! fights this one is the average of, and only costs anything where the other is still up to do it.
//! `won` adds that up a sliver of the fight at a time; the simulator does it a step at a time.

mod common;

use combat::{Bonus, DamageType, Effect, Fighter, Formula};
use common::by_hand::between;
use common::dummy::{dealt, gunner, near, versus};
use common::{melee, ranged};

const EXACT: f64 = 1.0e-6;

/// What adding the cost up by whole steps may add to or take from a margin.
const STEPS: f64 = 0.1;

/// 100 attack damage once a second.
fn shooter(health: f64) -> Fighter {
    ranged(health, 100.0, 1.0, 1000.0)
}

/// The margin of a duel at a steady pace whose winner lost this part of its bar.
fn won(part: f64) -> f64 {
    between(|t| part * t, |t| t)
}

/// `lead` is how much longer than them I would last at the pace of the fight.
fn expect(mine: Fighter, theirs: Fighter, lead: f64, margin: f64) {
    let found = versus(&mine, &theirs);
    near(found.time_to_die - found.time_to_kill, lead, EXACT);
    near(found.margin, margin, STEPS);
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
    // 5 s of cooldown and 100 haste: one cast at once and one every 2.5 s after, 12 in 30 s. The next
    // comes as the fight stops, and a little of it is out by then.
    let mut mine = gunner(5.0);
    mine.stats.ability_haste = 100.0;
    near(dealt(&mine), 3000.0 + 12.0 * 100.0, 22.0);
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
    let ramp = |t: f64| (100.0 * 10.0 * t + 5.0 * 100.0 * t * t) / 1500.0;
    let found = versus(&mine, &shooter(1500.0));
    // They fall inside a step, over which the pace of the damage counts as even.
    near(found.time_to_die - found.time_to_kill, 20.0 - 10.0, 0.01);
    near(found.margin, between(|t| 0.5 * t, ramp), STEPS);
}

#[test]
fn the_longer_range_shoots_first() {
    // 900 apart, both move 340. I hit from about 600 (0.44 s in) and stop closing at 540; then
    // I back off at 55 % while they advance, closing 153 per second, and they hit from about 175
    // (2.9 s in). My head start is some 2.5 s of damage, which they never get back: of the 10 s
    // it takes me to kill them, they hit me for 7.5, while still alive in 0.70 of the fights.
    let mine = ranged(1000.0, 100.0, 1.0, 550.0);
    let theirs = melee(1000.0, 100.0, 1.0);
    let found = versus(&mine, &theirs);
    near(found.mine[0].damage_absorbed, 0.70 * 750.0, 50.0);
    let late = |t: f64| (t - 0.25).max(0.0);
    near(found.margin, between(late, |t| t), 1.5);
}
