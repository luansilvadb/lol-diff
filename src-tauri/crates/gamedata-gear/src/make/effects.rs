//! Short constructors for the effects recipes write.

use gamedata::gear::{
    Amplify, Convert, DamageFilter, Effect, GearStat, Grant, Mitigate, Multiply, Ramp, Shred, Stacking,
};
use gamedata::kit::{Boost, BoostStat, Control, ControlKind, Factor, Formula, Hit, Scope, State, StateKind, Timing};

use crate::calc::{constant, factor, scale};

pub fn damage(hit: Hit) -> Effect {
    Effect::Hit(hit)
}

pub fn shield(mut hit: Hit, of: DamageFilter, seconds: Option<f64>) -> Effect {
    hit.magic_only = of == DamageFilter::Magic;
    Effect::Shield { hit, of, seconds, decays: false }
}

/// A shield that runs down over its life.
pub fn decaying(hit: Hit, of: DamageFilter, seconds: f64) -> Effect {
    let mut effect = shield(hit, of, Some(seconds));
    if let Effect::Shield { decays, .. } = &mut effect {
        *decays = true;
    }
    effect
}

/// Effects that land once, `seconds` after the trigger.
pub fn delayed(seconds: f64, effects: Vec<Effect>) -> Effect {
    Effect::Delayed { seconds, effects }
}

/// The count `name`, set to the size of what set the piece off.
pub fn gauge(name: &str) -> Effect {
    Effect::Gauge { name: name.to_string() }
}

/// Effects that hold until `attacks` more basic attacks are made, or `seconds` pass.
pub fn for_attacks(attacks: u8, seconds: Option<f64>, effects: Vec<Effect>) -> Effect {
    Effect::ForAttacks { attacks, seconds, effects }
}

/// A hit every attack carries, triggering what on-hit effects trigger.
pub fn on_hit(mut hit: Hit) -> Effect {
    hit.on_hit = true;
    hit.timing = Timing::PerAttack;
    Effect::Hit(hit)
}

/// The whole amount dealt over `seconds`.
pub fn over(mut hit: Hit, seconds: f64) -> Effect {
    hit.timing = Timing::Over(constant(seconds));
    Effect::Hit(hit)
}

/// The amount every `interval` seconds, for `seconds` where known.
pub fn every(mut hit: Hit, interval: f64, seconds: Option<f64>) -> Effect {
    hit.timing = Timing::Every { interval, seconds: seconds.map(constant) };
    Effect::Hit(hit)
}

pub fn slow(strength: f64, seconds: f64) -> Effect {
    Effect::Control(Control {
        kind: ControlKind::Slow,
        duration: constant(seconds),
        longest: None,
        strength: Some(constant(strength)),
        conditional: false,
    })
}

pub fn boost(stat: BoostStat, amount: Formula, seconds: Option<f64>) -> Effect {
    Effect::Boost(Boost { stat, amount, duration: seconds.map(constant), ally: false, conditional: false })
}

/// One that goes evenly from all of it to nothing: what it averages over its time.
pub fn wearing_off(effect: Effect) -> Effect {
    match effect {
        Effect::Boost(given) => Effect::Boost(Boost { amount: scale(given.amount, 0.5), ..given }),
        other => other,
    }
}

pub fn ally_boost(stat: BoostStat, amount: Formula, seconds: Option<f64>) -> Effect {
    Effect::Boost(Boost { stat, amount, duration: seconds.map(constant), ally: true, conditional: false })
}

pub fn grant(stat: GearStat, amount: Formula, seconds: Option<f64>) -> Effect {
    Effect::Grant(Grant { stat, amount, seconds, cap: None })
}

pub fn capped(stat: GearStat, amount: Formula, cap: Formula, seconds: Option<f64>) -> Effect {
    Effect::Grant(Grant { stat, amount, seconds, cap: Some(cap) })
}

/// `per` for each unit of the count `name`, as a growth or a store keeps it.
pub fn counted(name: &str, per: f64) -> Formula {
    scale(factor(Factor::Stacks(name.to_string())), per)
}

pub fn convert(to: GearStat, amount: Formula) -> Effect {
    Effect::Convert(Convert { to, amount })
}

pub fn multiply(stat: GearStat, scope: Scope, share: f64) -> Effect {
    Effect::Multiply(Multiply { stat, scope, share })
}

pub fn state(kind: StateKind, seconds: f64) -> Effect {
    Effect::State(State { kind, seconds: Some(constant(seconds)), within: None })
}

pub fn amplify(amount: Formula, of: DamageFilter, seconds: Option<f64>, ramp: Option<Ramp>) -> Effect {
    Effect::Amplify(Amplify { amount, of, seconds, ramp, area: None })
}

pub fn expose(amount: Formula, of: DamageFilter, seconds: Option<f64>) -> Effect {
    Effect::Expose(Amplify { amount, of, seconds, ramp: None, area: None })
}

pub fn mitigate(of: DamageFilter, amount: Formula, seconds: Option<f64>) -> Effect {
    Effect::Mitigate(Mitigate { of, amount, flat: false, seconds, hits: None, at_most: None, over_time: None })
}

pub fn block(of: DamageFilter, amount: Formula, seconds: Option<f64>, hits: Option<u8>) -> Effect {
    Effect::Mitigate(Mitigate { of, amount, flat: true, seconds, hits, at_most: None, over_time: None })
}

pub fn shred(armor: Option<f64>, magic_resist: Option<f64>, percent: bool, seconds: f64) -> Effect {
    Effect::Shred(Shred { armor: armor.map(constant), magic_resist: magic_resist.map(constant), percent, seconds })
}

pub fn grievous(amount: f64, seconds: f64) -> Effect {
    Effect::Grievous { amount, seconds }
}

pub fn stacking(max: f64, seconds: Option<f64>, per_stack: Vec<Effect>, at_max: Vec<Effect>) -> Effect {
    Effect::Stacking(Stacking { max: max.round() as u16, seconds, per_trigger: 1, per_stack, at_max })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_wears_off_is_worth_half_and_the_rest_all_of_it() {
        let Effect::Boost(half) = wearing_off(ally_boost(BoostStat::MoveSpeed, constant(0.35), Some(3.0))) else {
            panic!("still a bonus")
        };
        assert_eq!((half.amount, half.duration, half.ally), (constant(0.175), Some(constant(3.0)), true));
        let charge = Effect::Charge { energy: 6.0 };
        assert_eq!(wearing_off(charge.clone()), charge);
    }
}
