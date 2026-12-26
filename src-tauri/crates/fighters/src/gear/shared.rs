//! What a second owner of the same thing on one team adds less of, or nothing.

use combat::Shared;
use gamedata::gear::{Effect as Does, Piece, Shared as Sheet, Trigger};
use gamedata::kit::{Hit, Timing};

use super::size;
use crate::context::Ctx;
use crate::formula::number;
use crate::guess;
use crate::left_out::{LeftOut, Why};

/// The simulator's rule for what these pieces do, where they have one.
pub(super) fn rule<'p>(ctx: &Ctx, mut pieces: impl Iterator<Item = &'p Piece>) -> Option<Shared> {
    pieces.find_map(|piece| {
        let Sheet { seconds, share } = piece.shared?;
        // Without a time of its own, for as long as the first one's holds.
        let holds = || piece.effects.iter().filter_map(|does| holds(ctx, does)).reduce(f64::max);
        let seconds = seconds.or_else(holds).unwrap_or(guess::WHOLE_FIGHT);
        Some(Shared { group: group(&piece.name), seconds, share })
    })
}

/// The group two owners fill the same stacks in, where they do.
pub(super) fn stacks(piece: &Piece) -> Option<u32> {
    piece.shared.map(|_| group(&piece.name))
}

/// The number by which the pieces of one name that wait as long wait together: a rune that does one
/// thing or another by how far the target is, or that either of two things sets off, still does it
/// only once.
pub(super) fn wait(piece: &Piece, pieces: &[&Piece]) -> Option<u32> {
    let twin = |other: &&&Piece| {
        let apart = other.trigger != piece.trigger || other.conditions != piece.conditions;
        apart && other.cooldown == piece.cooldown
    };
    let waits = piece.cooldown.is_some() && pieces.iter().any(|other| twin(&other));
    waits.then(|| group(&piece.name))
}

/// How long what it does stays on whoever it lands on.
fn holds(ctx: &Ctx, does: &Does) -> Option<f64> {
    match does {
        Does::Boost(raised) => raised.duration.as_ref().map(|given| number(ctx, given, 1)),
        Does::Grant(given) => given.seconds,
        Does::Expose(more) | Does::Amplify(more) => more.seconds,
        Does::Weaken { seconds, .. } => *seconds,
        Does::ShieldBreak { seconds, .. } | Does::Grievous { seconds, .. } | Does::Lasting { seconds, .. } => {
            Some(*seconds)
        }
        Does::Shred(shred) => Some(shred.seconds),
        Does::Hit(hit) => match &hit.timing {
            Timing::Over(seconds) | Timing::Every { seconds: Some(seconds), .. } => Some(number(ctx, seconds, 1)),
            _ => None,
        },
        _ => None,
    }
}

/// The same number for the same name, in whoever's hands: 32-bit FNV-1a.
fn group(name: &str) -> u32 {
    name.bytes().fold(0x811c_9dc5, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193))
}

/// What a second owner adds in full there, with how much too much it is.
pub(super) fn told(ctx: &Ctx, piece: &Piece) {
    let Some(Sheet { share, .. }) = piece.shared.filter(|_| !ctx.who.alone) else { return };
    for does in piece.effects.iter().filter(|does| lasts_all_fight(piece, does)) {
        let much = size::quietly(ctx, || size::of(ctx, does)) * (1.0 - share);
        if much > 0.0 {
            let what = "a second owner's adds up with the first's";
            ctx.note(|| LeftOut::new(&piece.name, what, Why::NoWord, much));
        }
    }
}

/// Whether it becomes a lasting effect of the fighter, which has no word for who else gives the
/// same: the rule is for what is used or set off.
fn lasts_all_fight(piece: &Piece, does: &Does) -> bool {
    let burns = |hit: &Hit| matches!(hit.timing, Timing::Over(_) | Timing::Every { .. });
    match does {
        Does::Redirect { .. } => true,
        Does::Hit(hit) => matches!(piece.trigger, Trigger::AbilityHit | Trigger::UltimateHit) && burns(hit),
        _ => false,
    }
}
