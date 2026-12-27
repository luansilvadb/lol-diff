//! How far what throws an enemy moves it, besides holding it meanwhile.

use combat::{Aim, Formula, Packet, PacketEffect};
use gamedata::kit::{Ability, ControlKind};

use super::boost;
use crate::guess;

/// A pull brings whom it catches all the way; a push has a length of its own. Where a key does either
/// (Thresh E) the player pulls, which is what lets the others reach.
pub(super) fn thrown(sheet: &Ability) -> Option<Packet> {
    let does = |kind| sheet.controls.iter().any(|control| control.kind == kind && !control.conditional);
    let (effect, length) = if does(ControlKind::Pull) {
        (PacketEffect::Pull, sheet.range.unwrap_or(0.0).min(guess::FAR))
    } else if does(ControlKind::KnockBack) {
        (PacketEffect::Push, guess::PUSHED)
    } else {
        return None;
    };
    Some(boost::packet(effect, Formula::flat(length), Aim::Enemy))
}
