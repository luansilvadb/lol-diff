//! The model's own choices (not game rules). Each one trades fidelity for a smooth, stable answer.

/// Largest team.
pub(crate) const MAX_SIDE: usize = 5;
pub(crate) const MAX_UNITS: usize = 2 * MAX_SIDE;

/// A fighter below this share of health counts, and acts, proportionally less.
/// Without it a fight decided by one last hit point would jump by whole seconds.
pub(crate) const DYING_BAND: f64 = 0.05;

/// Distance over which an attack goes from in range to out of range.
pub(crate) const REACH_BAND: f64 = 100.0;

/// Health share over which a threshold effect (lifeline, stasis, execute) comes in.
pub(crate) const TRIGGER_BAND: f64 = 0.05;

/// Speed left to whoever backs off while still attacking.
pub(crate) const KITE_SPEED: f64 = 0.55;

/// Farthest a fighter can retreat from where it started: walls, towers and the objective.
pub(crate) const LEASH: f64 = 1200.0;

/// Gap beyond range at which a target weighs a quarter of one in range.
pub(crate) const FOCUS_REACH: f64 = 250.0;

/// Distance at which a target weighs a quarter of one right next to the attacker: the front line
/// takes fire for those behind it.
pub(crate) const FRONT_REACH: f64 = 600.0;

/// Damage per second at which a target's threat counts half as much as it can.
pub(crate) const FOCUS_THREAT: f64 = 150.0;

/// Fastest sustained movement taken for granted when looking half a step ahead.
pub(crate) const TOP_PACE: f64 = 600.0;
