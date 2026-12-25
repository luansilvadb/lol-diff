//! How far away a champion can do harm from.

use combat::{Ability, Fighter, PacketEffect};

/// Nobody aims at what they cannot see: ranges past this are for maps, not for fights.
const SIGHT: f64 = 1200.0;
/// An ability ready again within this many seconds is there for every fight; a slower one for
/// its share of them.
const EVERY_FIGHT: f64 = 20.0;

fn ready(ability: &Ability) -> f64 {
    (EVERY_FIGHT / ability.cooldown.max(1.0)).min(1.0)
}

fn harms(ability: &Ability) -> bool {
    let damages = |effect: &PacketEffect| matches!(effect, PacketEffect::Damage(_));
    ability.packets.iter().any(|p| damages(&p.effect)) || !ability.controls.is_empty()
}

/// An ability that is seldom ready counts for less.
pub(super) fn farthest(fighter: &Fighter) -> f64 {
    let harmful = fighter.abilities.iter().filter(|a| harms(a));
    let ranges = harmful.map(|a| a.range.min(SIGHT) * ready(a));
    ranges.fold(fighter.stats.attack_range, f64::max)
}
