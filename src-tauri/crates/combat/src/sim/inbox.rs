use super::constants::MAX_SIDE;

/// Everything aimed at one fighter during a step. All fighters act on the same picture of the
/// world and then receive at once, so no one moves first.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Inbox {
    /// Damage after mitigation, by enemy.
    pub damage: [f64; MAX_SIDE],
    /// The part of `damage` that came from basic attacks, which life steal reads.
    pub attack_damage: [f64; MAX_SIDE],
    /// Damage that resistances and reductions took away.
    pub blocked: f64,
    pub stun: f64,
    pub root: f64,
    pub silence: f64,
    pub slow_seconds: f64,
    /// Sum of `share * seconds` of the slows.
    pub slow_weight: f64,
    pub slow_longest: f64,
    pub wound_seconds: f64,
    pub wound_longest: f64,
    pub shred: [f64; MAX_SIDE],
    /// By the ally that gave them.
    pub heal: [f64; MAX_SIDE],
    pub shield: [f64; MAX_SIDE],
    /// Sum of `amount * seconds` of the shields.
    pub shield_weight: f64,
}
