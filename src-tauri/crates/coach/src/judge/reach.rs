//! Whether an enemy can get to someone who does not want to be reached: all read from what the
//! fighter can do, never from who it is.

use combat::{Ability, ControlKind, Fighter, PacketEffect, StateKind};

use crate::typical::Spread;

/// Nobody aims at what they cannot see: ranges past this are for maps, not for finding me.
const SIGHT: f64 = 1200.0;
/// Seconds of running it takes to be found or to get away.
const CHASE: f64 = 2.5;
/// An ability ready again within this many seconds is there for every fight; a slower one for
/// its share of them.
const EVERY_FIGHT: f64 = 20.0;
/// A second of not being able to move is worth this many units: about what is walked in it.
const UNITS_PER_CONTROL: f64 = 330.0;
/// What cannot be seen coming is worth this many units.
const UNSEEN: f64 = 300.0;

fn ready(ability: &Ability) -> f64 {
    (EVERY_FIGHT / ability.cooldown.max(1.0)).min(1.0)
}

fn harms(ability: &Ability) -> bool {
    let damages = |effect: &PacketEffect| matches!(effect, PacketEffect::Damage(_));
    ability.packets.iter().any(|p| damages(&p.effect)) || !ability.controls.is_empty()
}

/// Seconds it keeps whom it hits from walking away.
fn holds(ability: &Ability) -> f64 {
    let stops = |kind: ControlKind| {
        matches!(
            kind,
            ControlKind::Stun | ControlKind::Airborne | ControlKind::Root
        )
    };
    let held = ability.controls.iter().filter(|c| stops(c.kind));
    let held = held.map(|c| c.seconds).fold(0.0, f64::max);
    let slowed = ability.slows.iter().map(|s| s.share * s.seconds);
    held + slowed.fold(0.0, f64::max)
}

fn hides(ability: &Ability) -> bool {
    ability.packets.iter().any(|p| {
        matches!(
            p.effect,
            PacketEffect::State {
                kind: StateKind::Invisible,
                ..
            }
        )
    })
}

/// Whoever hunts chooses when, so everything they have is there, as it is in the fight that
/// follows. Whoever is hunted has what happens to be ready.
fn at_hand(_: &Ability) -> f64 {
    1.0
}

/// Distance dashed in a fight.
fn dashes(fighter: &Fighter, share: fn(&Ability) -> f64) -> f64 {
    let abilities = fighter.abilities.iter();
    abilities.map(|a| a.dash.min(SIGHT) * share(a)).sum()
}

fn range(fighter: &Fighter, share: fn(&Ability) -> f64) -> f64 {
    let harmful = fighter.abilities.iter().filter(|a| harms(a));
    let ranges = harmful.map(|a| a.range.min(SIGHT) * share(a));
    ranges.fold(fighter.stats.attack_range, f64::max)
}

/// How far away it can do harm from, an ability that is seldom ready counted for less.
pub(crate) fn farthest(fighter: &Fighter) -> f64 {
    range(fighter, ready)
}

/// Units this fighter can cover to do harm to someone standing still, control included.
pub(crate) fn approach(fighter: &Fighter) -> f64 {
    let abilities = || fighter.abilities.iter();
    let held: f64 = abilities().map(holds).sum();
    let unseen = if abilities().any(hides) { UNSEEN } else { 0.0 };
    range(fighter, at_hand)
        + dashes(fighter, at_hand)
        + fighter.stats.move_speed * CHASE
        + held * UNITS_PER_CONTROL
        + unseen
}

/// Units someone can put between themselves and whoever comes.
pub(crate) fn escape(fighter: &Fighter) -> f64 {
    dashes(fighter, ready) + fighter.stats.move_speed * CHASE
}

/// 0..1: how likely this approach is to get to someone who can get this far away, against how
/// far champions usually get.
pub(crate) fn reach(approach: f64, escape: f64, usual: Spread, usual_escape: Spread) -> f64 {
    let ahead = (approach - usual.mean) - (escape - usual_escape.mean) / 2.0;
    1.0 / (1.0 + (-1.5 * ahead / usual.deviation.max(1.0)).exp())
}
