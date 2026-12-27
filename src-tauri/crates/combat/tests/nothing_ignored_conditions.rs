//! Every condition is read: it holds an effect back somewhere and lets it through somewhere else.

mod common;

use combat::{Bonus, Condition, Effect, Event, Fighter, RampBy, Tag};
use common::coverage::{all_matter, duel, kite, mine, pairs, Case, Proof};
use common::dummy::instant_bolt;

fn proc_on(on: Event, when: Vec<Condition>) -> Effect {
    Effect::Triggered {
        on,
        when,
        does: Box::new(instant_bolt(150.0, 2.0)),
    }
}

fn given(name: &str, base: &Case, effect: Effect) -> Proof {
    mine(name, base, |f| f.effects.push(effect.clone()))
}

/// The duel after `ready` has changed my fighter.
fn prepared(ready: impl Fn(&mut Fighter)) -> Case {
    let mut case = duel();
    ready(&mut case.0[0]);
    case
}

/// An amplifier that only counts while `when` does, against one that always counts.
fn held_back(name: &str, base: &Case, when: Condition) -> Proof {
    let amplify = |when| Effect::Amplify { share: 0.6, when };
    let (_, _, always) = given(name, base, amplify(Condition::Always));
    let (_, _, sometimes) = given(name, base, amplify(when));
    (name.to_string(), always, sometimes)
}

#[test]
fn every_condition_is_read() {
    let ramp = |by, from, to| Condition::Ramp {
        by,
        from,
        to,
        least: 0.0,
    };
    let cases = variants!(Condition:
        Always => (Condition::Always, duel()),
        TargetBelow => (Condition::TargetBelow(0.5), duel()),
        TargetAbove => (Condition::TargetAbove(0.5), duel()),
        FartherThan => (Condition::FartherThan(400.0), duel()),
        AfterSeconds => (Condition::AfterSeconds(3.0), duel()),
        OwnerBelow => (Condition::OwnerBelow(0.5), duel()),
        OwnerAbove => (Condition::OwnerAbove(0.5), prepared(|f| f.current_health = Some(900.0))),
        CloserThan => (Condition::CloserThan(300.0), kite()),
        TargetImpaired => (Condition::TargetImpaired, duel()),
        StacksFull => (Condition::StacksFull, duel()),
        AllyWithin => (Condition::AllyWithin(300.0), pairs()),
        Tagged => (Condition::Tagged { tag: Tag::Poisoned }, duel()),
        Ramp => (ramp(RampBy::OwnerHealth, 1.0, 0.0), duel()),
        TargetAlone => (Condition::TargetAlone(400.0), pairs()),
        Surrounded => (Condition::Surrounded(400.0), duel()),
    );
    let mut proofs = Vec::new();
    for (name, (when, base)) in cases {
        if when != Condition::Always {
            proofs.push(held_back(&name, &base, when));
        }
    }
    let reads = variants!(RampBy:
        OwnerHealth => ramp(RampBy::OwnerHealth, 1.0, 0.0),
        TargetHealth => ramp(RampBy::TargetHealth, 1.0, 0.0),
        TargetBonusHealth => ramp(RampBy::TargetBonusHealth, 0.0, 8000.0),
        HealthDifference => ramp(RampBy::HealthDifference, 0.0, 2000.0),
        Distance => ramp(RampBy::Distance, 0.0, 1000.0),
        CombatSeconds => ramp(RampBy::CombatSeconds, 0.0, 10.0),
    );
    for (name, when) in reads {
        proofs.push(held_back(&name, &duel(), when));
    }
    all_matter(&proofs);
}

#[test]
fn a_condition_also_lets_something_through() {
    // Where each one holds at least part of the time, or for the proc it guards.
    let slowing = prepared(|f| {
        f.effects.push(Effect::SlowOnHit {
            share: 0.3,
            seconds: 1.0,
        })
    });
    let stacking = prepared(|f| {
        f.effects.push(Effect::Stacking {
            per_attack: 1.0,
            per_cast: 0.0,
            per_second: 0.0,
            max: 3.0,
            each: Bonus {
                armor: 1.0,
                ..Bonus::default()
            },
        })
    });
    let amplify = |when| Effect::Amplify { share: 0.6, when };
    all_matter(&[
        given("impaired", &slowing, amplify(Condition::TargetImpaired)),
        given("full", &stacking, amplify(Condition::StacksFull)),
        given("closer", &duel(), amplify(Condition::CloserThan(900.0))),
        given(
            "beside an ally",
            &pairs(),
            amplify(Condition::AllyWithin(900.0)),
        ),
        given("farther", &kite(), amplify(Condition::FartherThan(100.0))),
        given("alone", &duel(), amplify(Condition::TargetAlone(400.0))),
        given(
            "surrounded",
            &pairs(),
            amplify(Condition::Surrounded(900.0)),
        ),
        given(
            "proc while low",
            &duel(),
            proc_on(Event::Every, vec![Condition::OwnerBelow(0.6)]),
        ),
        given(
            "proc on the wounded",
            &duel(),
            proc_on(Event::Every, vec![Condition::TargetBelow(0.6)]),
        ),
    ]);
}
