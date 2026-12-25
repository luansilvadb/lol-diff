use super::constants::MAX_SIDE;

/// What changes on a fighter from step to step (abilities and stacks keep their own).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct State {
    pub health: f64,
    /// Position on the line the fight happens on; side A starts below zero.
    pub x: f64,
    pub start_x: f64,
    /// Movement per second during the last step, to tell where the fighter is heading.
    pub velocity: f64,
    pub mana: f64,
    /// Health regained per second during the last step, to size up what a target can still take.
    pub healing: f64,
    /// Shields by the ally that gave them, so the right one gets the credit.
    pub shield: [f64; MAX_SIDE],
    pub shield_left: f64,
    pub stun: f64,
    pub root: f64,
    pub silence: f64,
    pub slow_left: f64,
    pub slow_share: f64,
    pub wounded_left: f64,
    /// Shred stacks each enemy put here.
    pub shred: [f64; MAX_SIDE],
    pub stasis_left: f64,
    pub revive_left: f64,
    /// Health that returns when `revive_left` runs out.
    pub revive_health: f64,
}
