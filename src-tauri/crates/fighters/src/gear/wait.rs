//! How often a piece goes off.

use gamedata::gear::{Effect as Does, Piece, Refunded, Trigger};
use gamedata::kit::Timing;

use crate::context::Ctx;
use crate::formula::number;

/// The same with the haste of items in it, for what an item does by itself: whatever is pressed is
/// an ability, and the simulator shortens those by a rule. A passive has a wait like any other.
/// <https://wiki.leagueoflegends.com/en-us/Haste#Item_haste>
pub(super) fn hasted(ctx: &Ctx, piece: &Piece, pieces: &[&Piece]) -> f64 {
    let wait = wait(ctx, piece, pieces);
    let shorter = if ctx.counts_units() && piece.cooldown.is_some() { ctx.who.item_haste } else { 0.0 };
    wait / (1.0 + shorter / 100.0)
}

/// Seconds between two times it goes off.
pub(super) fn wait(ctx: &Ctx, piece: &Piece, pieces: &[&Piece]) -> f64 {
    let own = piece.cooldown.as_ref().map(|cooldown| number(ctx, cooldown, 1));
    let Some(cooldown) = own else {
        return match piece.trigger {
            Trigger::Every { seconds } => seconds,
            Trigger::Always | Trigger::AllyDamage => 1.0,
            // What lasts is started over, not added up.
            _ => piece.effects.iter().map(|effect| lasts(ctx, effect)).fold(least(piece.trigger), f64::max),
        };
    };
    // Seconds given back at a steady pace shorten it.
    let mut faster = 1.0;
    for other in pieces {
        for effect in &other.effects {
            let Does::Refund(refund) = effect else { continue };
            if let (Refunded::Itself, Some(seconds)) = (refund.what, &refund.seconds) {
                faster += pace(ctx, other.trigger) * number(ctx, seconds, 1);
            }
        }
    }
    cooldown / faster
}

/// Being in a fight is not an event: what hangs on it is looked at once a second.
fn least(trigger: Trigger) -> f64 {
    if trigger == Trigger::DamageDealtOrTaken {
        1.0
    } else {
        0.0
    }
}

/// How long damage or healing over time takes to land.
fn lasts(ctx: &Ctx, effect: &Does) -> f64 {
    match effect {
        Does::Hit(hit) | Does::Adaptive(hit) => match &hit.timing {
            Timing::Over(seconds) | Timing::Every { seconds: Some(seconds), .. } => number(ctx, seconds, 1),
            _ => 0.0,
        },
        _ => 0.0,
    }
}

/// Times a second the trigger happens.
pub(super) fn pace(ctx: &Ctx, trigger: Trigger) -> f64 {
    match trigger {
        Trigger::Attack => ctx.stats().attack_speed,
        Trigger::CriticalStrike => ctx.stats().attack_speed * ctx.stats().crit_chance,
        Trigger::AbilityHit | Trigger::Cast => ctx.who.casts.hits_per_second,
        _ => 0.0,
    }
}
