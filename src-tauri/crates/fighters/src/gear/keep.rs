//! The conditions of a piece: those settled before the fight, and those the simulator watches.

use combat::Condition as Live;
use gamedata::gear::{Condition, Piece};

use crate::context::Ctx;
use crate::left_out::{LeftOut, Why};

/// Whether the piece can count at all for this owner, at this minute.
pub(super) fn known(ctx: &Ctx, piece: &Piece) -> bool {
    let who = ctx.who;
    piece.conditions.iter().all(|condition| match condition {
        Condition::UsesMana => who.uses_mana,
        Condition::Manaless => !who.uses_mana,
        Condition::MinLevel(level) => who.level >= *level,
        Condition::AfterMinutes(minutes) => who.minute >= *minutes,
        Condition::AfterDash(_) => who.casts.dashing != 0,
        Condition::ImmobilizingAbility => who.casts.immobilizing != 0,
        Condition::InRiver | Condition::TargetDiesWithin(_) => {
            ctx.note(|| LeftOut::new(&piece.name, format!("{condition:?}"), Why::Conditional, 0.0));
            false
        }
        _ => true,
    })
}

/// Whether what depends on the items holds: asked with the units and the final stats.
pub(super) fn holds(ctx: &Ctx, piece: &Piece) -> bool {
    piece.conditions.iter().all(|condition| match condition {
        Condition::AtLeast(units) => ctx.units() >= *units,
        Condition::BonusHealthAtLeast(health) => {
            let stats = ctx.stats();
            stats.health - stats.base_health >= *health
        }
        _ => true,
    })
}

/// The units of growth it waits for.
pub(super) fn units(piece: &Piece) -> Option<f64> {
    piece.conditions.iter().find_map(|condition| match condition {
        Condition::AtLeast(units) => Some(*units),
        _ => None,
    })
}

/// What has to be so at that moment of the fight.
pub(super) fn live(conditions: &[Condition]) -> Vec<Live> {
    let one = |condition: &Condition| {
        Some(match condition {
            Condition::TargetBelow(share) => Live::TargetBelow(*share),
            Condition::TargetAbove(share) => Live::TargetAbove(*share),
            Condition::OwnerBelow(share) => Live::OwnerBelow(*share),
            Condition::OwnerAbove(share) => Live::OwnerAbove(*share),
            Condition::TargetWithin(distance) => Live::CloserThan(*distance),
            Condition::TargetBeyond(distance) => Live::FartherThan(*distance),
            Condition::TargetImpaired => Live::TargetImpaired,
            Condition::InCombat(seconds) => Live::AfterSeconds(*seconds),
            Condition::FullStacks => Live::StacksFull,
            _ => return None,
        })
    };
    conditions.iter().filter_map(one).collect()
}
