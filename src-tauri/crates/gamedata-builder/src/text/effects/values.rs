//! The numbers of an item, with the meaning the engine gives each key (`ItemFeatures::values`).

use gamedata::OrderedMap;

use super::reading::Effect;
use super::{boosts, damage};
use crate::text::Markup;

// In the order their keys are written.
fn values_of(effect: &Effect) -> Vec<(&'static str, f64)> {
    let blade = damage::spellblade(effect);
    let read = [
        ("spellblade", blade),
        // A Spellblade's damage is not counted a second time as on-hit damage.
        ("onHit", if blade.is_none() { damage::on_hit(effect) } else { None }),
        ("targetHp", damage::target_hp(effect)),
        ("amp", boosts::amp(effect)),
    ];
    let mut values: Vec<_> = read.into_iter().filter_map(|(key, value)| Some((key, value?))).collect();
    values.extend(boosts::shred(effect));
    values.extend(boosts::penetration(effect).map(|value| ("penPct", value)));
    values.extend(boosts::ap_multiplier(effect).map(|value| ("apMult", value)));
    values
}

/// The strongest of each kind over the item's effects, to two decimals: what an effect yields on
/// average in a fight, not its maximum (`conditions`).
pub fn effect_values(effects: &[Markup]) -> OrderedMap<f64> {
    let mut out: OrderedMap<f64> = OrderedMap::new();
    for markup in effects {
        for (key, value) in values_of(&Effect::of(markup)) {
            let current = out.get(key).copied().unwrap_or(0.0);
            out.insert(key.to_string(), (current.max(value) * 100.0).round() / 100.0);
        }
    }
    out
}
