//! Every part of a lasting effect does something.

mod common;

use combat::{Bonus, Control, ControlKind, Counted, Crowd, DamageType, Effect, Formula, Slow};
use common::coverage::{all_matter, attacks_and_casts, effect, kite, mine, Proof};
use common::dummy::flat;

fn stun() -> Crowd {
    Crowd {
        controls: vec![Control {
            kind: ControlKind::Stun,
            seconds: 0.5,
        }],
        slows: Vec::new(),
    }
}

/// The duel with `first` already given, against the duel with `second` given instead.
fn differ(name: &str, first: Effect, second: Effect) -> Proof {
    let (_, _, without) = effect(name, first);
    let (_, _, with) = effect(name, second);
    (name.to_string(), without, with)
}

#[test]
fn every_part_of_an_effect_matters() {
    let every = attacks_and_casts();
    let kiting = |name: &str, first: Effect, second: Effect| {
        let base = kite();
        let (_, _, without) = mine(name, &base, |f| f.effects.push(first.clone()));
        let (_, _, with) = mine(name, &base, |f| f.effects.push(second.clone()));
        (name.to_string(), without, with)
    };
    let slowing = Crowd {
        controls: Vec::new(),
        slows: vec![Slow {
            share: 0.6,
            seconds: 2.0,
        }],
    };
    let after = |crowd| Effect::AfterCast {
        hits: flat(50.0),
        cooldown: 2.0,
        crowd,
    };
    let nth = |per_target, crowd| Effect::EveryNth {
        counted: every,
        every: 3,
        per_target,
        hits: flat(100.0),
        per_stack: Vec::new(),
        crowd,
    };
    let mark = |crowd| Effect::Mark {
        applied: Counted::ability(0),
        spent: Counted::ATTACKS,
        seconds: 4.0,
        hits: flat(50.0),
        crowd,
    };
    let stored = |first: f64, each: f64, release| Effect::Stored {
        counted: every,
        max: 3,
        release,
        while_held: flat(1.0),
        first: flat(first),
        each: flat(each),
        at_max: Bonus::default(),
    };
    let reflect = |anti_heal_seconds| Effect::Reflect {
        kind: DamageType::True,
        damage: Formula::flat(1.0),
        anti_heal_seconds,
    };
    let lifeline = |heal: f64, magic_only| Effect::Lifeline {
        cooldown: 0.0,
        below: 0.9,
        shield: Formula::flat(200.0),
        heal: Formula::flat(heal),
        seconds: 4.0,
        magic_only,
    };
    all_matter(&[
        differ("after cast: crowd", after(Crowd::default()), after(stun())),
        kiting("after cast: slows", after(Crowd::default()), after(slowing)),
        differ(
            "every nth: crowd",
            nth(true, Crowd::default()),
            nth(true, stun()),
        ),
        differ("mark: crowd", mark(Crowd::default()), mark(stun())),
        // Stacks with no key to spend them go off by themselves at the most they can be.
        differ(
            "stored: first at most",
            stored(0.0, 0.0, None),
            stored(200.0, 0.0, None),
        ),
        differ(
            "stored: each at most",
            stored(0.0, 0.0, None),
            stored(0.0, 100.0, None),
        ),
        differ(
            "stored: release",
            stored(100.0, 50.0, None),
            stored(100.0, 50.0, Some(0)),
        ),
        differ("reflect: anti heal", reflect(0.0), reflect(3.0)),
        differ(
            "lifeline: heal",
            lifeline(0.0, false),
            lifeline(300.0, false),
        ),
        differ(
            "lifeline: magic only",
            lifeline(0.0, false),
            lifeline(0.0, true),
        ),
    ]);
}
