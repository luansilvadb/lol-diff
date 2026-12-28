//! Two attacks held in turns: the farther one for whom the first does not reach, the area one for
//! an enemy with company, the first one for the rest. Each by hand on turrets and bodies.

use crate::common::dummy::{all_of, crowd, dummy, flat, near, turret, with};
use combat::{Against, Bonus, Effect, Fighter, SecondAttack, Stacks};

/// Share of the moments an ordinary player has the right one in hand.
const RIGHT: f64 = 0.8;
const SECONDS: f64 = 30.0;

fn second(damage: f64, further: f64, beside: f64) -> SecondAttack {
    SecondAttack { further, hits: flat(damage), beside, right: RIGHT, ..SecondAttack::default() }
}

fn dealt(mine: &Fighter, enemies: usize) -> f64 {
    let team = vec![dummy(); enemies];
    all_of(std::slice::from_ref(mine), &team).mine[0].damage_dealt
}

#[test]
fn the_farther_attack_reaches_whom_the_first_does_not() {
    // Arm's length from a far start: the first one waits for the walk there.
    let mut mine = turret();
    mine.stats.attack_range = 125.0;
    let mut always = second(100.0, 875.0, 0.0);
    always.right = 1.0;
    let both = with(mine.clone(), Effect::SecondAttack(always));
    let walked = SECONDS * 100.0 - dealt(&mine, 1);
    assert!(walked > 150.0, "{walked:.0} lost walking");
    near(dealt(&both, 1), SECONDS * 100.0, 20.0);
}

#[test]
fn on_its_own_an_enemy_gets_the_first_attack() {
    let both = with(turret(), Effect::SecondAttack(second(150.0, 0.0, 1.5)));
    let by_hand = SECONDS * ((1.0 - (1.0 - RIGHT)) * 100.0 + (1.0 - RIGHT) * 150.0);
    near(dealt(&both, 1), by_hand, 5.0);
}

#[test]
fn with_company_the_area_attack_is_taken_up_and_lands_on_both() {
    let both = with(turret(), Effect::SecondAttack(second(150.0, 0.0, 1.5)));
    // One other enemy, there as often as anyone is in an area.
    let company = crowd(3.0);
    let in_hand = RIGHT * company + (1.0 - RIGHT) * (1.0 - company);
    let beside = RIGHT * company * 150.0;
    let by_hand = SECONDS * ((1.0 - in_hand) * 100.0 + in_hand * 150.0 + beside);
    near(dealt(&both, 2), by_hand, 10.0);
}

#[test]
fn the_stacks_of_the_first_attack_count_only_with_it() {
    let mut mine = turret();
    mine.stats.attack_speed_ratio = 1.0;
    let first = Stacks {
        per_attack: 1.0,
        max: 1.0,
        seconds: 100.0,
        each: Bonus { attack_speed: 1.0, ..Bonus::default() },
        ..Stacks::default()
    };
    let mut plain = second(100.0, 0.0, 0.0);
    plain.first = first;
    let alone = with(mine.clone(), Effect::Stacks(first));
    let both = with(mine, Effect::SecondAttack(plain));
    // Twice as fast with the first one once stacked, and not at all with the second.
    let share = dealt(&both, 1) / dealt(&alone, 1);
    near(share, (RIGHT * 2.0 + (1.0 - RIGHT)) / 2.0, 0.02);
}

#[test]
fn with_no_mana_left_the_first_attack_goes_on() {
    let mut mine = turret();
    mine.stats.mana = 100.0;
    // Held all the while, so that the mana is what stops it: ten attacks of it.
    let mut costly = second(200.0, 0.0, 0.0);
    (costly.mana, costly.right) = (10.0, 0.0);
    let both = with(mine, Effect::SecondAttack(costly));
    near(dealt(&both, 1), 10.0 * 200.0 + 20.0 * 100.0, 25.0);
}

#[test]
fn a_cut_on_critical_strikes_takes_from_the_second_attack_too() {
    let mut mine = turret();
    mine.stats.crit_chance = 1.0;
    let mut sharp = second(150.0, 0.0, 1.5);
    sharp.hits[0].crit = true;
    let mine = with(mine, Effect::SecondAttack(sharp));
    let cut = Effect::Reduce { share: 0.3, against: Against::Criticals };
    let against = |foe: &Fighter, enemies| {
        let team = vec![foe.clone(); enemies];
        all_of(std::slice::from_ref(&mine), &team).mine[0].damage_dealt
    };
    let by_hand = SECONDS * (RIGHT * 200.0 + (1.0 - RIGHT) * 300.0);
    near(against(&dummy(), 1), by_hand, 10.0);
    near(against(&with(dummy(), cut.clone()), 1), 0.7 * by_hand, 7.0);
    // Every strike is a critical one, what lands beside the target included.
    near(against(&with(dummy(), cut), 2), 0.7 * against(&dummy(), 2), 1.0);
}
