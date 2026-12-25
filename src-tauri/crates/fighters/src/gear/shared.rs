//! What a second owner of the same thing on one team adds less of, or nothing.

use combat::Shared;
use gamedata::gear::{Effect as Does, Piece, Shared as Sheet};
use gamedata::kit::HitKind;

use super::size;
use crate::context::Ctx;
use crate::guess;
use crate::left_out::{LeftOut, Why};

/// The simulator's rule for the heals and shields of these pieces, where they have one.
pub(super) fn rule<'p>(mut pieces: impl Iterator<Item = &'p Piece>) -> Option<Shared> {
    pieces.find_map(|piece| {
        let Sheet { seconds, share } = piece.shared?;
        let seconds = seconds.unwrap_or(guess::WHOLE_FIGHT);
        piece.effects.iter().any(helps).then(|| Shared { group: group(&piece.name), seconds, share })
    })
}

/// The same number for the same name, in whoever's hands: 32-bit FNV-1a.
fn group(name: &str) -> u32 {
    name.bytes().fold(0x811c_9dc5, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193))
}

fn helps(does: &Does) -> bool {
    match does {
        Does::Shield { .. } => true,
        Does::Hit(hit) => matches!(hit.kind, HitKind::Heal | HitKind::Shield),
        Does::Delayed { effects, .. } | Does::Lasting { effects, .. } => effects.iter().any(helps),
        _ => false,
    }
}

/// Everything else a second owner adds in full there, with how much too much it is.
pub(super) fn told(ctx: &Ctx, piece: &Piece) {
    let Some(Sheet { share, .. }) = piece.shared.filter(|_| !ctx.who.alone) else { return };
    for does in piece.effects.iter().filter(|does| adds_up(does)) {
        let much = size::quietly(ctx, || size::of(ctx, does)) * (1.0 - share);
        if much > 0.0 {
            let what = "a second owner's adds up with the first's";
            ctx.note(|| LeftOut::new(&piece.name, what, Why::NoWord, much));
        }
    }
}

/// Whether the simulator sums it over owners. Of cuts to shields and healing, and of flat ones to
/// resistances, it keeps the strongest by itself.
fn adds_up(does: &Does) -> bool {
    match does {
        Does::ShieldBreak { .. } | Does::Grievous { .. } => false,
        Does::Shred(shred) => shred.percent,
        _ => !helps(does),
    }
}
