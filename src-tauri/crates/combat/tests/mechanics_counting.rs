//! Effects that count attacks and casts, checked against sums done by hand. A turret attacks 30
//! times for 100 in a fight, and a gunner with a 5 s cooldown casts 1 + 30 / 5 = 7 times.

mod common;

use combat::{Bonus, Control, ControlKind, Counted, Crowd, Effect, Fighter, Rule, Stacks};
use common::dummy::{dealt, dummy, flat, gunner, near, turret, versus, with};

fn every_third(hits: f64, per_stack: f64, stun: f64) -> Fighter {
    let crowd = Crowd {
        controls: vec![Control {
            kind: ControlKind::Stun,
            seconds: stun,
        }],
        slows: Vec::new(),
    };
    with(
        turret(),
        Effect::EveryNth {
            counted: Counted::ATTACKS,
            every: 3,
            per_target: true,
            hits: flat(hits),
            per_stack: flat(per_stack),
            crowd,
        },
    )
}

#[test]
fn every_third_attack_deals_more_and_holds() {
    // 30 attacks complete 10 cycles.
    near(dealt(&every_third(90.0, 0.0, 0.0)), 3000.0 + 900.0, 1.0e-6);
    // Before the third, the second event of each cycle deals `per_stack` once.
    near(dealt(&every_third(0.0, 30.0, 0.0)), 3000.0 + 300.0, 1.0e-6);
    let outcome = versus(&every_third(0.0, 0.0, 0.5), &dummy());
    near(outcome.mine[0].control_seconds, 10.0 * 0.5, 1.0e-6);
}

#[test]
fn an_attack_after_a_cast_waits_for_its_cooldown() {
    let after = |cooldown| {
        let effect = Effect::AfterCast {
            hits: flat(100.0),
            cooldown,
            crowd: Crowd::default(),
        };
        dealt(&with(gunner(5.0), effect)) - dealt(&gunner(5.0))
    };
    // One for each of the 6 casts; with 10 s of its own cooldown, one at once and one per 10 s.
    near(after(1.0), 600.0, 1.0);
    near(after(10.0), 300.0, 1.0);
}

#[test]
fn an_effect_on_cooldown_fires_once_per_cooldown() {
    let effect = Effect::OnCooldown {
        counted: Counted::ATTACKS,
        cooldown: 5.0,
        hits: flat(100.0),
    };
    near(dealt(&with(turret(), effect)), 3000.0 + 600.0, 1.0);
}

#[test]
fn a_mark_is_spent_by_the_next_attack() {
    let effect = Effect::Mark {
        applied: Counted::ability(0),
        spent: Counted::ATTACKS,
        seconds: 4.0,
        hits: flat(100.0),
        crowd: Crowd::default(),
    };
    let extra = dealt(&with(gunner(5.0), effect)) - dealt(&gunner(5.0));
    // Six bolts, six marks.
    near(extra, 600.0, 1.0);
}

fn stored(release: Option<u8>, while_held: f64, spend: (f64, f64), at_max: Bonus) -> Effect {
    Effect::Stored {
        counted: Counted::ATTACKS,
        max: 4,
        release,
        while_held: flat(while_held),
        first: flat(spend.0),
        each: flat(spend.1),
        at_max,
    }
}

#[test]
fn stacks_hurt_while_held_and_full_stacks_empower() {
    // One stack a second up to 4, each dealing 10 a second: close to 4 x 10 x 30.
    let held = stored(None, 10.0, (0.0, 0.0), Bonus::default());
    near(dealt(&with(turret(), held)) - 3000.0, 1200.0 - 60.0, 60.0);
    // Full after 4 attacks, then every attack hits for 100 more.
    let bonus = Bonus {
        attack_damage: 100.0,
        ..Bonus::default()
    };
    let full = stored(None, 0.0, (0.0, 0.0), bonus);
    near(dealt(&with(turret(), full)), 5600.0, 120.0);
}

#[test]
fn a_cast_spends_the_stacks_with_the_first_apart() {
    let spent = |first, each| {
        let effect = stored(Some(0), 0.0, (first, each), Bonus::default());
        dealt(&with(gunner(10.0), effect)) - dealt(&gunner(10.0))
    };
    let (firsts, others) = (spent(100.0, 0.0), spent(0.0, 100.0));
    // Four casts at most; each takes the first stack once and about three more.
    assert!((200.0..=420.0).contains(&firsts), "{firsts}");
    assert!(others > 1.8 * firsts, "first {firsts}, others {others}");
}

#[test]
fn a_burn_keeps_going_while_refreshed() {
    let effect = Effect::Burn {
        applied: Counted::ATTACKS,
        seconds: 3.0,
        hits: flat(20.0),
    };
    near(dealt(&with(turret(), effect)) - 3000.0, 600.0, 20.0);
}

/// Every fifth cast of a gunner, who casts 6 times, deals 100 more.
fn fifth_cast(rules: &[Rule]) -> f64 {
    let count = Effect::EveryNth {
        counted: Counted::ability(0),
        every: 5,
        per_target: false,
        hits: flat(100.0),
        per_stack: Vec::new(),
        crowd: Crowd::default(),
    };
    let counting = with(gunner(5.0), count);
    let ruled = rules.iter().fold(counting, |fighter, rule| {
        with(fighter, Effect::Rule(rule.clone()))
    });
    dealt(&ruled) - dealt(&gunner(5.0))
}

#[test]
fn a_count_that_comes_full_goes_off_with_the_first() {
    let comes = |already| Rule::ComesCounted {
        counted: Counted::ability(0),
        already,
    };
    near(fifth_cast(&[]), 100.0, 30.0);
    // With the first and with the sixth.
    near(fifth_cast(&[comes(4.0)]), 200.0, 30.0);
    // Of another count it says nothing.
    let other = Rule::ComesCounted {
        counted: Counted::ATTACKS,
        already: 4.0,
    };
    near(fifth_cast(&[other]), fifth_cast(&[]), 1.0e-9);
}

#[test]
fn a_cast_that_counts_for_five_goes_off_each_time() {
    let whole = Rule::CountsTimes {
        ability: 0,
        times: 5.0,
    };
    near(fifth_cast(&[whole]), 600.0, 30.0);
}

#[test]
fn stacks_of_one_ability_do_not_come_from_another() {
    let gains = |abilities| {
        let stacks = Stacks {
            per_cast: 1.0,
            abilities,
            max: 4.0,
            each: Bonus {
                attack_damage: 25.0,
                ..Bonus::default()
            },
            ..Stacks::default()
        };
        dealt(&with(gunner(5.0), Effect::Stacks(stacks))) - dealt(&gunner(5.0))
    };
    let any = gains(0);
    assert!(any > 100.0, "{any:.0}");
    near(gains(0b1), any, 1.0e-9);
    near(gains(0b10), 0.0, 1.0e-9);
}
