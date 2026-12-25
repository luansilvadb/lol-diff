//! Effects that count attacks and casts, checked against sums done by hand. A turret attacks 30
//! times for 100 in a fight, and a gunner with a 5 s cooldown casts 1 + 30 / 5 = 7 times.

mod common;

use combat::{Bonus, Control, ControlKind, Counted, Crowd, Effect, Fighter};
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
    // One for each of the 7 casts; with 10 s of its own cooldown, one at once and one per 10 s.
    near(after(1.0), 700.0, 60.0);
    near(after(10.0), 400.0, 60.0);
}

#[test]
fn an_effect_on_cooldown_fires_once_per_cooldown() {
    let effect = Effect::OnCooldown {
        counted: Counted::ATTACKS,
        cooldown: 5.0,
        hits: flat(100.0),
    };
    // The last recharge is still filling when the fight stops.
    near(dealt(&with(turret(), effect)), 3000.0 + 700.0, 10.0);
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
    // Seven bolts, seven marks.
    near(extra, 700.0, 60.0);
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
