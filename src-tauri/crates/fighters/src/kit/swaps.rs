//! A key that swaps the basic attack for a second one: both of them go into the fight, which
//! picks the one in hand at each moment (`combat`, `SecondAttack`).

use combat::{Bonus, Effect, SecondAttack, Stacks};
use gamedata::kit::{Hit, Mechanic, Target, Timing};

use super::cast::targets;
use super::hits;
use crate::context::Ctx;
use crate::formula::number;
use crate::guess;
use crate::words;

pub(super) fn effects(ctx: &Ctx, mechanic: &Mechanic, rank: u8) -> Vec<Effect> {
    let Mechanic::SwapsAttack { range, hits: dealt, over, slower, cost, boosts, max, seconds, .. } = mechanic else {
        return Vec::new();
    };
    // Each is a whole attack of its own, with nothing of the first one taken off.
    let whole: Vec<Hit> = dealt
        .iter()
        .map(|hit| Hit { replaces_attack: false, timing: Timing::Instant, ..hit.clone() })
        .collect();
    let mut each = Bonus::default();
    for raised in boosts {
        if let Some(stat) = words::boost(raised.stat) {
            words::stack(&mut each, stat, number(ctx, &raised.amount, rank));
        }
    }
    let slower = number(ctx, slower, rank).clamp(0.0, 1.0);
    vec![Effect::SecondAttack(SecondAttack {
        further: number(ctx, range, rank),
        hits: hits::strikes(ctx, &whole, rank, 1.0),
        beside: others(*over),
        slower,
        // The bonus attack speed of the sheet is in the attack speed already.
        lost: slower * ctx.stats().bonus_attack_speed,
        mana: number(ctx, cost, rank),
        right: guess::SWAPS_RIGHT,
        first: Stacks { per_attack: 1.0, max: f64::from(*max), seconds: *seconds, each, ..Stacks::default() },
    })]
}

/// How many of the enemies beside the target the second one gets to.
fn others(over: Target) -> f64 {
    targets(over).map_or(0.0, |targets| targets - 1.0)
}
