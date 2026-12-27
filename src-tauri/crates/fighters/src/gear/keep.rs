//! The conditions of a piece: those settled before the fight, and those the simulator watches.

use std::borrow::Cow;

use combat::Condition as Live;
use gamedata::gear::{Condition, Effect as Does, Piece, Trigger};
use gamedata::kit::{Hit, When};

use super::size;
use crate::context::Ctx;
use crate::guess;
use crate::left_out::{LeftOut, Why};

/// Whether the piece can count at all for this owner, at this minute.
pub(super) fn known(ctx: &Ctx, piece: &Piece) -> bool {
    let who = ctx.who;
    if piece.with_ally && who.alone {
        let size = size::of_piece(ctx, piece);
        ctx.note(|| LeftOut::new(&piece.name, "what takes an ally beside the owner", Why::NoAlly, size));
        return false;
    }
    piece.conditions.iter().all(|condition| match condition {
        Condition::UsesMana => who.uses_mana,
        Condition::Manaless => !who.uses_mana,
        Condition::MinLevel(level) => who.level >= *level,
        Condition::AfterMinutes(minutes) => who.minute >= *minutes,
        Condition::AfterDash(_) => who.casts.dashing != 0,
        Condition::ImmobilizingAbility => who.casts.immobilizing != 0,
        Condition::InRiver | Condition::TargetDiesWithin(_) => {
            let size = size::of_piece(ctx, piece);
            ctx.note(|| LeftOut::new(&piece.name, format!("{condition:?}"), Why::Conditional, size));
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

/// What it does here. An item's best case is several champions near, which is the ordinary one
/// in a fight of teams: there it stands in for the figure beside it.
pub(super) fn chosen<'p>(ctx: &Ctx, piece: &'p Piece) -> Vec<Cow<'p, Does>> {
    let best = |does: &Does| hit(does).is_some_and(|hit| hit.when == When::AtBest);
    if ctx.who.alone || !piece.effects.iter().any(best) {
        return piece.effects.iter().map(Cow::Borrowed).collect();
    }
    let ordinary = |does: &Does| {
        let of = |other: &Does| std::mem::discriminant(other) == std::mem::discriminant(does);
        !best(does) && piece.effects.iter().any(|other| best(other) && of(other))
    };
    let always = |does: &'p Does| match does {
        Does::Shield { hit, of, seconds, decays } if best(does) => {
            let hit = Hit { when: When::Always, ..hit.clone() };
            Cow::Owned(Does::Shield { hit, of: *of, seconds: *seconds, decays: *decays })
        }
        Does::Hit(hit) if best(does) => Cow::Owned(Does::Hit(Hit { when: When::Always, ..hit.clone() })),
        _ => Cow::Borrowed(does),
    };
    piece.effects.iter().filter(|does| !ordinary(does)).map(always).collect()
}

fn hit(does: &Does) -> Option<&Hit> {
    match does {
        Does::Hit(hit) | Does::Shield { hit, .. } => Some(hit),
        _ => None,
    }
}

/// The units of growth it waits for.
pub(super) fn units(piece: &Piece) -> Option<f64> {
    piece.conditions.iter().find_map(|condition| match condition {
        Condition::AtLeast(units) => Some(*units),
        _ => None,
    })
}

/// What has to be so at that moment of the fight.
pub(super) fn live(piece: &Piece) -> Vec<Live> {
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
    let near = piece.with_ally.then(|| Live::AllyWithin(piece.radius.unwrap_or(guess::FAR)));
    piece.conditions.iter().filter_map(one).chain(near).collect()
}

/// Says what a piece gives only away from fights: a shield is brought into one, the rest is not.
pub(super) fn told_away(ctx: &Ctx, piece: &Piece) {
    let brought = piece.effects.iter().any(|does| matches!(does, Does::Shield { .. }));
    if matches!(piece.trigger, Trigger::OutOfCombat { .. }) && !brought {
        ctx.note(|| LeftOut::new(&piece.name, "what it gives away from fights", Why::OutsideFights, 0.0));
    }
}
