//! What sets a triggered effect off.

use super::{Against, Counted};

/// The moment an `Effect::Triggered` goes off. Its ability's `cooldown` limits how often; with no
/// cooldown it goes off every time (and at most once a second for what is a state rather than an
/// event: being hurt, controlled, low).
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum Event {
    /// Once, as the fight starts.
    Start,
    /// Over and over, each time the cooldown allows.
    Every,
    /// Attacks or casts landing on an enemy; what it does lands on the same enemies.
    Counted(Counted),
    /// Casting the abilities in the mask, whether or not they land.
    Cast(u16),
    /// Taking damage: any, from basic attacks or magic only.
    Hurt(Against),
    /// Slowing or immobilizing an enemy.
    Impair,
    /// Immobilizing an enemy (stun, airborne, root).
    Immobilize,
    /// Being stunned or knocked up.
    Controlled,
    /// Healing or shielding an ally.
    Support,
    /// Gaining a shield.
    Shielded,
    /// An enemy dying.
    Takedown,
    /// The holder's share of health is below this.
    HealthBelow(f64),
    /// Energy builds with attacks and time (moving); a full bar goes off on the next attack.
    Energized { per_attack: f64, per_second: f64 },
    /// Dealing damage worth this share of an enemy's maximum health.
    HealthDealt { share: f64 },
}
