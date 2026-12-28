//! Acting after death, and a second life the enemy can still take.

use combat::{DamageType, Effect, Fighter, Outcome, Rule, Shape};
use crate::common::dummy::{all_of, flat, versus, with};
use crate::common::{body, bolt, melee};

/// Falls in a few seconds, to whom it can hardly take down.
fn frail() -> Fighter {
    let mut fighter = body(400.0);
    fighter.stats.attack_range = 550.0;
    fighter.abilities = vec![bolt(DamageType::Magic, 100.0, 1.0, 900.0)];
    fighter
}

fn killer() -> Fighter {
    let mut fighter = melee(20_000.0, 100.0, 1.5);
    fighter.stats.attack_range = 900.0;
    fighter
}

fn against_the_killer(mine: Fighter) -> Outcome {
    versus(&mine, &killer())
}

fn past(casts: bool, attacks: bool, hits: f64) -> Effect {
    Effect::Rule(Rule::PastDeath {
        seconds: 5.0,
        casts,
        attacks,
        hits: if hits > 0.0 { flat(hits) } else { Vec::new() },
        attack_speed: None,
    })
}

fn dealt(mine: Fighter) -> f64 {
    against_the_killer(mine).mine[0].damage_dealt
}

#[test]
fn whoever_casts_past_death_goes_on_and_still_died() {
    let alive = against_the_killer(frail());
    let ghost = against_the_killer(with(frail(), past(true, false, 0.0)));
    let more = ghost.mine[0].damage_dealt - alive.mine[0].damage_dealt;
    // About five seconds of a bolt a second.
    assert!(more > 300.0, "only {more:.0} more");
    assert!(ghost.mine[0].deaths >= alive.mine[0].deaths - 0.05);
}

#[test]
fn it_keeps_only_what_it_says() {
    // It has bolts and no attacks: attacking past death gives it nothing.
    let none = dealt(with(frail(), past(false, true, 0.0))) - dealt(frail());
    assert!(none.abs() < 60.0, "{none:.0} from attacks it does not have");
    let mut fists = frail();
    fists.abilities.clear();
    fists.stats.base_attack_damage = 60.0;
    fists.stats.attack_speed = 1.0;
    let more = dealt(with(fists.clone(), past(false, true, 40.0))) - dealt(fists);
    assert!(more > 250.0, "only {more:.0} more");
}

#[test]
fn a_pace_fixed_past_death_takes_the_place_of_its_own() {
    let mut fists = frail();
    fists.abilities.clear();
    fists.stats.base_attack_damage = 60.0;
    fists.stats.attack_speed = 0.5;
    let fixed = |attack_speed| {
        let past = Rule::PastDeath { seconds: 5.0, casts: false, attacks: true, hits: flat(40.0), attack_speed };
        dealt(with(fists.clone(), Effect::Rule(past)))
    };
    // Five seconds at 1.75 a second are some nine attacks, against two or three at its own pace.
    let more = fixed(Some(1.75)) - fixed(None);
    assert!(more > 250.0, "only {more:.0} more");
}

#[test]
fn what_does_neither_goes_off_once_at_the_end() {
    let more = dealt(with(frail(), past(false, false, 700.0))) - dealt(frail());
    assert!((350.0..800.0).contains(&more), "{more:.0} from the blast");
}

#[test]
fn an_enemy_takes_the_egg_it_can_reach() {
    let life = |exposed: bool| {
        let (health_share, delay, cooldown) = (1.0, 6.0, 0.0);
        let effect = if exposed {
            Effect::Rule(Rule::Hatch {
                health_share,
                delay,
                cooldown,
            })
        } else {
            Effect::Revive {
                health_share,
                delay,
                cooldown,
            }
        };
        against_the_killer(with(frail(), effect)).time_to_die
    };
    let plain = against_the_killer(frail()).time_to_die;
    // Out of reach, its six seconds are all there; as an egg it is taken down in less than that.
    assert!(life(true) > plain, "{} {plain}", life(true));
    assert!(
        life(true) + 3.0 < life(false),
        "{} {}",
        life(true),
        life(false)
    );
}

/// Falls soon to the first of three; the others only stand there to be reached.
fn three() -> [Fighter; 3] {
    [killer(), body(1.0e6), body(1.0e6)]
}

#[test]
fn a_global_ultimate_cast_past_death_reaches_everyone_and_costs_nothing() {
    let reached = |shape, goes_on: bool| {
        let mut mine = frail();
        mine.abilities = vec![bolt(DamageType::Magic, 100.0, 100.0, 20_000.0)];
        mine.abilities[0].shape = shape;
        mine.abilities[0].mana_cost = 100.0;
        mine.current_mana = Some(0.0);
        if goes_on {
            mine.effects.push(past(true, false, 0.0));
        }
        all_of(&[mine], &three()).mine[0].damage_dealt
    };
    // Alive it cannot pay for it.
    assert!(reached(Shape::Everyone, false) < 1.0);
    let (one, all) = (reached(Shape::Single, true), reached(Shape::Everyone, true));
    assert!((one - 100.0).abs() < 5.0, "{one:.0}");
    assert!((all - 300.0).abs() < 15.0, "{all:.0}");
}

#[test]
fn what_goes_off_at_the_end_reaches_each_enemy_once() {
    let mut mine = with(frail(), past(false, false, 200.0));
    mine.abilities.clear();
    let outcome = all_of(&[mine], &three());
    let taken: Vec<f64> = outcome.theirs.iter().map(|enemy| enemy.damage_absorbed).collect();
    // More than the one that killed, none of them twice, and seldom all: two at the most.
    assert!(taken.iter().all(|taken| (1.0..202.0).contains(taken)), "{taken:?}");
    assert!(taken.iter().sum::<f64>() < 402.0, "{taken:?}");
}
