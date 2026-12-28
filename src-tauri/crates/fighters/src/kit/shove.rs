//! How far what throws an enemy moves it, besides holding it meanwhile.

use combat::{Aim, Formula, Packet, PacketEffect};
use gamedata::kit::{Ability, Control, ControlKind, LeapTo};

use super::boost;
use crate::guess;

/// A pull brings whom it catches as far as `reach`; a push has a length of its own. Where a key does
/// either (Thresh E) the player pulls, which is what lets the others reach.
pub(super) fn thrown(controls: &[Control], reach: f64) -> Option<Packet> {
    let does = |kind| controls.iter().any(|control| control.kind == kind && !control.conditional);
    let (effect, length) = if does(ControlKind::Pull) {
        (PacketEffect::Pull, reach.min(guess::FAR))
    } else if does(ControlKind::KnockBack) {
        (PacketEffect::Push, guess::PUSHED)
    } else {
        return None;
    };
    Some(boost::packet(effect, Formula::flat(length), Aim::Enemy))
}

/// How far the pull of a key drags: all of its reach, less what the champion itself goes to meet them.
pub(super) fn drag(sheet: &Ability) -> f64 {
    let onto = sheet.dash.filter(|dash| dash.to == LeapTo::Enemy);
    let met = onto.and_then(|dash| dash.distance).unwrap_or(0.0);
    (sheet.range.unwrap_or(0.0) - met).max(0.0)
}
