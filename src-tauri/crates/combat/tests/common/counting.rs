//! The drawn effects that count something, or that hang on an ability.

use combat::{Counted, Crowd, Effect, Formula, Strike};

use super::deeds::kind;
use super::rng::Rng;

fn hits(rng: &mut Rng, low: f64, high: f64) -> Vec<Strike> {
    let damage = Formula::flat(rng.range(low, high));
    vec![Strike::new(kind(rng), damage)]
}

pub fn counting(rng: &mut Rng) -> Effect {
    match rng.below(12) {
        0 => Effect::EveryNth {
            counted: Counted::ATTACKS,
            every: 3,
            per_target: true,
            hits: hits(rng, 40.0, 150.0),
            per_stack: hits(rng, 0.0, 20.0),
            crowd: Crowd::default(),
        },
        1 => Effect::Stored {
            counted: Counted::ATTACKS,
            max: 4,
            release: rng.chance(0.5).then_some(0),
            while_held: hits(rng, 0.0, 8.0),
            first: hits(rng, 30.0, 80.0),
            each: hits(rng, 10.0, 30.0),
            at_max: Default::default(),
        },
        2 => Effect::Mark {
            applied: Counted::ability(0),
            spent: Counted::ATTACKS,
            seconds: 4.0,
            hits: hits(rng, 40.0, 150.0),
            crowd: Crowd::default(),
        },
        3 => Effect::Burn {
            applied: Counted::ATTACKS,
            seconds: 3.0,
            hits: hits(rng, 10.0, 40.0),
        },
        4 => Effect::OnCooldown {
            counted: Counted::ATTACKS,
            cooldown: rng.range(2.0, 10.0),
            hits: hits(rng, 50.0, 150.0),
        },
        5 => Effect::WhileReady {
            ability: 0,
            hits: hits(rng, 10.0, 50.0),
        },
        6 => Effect::Reset { by: 0, reset: 1 },
        7 => Effect::Magazine {
            shots: 4,
            reload_seconds: 1.5,
            last: hits(rng, 40.0, 120.0),
        },
        8 => Effect::AttackIs {
            hits: hits(rng, 80.0, 220.0),
        },
        9 => Effect::Armed {
            ability: 0,
            held: 2,
            flight_seconds: 2.0,
            hits: hits(rng, 30.0, 90.0),
        },
        10 => Effect::Proxy {
            ability: rng.chance(0.5).then_some(0),
            max: 2,
            seconds: 8.0,
            hits: hits(rng, 10.0, 40.0),
            replaces_attacks: false,
            interval: 0.0,
            on_hit: 0.0,
        },
        _ => Effect::Echo {
            ability: 0,
            copied: Counted::ability(1).abilities,
            seconds: 5.0,
            hits: hits(rng, 30.0, 90.0),
        },
    }
}
