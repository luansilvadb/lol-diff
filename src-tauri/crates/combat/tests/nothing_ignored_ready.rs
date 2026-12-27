//! The numbers that say how often something is there and who shares it: each cooldown, the owner of
//! a pile, the radius of an aura and whom a protection covers.

mod common;

use combat::{AllyPick, Bonus, Effect, Fighter, Formula, Rule, Tuning};
use common::coverage::{all_matter, all_matter_in, duel, mine, pairs, Case, Proof};

/// `base` with one effect given, against the same with the other.
fn differ(name: &str, base: &Case, first: Effect, second: Effect) -> Proof {
    let give = |effect: Effect| mine(name, base, move |f| f.effects.push(effect.clone())).2;
    (name.to_string(), give(first), give(second))
}

#[test]
fn every_cooldown_of_what_waits_for_trouble_matters() {
    let mut deadly = duel();
    deadly.0[0].current_health = Some(900.0);
    type Give = fn(f64) -> Effect;
    let given: [(&str, Give); 5] = [
        ("lifeline", |cooldown| Effect::Lifeline {
            below: 0.4,
            shield: Formula::flat(400.0),
            heal: Formula::flat(100.0),
            seconds: 4.0,
            magic_only: false,
            cooldown,
        }),
        ("spell shield", |cooldown| Effect::SpellShield { cooldown }),
        ("stasis", |cooldown| Effect::Stasis {
            below: 0.4,
            seconds: 2.0,
            cooldown,
        }),
        ("undying", |cooldown| Effect::Undying {
            seconds: 3.0,
            cooldown,
        }),
        ("revive", |cooldown| Effect::Revive {
            health_share: 0.4,
            delay: 2.0,
            cooldown,
        }),
    ];
    let proofs = given.map(|(name, give)| differ(name, &deadly, give(0.0), give(300.0)));
    all_matter_in(&Tuning::default(), &proofs);
}

#[test]
fn whose_it_is_and_whom_it_covers_matters() {
    let shred = |group| Effect::Shred {
        armor: 0.06,
        magic_resist: 0.06,
        max_stacks: 5.0,
        group,
    };
    let aura = |radius| Effect::Aura {
        each: Bonus {
            armor: 60.0,
            ..Bonus::default()
        },
        radius,
    };
    let redirect = |of| {
        let within = 1.0e4;
        Effect::Rule(Rule::Redirect {
            share: 0.4,
            of,
            within,
        })
    };
    // An ally with the same shred, and one more to choose from.
    let mut team = pairs();
    let extra: Fighter = common::ranged(1500.0, 40.0, 1.0, 550.0);
    team.0[1].effects.push(shred(Some(1)));
    team.0.push(extra);
    all_matter(&[
        differ("shred: group", &team, shred(None), shred(Some(1))),
        differ("aura: radius", &team, aura(0.0), aura(200.0)),
        differ(
            "redirect: of",
            &team,
            redirect(AllyPick::All),
            redirect(AllyPick::Strongest),
        ),
    ]);
}
