use super::{Bonus, DamageType, Formula};

/// A lasting rule of a fighter. Champion passives, items and runes all speak this vocabulary.
/// A new piece is one variant here plus one arm in `model::compile_effects`.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum Effect {
    /// Extra damage on every basic attack.
    OnHit {
        kind: DamageType,
        damage: Formula,
    },
    /// Extra damage after casting, no more often than every `cooldown` seconds.
    AfterCast {
        kind: DamageType,
        damage: Formula,
        cooldown: f64,
    },
    /// Stacks gained per basic attack and per second, up to `max`, each granting `each`.
    Stacking {
        per_attack: f64,
        per_second: f64,
        max: f64,
        each: Bonus,
    },
    /// Deals `share` more damage while the condition holds.
    Amplify {
        share: f64,
        when: Condition,
    },
    /// Finishes off a target hit while below this share of its health.
    Execute {
        below: f64,
    },
    /// Each hit removes this share of the target's resistances, up to `max_stacks` hits.
    Shred {
        armor: f64,
        magic_resist: f64,
        max_stacks: f64,
    },
    /// Takes `share` less damage.
    Reduce {
        share: f64,
        against: Against,
    },
    /// A shield and a heal the first time health reaches `below`.
    Lifeline {
        below: f64,
        shield: Formula,
        heal: Formula,
        seconds: f64,
    },
    /// Leaves the fight, untouchable, the first time health reaches `below`.
    Stasis {
        below: f64,
        seconds: f64,
    },
    /// Damaged targets heal less for `seconds`.
    AntiHeal {
        seconds: f64,
    },
    SlowOnHit {
        share: f64,
        seconds: f64,
    },
    /// Extra movement speed during the first `seconds` of the fight.
    Speed {
        share: f64,
        seconds: f64,
    },
    /// Comes back once, `delay` seconds after dying.
    Revive {
        health_share: f64,
        delay: f64,
    },
    /// Hurts whoever lands a basic attack; `anti_heal_seconds` also cuts their healing.
    Reflect {
        kind: DamageType,
        damage: Formula,
        anti_heal_seconds: f64,
    },
    /// Granted to every ally, not to the holder.
    Aura {
        each: Bonus,
    },
}

/// When an `Amplify` counts. Each one ramps in over a short band instead of switching on.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum Condition {
    Always,
    /// The target's share of health is below this.
    TargetBelow(f64),
    TargetAbove(f64),
    /// The target is farther than this many units.
    FartherThan(f64),
    /// The fight has lasted this many seconds.
    AfterSeconds(f64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd)]
pub enum Against {
    All,
    Attacks,
    /// Only the extra damage of critical strikes and the base hit they replace.
    Criticals,
}
