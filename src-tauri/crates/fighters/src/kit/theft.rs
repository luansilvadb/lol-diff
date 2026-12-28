//! Ultimates that an enemy may take a copy of, and the key that takes it.

use combat::Theft;
use gamedata::kit::{Kit, Mechanic, Slot};

use crate::guess;

/// What `slot` offers an enemy: an ultimate that turns its owner into something else stays with them.
pub(super) fn offered(kit: &Kit, slot: Slot) -> Theft {
    let turns = |mechanic: &Mechanic| matches!(mechanic, Mechanic::Transform { slot: Some(Slot::R), .. });
    if slot == Slot::R && !kit.mechanics.iter().any(turns) {
        Theft::Takeable
    } else {
        Theft::None
    }
}

pub(super) fn hijack(per_attack_damage: f64, per_bonus_attack_damage: f64, out: &mut combat::Ability) {
    out.theft = Theft::Hijack { per_attack_damage, per_bonus_attack_damage };
    // He has to take it first, and does not always have it: it is there as often as one that takes
    // that much longer to come back.
    out.cooldown /= guess::HIJACKED_IN_HAND;
}
