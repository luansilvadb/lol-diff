//! More damage dealt, less damage taken.

use combat::{Condition as Live, Effect, RampBy as To, Rule};
use gamedata::gear::{Amplify, DamageFilter, RampBy};

use crate::context::Ctx;
use crate::formula::number;
use crate::words;

/// The share of the owner's damage a filter lets through, where the simulator cannot tell it apart.
pub(super) fn part(ctx: &Ctx, of: DamageFilter) -> f64 {
    let casts = &ctx.who.casts;
    match of {
        DamageFilter::All => 1.0,
        DamageFilter::Attacks => casts.attack_share,
        DamageFilter::Abilities => 1.0 - casts.attack_share,
        DamageFilter::Magic | DamageFilter::MagicAndTrue => casts.magic_share,
        DamageFilter::Physical => 1.0 - casts.magic_share,
        DamageFilter::Ultimate => (1.0 - casts.attack_share) * ULTIMATE,
        DamageFilter::Crits => casts.attack_share * ctx.stats().crit_chance,
    }
}

/// The ultimate's share of what abilities deal.
const ULTIMATE: f64 = 0.35;

/// The same for damage taken, from an ordinary enemy.
pub(super) fn part_taken(of: DamageFilter) -> f64 {
    if of == DamageFilter::All {
        1.0
    } else {
        0.5
    }
}

/// The same for damage the whole team deals: the owner's and an ordinary ally's.
pub(super) fn part_of_team(ctx: &Ctx, of: DamageFilter) -> f64 {
    let own = part(ctx, of);
    if ctx.who.alone {
        own
    } else {
        (own + part_taken(of)) / 2.0
    }
}

/// More damage all fight long, while `when` holds.
pub(super) fn lasting(ctx: &Ctx, more: &Amplify, when: &[Live]) -> Effect {
    let mut share = number(ctx, &more.amount, 1);
    if let Some(area) = &more.area {
        // Some of it lands on an area, which gets less.
        share = (share + number(ctx, area, 1)) / 2.0;
    }
    let ramp = more.ramp.map(|ramp| Live::Ramp { by: by(ramp.by), from: ramp.from, to: ramp.to, least: ramp.least });
    let when = ramp.or(when.first().copied());
    match (words::filter(more.of, &ctx.who.casts), when) {
        (None, when) => Effect::Amplify { share, when: when.unwrap_or(Live::Always) },
        (Some(of), None) => Effect::Rule(Rule::Empower { share, of }),
        // Either the kind of damage or the moment can be told apart, not both.
        (Some(_), Some(when)) => Effect::Amplify { share: share * part(ctx, more.of), when },
    }
}

fn by(by: RampBy) -> To {
    match by {
        RampBy::OwnerHealth => To::OwnerHealth,
        RampBy::TargetHealth => To::TargetHealth,
        RampBy::TargetBonusHealth => To::TargetBonusHealth,
        RampBy::HealthDifference => To::HealthDifference,
        RampBy::Distance => To::Distance,
        RampBy::CombatSeconds => To::CombatSeconds,
    }
}
