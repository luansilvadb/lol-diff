//! The champion's own movement: a way in is distance closed, a way out is distance won.

use combat::{Aim, PacketEffect};
use gamedata::kit::{Ability, Attack, LeapTo};

use super::boost;
use crate::context::Ctx;
use crate::guess;
use crate::left_out::{LeftOut, Why};

/// Puts the movement of `sheet` into `out`, whose range is how far the whole ability reaches.
pub(super) fn put(ctx: &Ctx, from: &str, attack: &Attack, sheet: &Ability, out: &mut combat::Ability) {
    let reach = out.range;
    let Some(leap) = sheet.dash else { return };
    if leap.to == LeapTo::Ally {
        ctx.note(|| LeftOut::new(from, "a dash to an ally", Why::NoWord, leap.distance.unwrap_or(0.0)));
        return;
    }
    let given = leap.distance.filter(|distance| *distance > 0.0);
    if given.is_none() {
        ctx.note(|| LeftOut::new(from, "how far the dash goes", Why::Guessed, guess::DASH));
    }
    let distance = given.unwrap_or(guess::DASH).min(guess::FAR);
    if leap.to == LeapTo::Away {
        let far = combat::Formula::flat(distance);
        out.packets.push(boost::packet(PacketEffect::Retreat, far, Aim::Caster));
        return;
    }
    // Whoever shoots stops at its own distance, which the simulator adds too: onto an enemy it may
    // not leap from farther than the ability reaches.
    let onto_a_target = leap.to == LeapTo::Enemy && attack.ranged && reach > 0.0;
    let most = if onto_a_target { (reach + guess::BODIES - attack.range).max(0.0) } else { distance };
    out.dash = distance.min(most);
    // The sheet's range is where the champion ends up; the simulator adds the dash by itself.
    out.range = (reach - distance).max(0.0);
}
