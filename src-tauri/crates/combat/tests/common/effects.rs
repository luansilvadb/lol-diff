//! The lasting effects a drawn fighter can have, every word of the vocabulary but auras.

use combat::{Against, Bonus, Condition, Crowd, DamageType, Effect, Formula, Scope, Stat, Strike};

use super::counting::counting;
use super::deeds::{formula, kind};
use super::rng::Rng;

pub fn effect(rng: &mut Rng) -> Effect {
    let below = rng.range(0.2, 0.45);
    if rng.chance(0.45) {
        return counting(rng);
    }
    match rng.below(17) {
        13 => Effect::Barrier {
            amount: Formula::flat(rng.range(100.0, 400.0)),
            magic_only: rng.chance(0.5),
        },
        14 => Effect::SpellShield { cooldown: 0.0 },
        15 => Effect::Undying {
            seconds: 2.0,
            cooldown: 0.0,
        },
        0 => Effect::OnHit {
            kind: kind(rng),
            damage: Formula::flat(rng.range(10.0, 60.0)),
        },
        1 => Effect::AfterCast {
            hits: vec![Strike::new(kind(rng), formula(rng))],
            cooldown: 2.0,
            crowd: Crowd::default(),
        },
        2 => Effect::Stacking {
            per_attack: 1.0,
            per_cast: 0.0,
            per_second: 0.0,
            max: 6.0,
            each: Bonus {
                attack_speed: 0.06,
                attack_damage: 4.0,
                armor: 3.0,
                ..Bonus::default()
            },
        },
        3 => Effect::Amplify {
            share: rng.range(0.05, 0.2),
            when: [
                Condition::Always,
                Condition::TargetBelow(0.5),
                Condition::TargetAbove(0.6),
                Condition::FartherThan(400.0),
                Condition::AfterSeconds(3.0),
            ][rng.below(5)],
        },
        4 => Effect::Execute {
            below: rng.range(0.03, 0.1),
            ability: None,
        },
        5 => Effect::Shred {
            group: None,
            armor: 0.06,
            magic_resist: 0.0,
            max_stacks: 5.0,
        },
        6 => Effect::Reduce {
            share: rng.range(0.05, 0.3),
            against: [Against::All, Against::Attacks, Against::Criticals][rng.below(3)],
        },
        7 => Effect::Lifeline {
            cooldown: 0.0,
            below,
            shield: Formula::flat(rng.range(100.0, 500.0)),
            heal: Formula::default(),
            seconds: 4.0,
            magic_only: false,
        },
        8 => Effect::Stasis {
            cooldown: 0.0,
            below,
            seconds: 2.5,
        },
        9 => Effect::AntiHeal { seconds: 3.0 },
        10 => Effect::SlowOnHit {
            share: 0.2,
            seconds: 1.0,
        },
        11 => Effect::Speed {
            share: 0.2,
            seconds: 4.0,
        },
        12 => Effect::Revive {
            cooldown: 0.0,
            health_share: 0.4,
            delay: 3.0,
        },
        _ => Effect::Reflect {
            kind: DamageType::Magic,
            damage: Formula::flat(20.0).plus(Stat::Armor, Scope::Total, 0.1),
            anti_heal_seconds: 2.0,
        },
    }
}
