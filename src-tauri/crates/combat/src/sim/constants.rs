//! The model's own choices (not game rules). Each one trades fidelity for a smooth, stable answer.

/// Largest team.
pub(crate) const MAX_SIDE: usize = 5;
pub(crate) const MAX_UNITS: usize = 2 * MAX_SIDE;
/// Most abilities and actives one fighter can bring, and most triggered effects beside them.
pub(crate) const MAX_CASTS: usize = 12;

/// Distance over which an attack goes from in range to out of range.
pub(crate) const REACH_BAND: f64 = 100.0;

/// Speed left to whoever backs off while still attacking.
pub(crate) const KITE_SPEED: f64 = 0.55;
/// Range advantage from which a fighter kites in full; below it, only partly.
pub(crate) const OUTRANGE_BAND: f64 = 200.0;
/// Farthest a fighter can back off: walls, towers and the objective.
pub(crate) const LEASH: f64 = 1200.0;
/// Walking speed assumed of whoever only closes in to reach from farther than its foe.
pub(crate) const WALK: f64 = 340.0;

/// Share of its walk to the others that someone with an enemy in reach gives up: what a front
/// line is worth to whoever stands behind it.
pub(crate) const HOLD: f64 = 0.3;

/// Seconds a heal waits for health to be missing before it is wasted. Healing used only as it is
/// needed comes out the same however long a step is.
pub(crate) const HEAL_WAIT: f64 = 8.0;
/// Share of health in unused heals and shields from which no more are cast on someone.
pub(crate) const COVERED: f64 = 0.2;

/// Attention a back liner draws against a front liner's 1, from a ranged and from a melee attacker.
pub(crate) const BACK_FOCUS_RANGED: f64 = 0.5;
pub(crate) const BACK_FOCUS_MELEE: f64 = 0.35;
/// Health share below which a fighter draws less and less attention.
pub(crate) const FOCUS_FADE: f64 = 0.2;

/// Share of its output a fighter of a full team loses as its health runs out. It is not all of it:
/// a death that silenced a fighter at once would feed on itself (the square law), and near-even
/// fights would swing by seconds on a single point of health. In a duel nothing is lost.
pub(crate) const LOST_OUTPUT: f64 = 0.75;

/// Share of full health that steadies the estimate of how long someone about to fall will last.
pub(crate) const LAST_BREATH: f64 = 0.08;

/// Damage is amplified below a target's share of health over a band this wide.
pub(crate) const CONDITION_BAND: f64 = 0.1;

/// Where the fight stops being simulated and what is left is read off.
pub(crate) const HORIZON: f64 = 30.0;
