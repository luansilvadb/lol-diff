//! The principle behind each rule, filter and new condition, with sums done by hand. A gunner does
//! 100 a second with its attacks and one bolt of 100 at once and then every ten seconds.

mod common;

use combat::{Condition, DamageType, Effect, Fighter, Filter, Formula, RampBy, Rule};
use common::body;
use common::dummy::{dealt, dummy, gunner, near, turret, versus, with};

fn ruled(fighter: Fighter, rule: Rule) -> Fighter {
    with(fighter, Effect::Rule(rule))
}

fn gain(base: &Fighter, rule: Rule) -> f64 {
    dealt(&ruled(base.clone(), rule)) - dealt(base)
}

#[test]
fn haste_for_one_ability_shortens_only_it() {
    let base = gunner(10.0);
    let haste = |abilities| Rule::Haste {
        abilities,
        haste: 100.0,
    };
    // Twice as often: three more casts after the first.
    near(gain(&base, haste(0b1)), 300.0, 20.0);
    near(gain(&base, haste(0b10)), 0.0, 1.0e-9);
}

#[test]
fn tempo_follows_bonus_attack_speed_up_to_its_most() {
    let mut base = gunner(10.0);
    base.stats.bonus_attack_speed = 0.5;
    let tempo = |at_most| Rule::Tempo {
        abilities: 0b1,
        per_bonus: 1.0,
        at_most,
    };
    near(gain(&base, tempo(0.5)), 300.0, 20.0);
    // One every 8.3 s instead of every 10: at 0, 8.3, 16.7 and 25.
    near(gain(&base, tempo(0.2)), 100.0, 5.0);
    near(gain(&gunner(10.0), tempo(0.5)), 0.0, 1.0e-9);
}

#[test]
fn empowering_raises_only_the_damage_it_names() {
    // 3000 of physical attacks and 300 of true bolts.
    let base = gunner(10.0);
    let more = |of| gain(&base, Rule::Empower { share: 0.5, of });
    near(more(Filter::Attacks), 1500.0, 20.0);
    near(more(Filter::Physical), 1500.0, 20.0);
    near(more(Filter::Abilities), 150.0, 1.0);
    near(more(Filter::Of(0b1)), 150.0, 1.0);
    near(more(Filter::MagicAndTrue), 150.0, 1.0);
    near(more(Filter::Magic), 0.0, 1.0e-9);
}

#[test]
fn on_hits_apply_again_and_a_flat_block_takes_off_each_attack() {
    let hitting = with(
        turret(),
        Effect::OnHit {
            kind: DamageType::True,
            damage: Formula::flat(50.0),
        },
    );
    near(gain(&hitting, Rule::OnHitAgain { share: 0.5 }), 750.0, 20.0);
    let blocking = |flat, at_most| {
        let rule = Rule::Block {
            flat: Formula::flat(flat),
            at_most,
        };
        versus(&turret(), &ruled(dummy(), rule)).mine[0].damage_dealt
    };
    near(blocking(30.0, 0.5), 2100.0, 20.0);
    // Never more than its share of the hit.
    near(blocking(80.0, 0.5), 1500.0, 20.0);
}

#[test]
fn deferred_damage_arrives_later_and_redirected_damage_on_someone_else() {
    let kill = |victim: Fighter| versus(&turret(), &victim).time_to_kill;
    let defer = Rule::Defer {
        share: 0.5,
        seconds: 5.0,
    };
    let (plain, later) = (kill(body(1000.0)), kill(ruled(body(1000.0), defer)));
    assert!(
        later > plain + 0.5 && later < plain + 5.0,
        "{plain} then {later}"
    );
    // Half of what was aimed at the first goes to the second.
    let protector = ruled(
        body(5000.0),
        Rule::Redirect {
            share: 0.5,
            of: combat::AllyPick::All,
            within: 1.0e4,
        },
    );
    let taken = |second: Fighter| {
        let team = [body(5000.0), second];
        let outcome = common::fight(combat::Scene::TeamFight, &[turret()], &team);
        outcome.theirs[0].damage_absorbed
    };
    let (alone, shielded) = (taken(body(5000.0)), taken(protector));
    near(shielded / alone, 0.5, 0.05);
}

#[test]
fn healing_past_full_health_is_kept_as_a_shield() {
    // A heavy blow comes after ten seconds of regeneration going to waste.
    let late = with(
        turret(),
        Effect::Triggered {
            on: combat::Event::Every,
            when: vec![Condition::AfterSeconds(10.0)],
            does: Box::new(common::dummy::instant_bolt(1500.0, 100.0)),
        },
    );
    let mut victim = body(1000.0);
    victim.stats.health_per_5 = 500.0;
    let mut quiet = late.clone();
    // Enough of a blow to be in a fight from the start, and no more.
    quiet.stats.base_attack_damage = 25.0;
    let survives = |victim: &Fighter| versus(&quiet, victim).time_to_kill;
    let cap = Rule::Overheal {
        cap: Formula::flat(600.0),
    };
    let (without, with) = (survives(&victim), survives(&ruled(victim.clone(), cap)));
    assert!(without < 12.0 && with > 20.0, "{without} then {with}");
}

#[test]
fn the_new_conditions_count_only_while_they_hold() {
    let amplified = |fighter: Fighter, when| {
        let base = dealt(&fighter);
        dealt(&with(fighter, Effect::Amplify { share: 1.0, when })) - base
    };
    // A full-health holder, 5000 units of reach: never low, never close, never impaired.
    near(amplified(turret(), Condition::OwnerBelow(0.5)), 0.0, 1.0);
    near(
        amplified(turret(), Condition::OwnerAbove(0.5)),
        3000.0,
        20.0,
    );
    near(amplified(turret(), Condition::CloserThan(100.0)), 0.0, 1.0);
    near(amplified(turret(), Condition::TargetImpaired), 0.0, 1.0);
    let slowing = with(
        turret(),
        Effect::SlowOnHit {
            share: 0.2,
            seconds: 2.0,
        },
    );
    assert!(amplified(slowing, Condition::TargetImpaired) > 2500.0);
    // Growing from nothing to all over the fight: half of it on average.
    let rising = Condition::Ramp {
        by: RampBy::CombatSeconds,
        from: 0.0,
        to: 30.0,
        least: 0.0,
    };
    near(amplified(turret(), rising), 1500.0, 60.0);
    let wounded = Condition::Ramp {
        by: RampBy::OwnerHealth,
        from: 1.0,
        to: 0.0,
        least: 0.25,
    };
    near(amplified(turret(), wounded), 750.0, 20.0);
}

#[test]
fn a_condition_on_full_stacks_waits_for_them() {
    let stacking = with(
        turret(),
        Effect::Stacking {
            per_attack: 1.0,
            per_cast: 0.0,
            per_second: 0.0,
            max: 10.0,
            each: combat::Bonus::default(),
        },
    );
    let amplify = Effect::Amplify {
        share: 1.0,
        when: Condition::StacksFull,
    };
    // Ten attacks to fill, twenty seconds left to enjoy it.
    near(
        dealt(&with(stacking.clone(), amplify)) - dealt(&stacking),
        2000.0,
        150.0,
    );
}
