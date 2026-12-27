//! A key that each hit of its own brings back sooner and makes stronger: what a use of it is on
//! average, from the first of a fight on.

use combat::PacketEffect;
use gamedata::kit::{Kit, Mechanic};

use super::earned;
use super::keys::Key;
use crate::context::Ctx;
use crate::formula::{number, scaled};

/// No cooldown gets shorter than this.
const LEAST_WAIT: f64 = 0.25;

/// Seconds between two uses, haste left out, and the stacks a use finds.
struct Climb {
    wait: f64,
    stacks: f64,
}

/// It starts a fight with no stacks, and each use leaves one for those after it.
fn climb(fight: f64, own: f64, (sooner, max, lasts): (f64, f64, f64), haste: f64) -> Climb {
    let faster = 1.0 + haste / 100.0;
    let (mut gone, mut held, mut uses, mut found) = (0.0, 0.0_f64, 0.0, 0.0);
    while gone < fight * faster {
        let wait = (own - sooner * held).max(LEAST_WAIT);
        (gone, uses, found) = (gone + wait, uses + 1.0, found + held);
        held = if wait / faster > lasts { 0.0 } else { (held + 1.0).min(max) };
    }
    let uses = f64::max(uses, 1.0);
    Climb { wait: if gone > 0.0 { gone / uses } else { own }, stacks: found / uses }
}

fn of(ctx: &Ctx, key: &Key, mechanic: &Mechanic, own: f64) -> Option<(Climb, f64)> {
    let Mechanic::Ramps { slot, max, seconds, sooner, stronger } = mechanic else { return None };
    let fight = combat::Tuning::default().fight_seconds;
    let less = number(ctx, sooner, key.rank);
    let made = climb(fight, own, (less, f64::from(*max), *seconds), earned::haste(ctx, key.slot));
    (*slot == key.slot).then(|| (made, number(ctx, stronger, key.rank)))
}

/// The seconds between two uses of a key whose own cooldown is `own`.
pub(super) fn wait(ctx: &Ctx, key: &Key, mechanic: &Mechanic, own: f64) -> f64 {
    of(ctx, key, mechanic, own).map_or(own, |(climb, _)| climb.wait)
}

/// What the stacks a use finds add to its damage.
pub(super) fn strengthen(ctx: &Ctx, kit: &Kit, key: &Key, out: &mut combat::Ability) {
    let own = super::cooldown::at(&key.sheet.cooldown, key.rank).unwrap_or(0.0);
    for (climb, stronger) in kit.mechanics.iter().filter_map(|mechanic| of(ctx, key, mechanic, own)) {
        for packet in out.packets.iter_mut().filter(|packet| matches!(packet.effect, PacketEffect::Damage(_))) {
            packet.amount = scaled(std::mem::take(&mut packet.amount), 1.0 + stronger * climb.stacks);
        }
    }
}
