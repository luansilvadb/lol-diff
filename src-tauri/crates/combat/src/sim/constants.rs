//! The model's own choices (not game rules). Each one trades fidelity for a smooth, stable answer.

/// Largest team.
pub(crate) const MAX_SIDE: usize = 5;
pub(crate) const MAX_UNITS: usize = 2 * MAX_SIDE;
/// Most abilities and actives one fighter can bring.
pub const MAX_CASTS: usize = 12;
/// Most triggered effects beside them. Nothing is laid out by it, so having few costs no more.
pub const MAX_TRIGGERED: usize = 24;

/// Seconds one use takes to come out, which keeps even an instant burst continuous. Nothing comes
/// back faster either.
pub(crate) const WINDOW: f64 = 1.0;

/// Seconds that someone fights before being out of it for a while, in a fight large enough for that.
/// What comes back sooner than that comes back during them and gains little from the time in between.
/// Read off who hurt whom in real fights of three or more, where 3 to 20 are nearly as good.
pub(crate) const STINT: f64 = 8.0;

/// Distance over which an attack goes from in range to out of range.
pub(crate) const REACH_BAND: f64 = 100.0;

/// Part of the attention on enemies out of reach that goes to the ones within it. The rest is
/// time lost looking for an opening. Little of it, or whoever backs off from the ones after it only
/// hands them its team: real fights say legs are worth more than that, not less.
pub(crate) const REGROUP: f64 = 0.25;
/// Range advantage from which a fighter kites in full; below it, only partly.
pub(crate) const OUTRANGE_BAND: f64 = 200.0;
/// Farthest a fighter can back off: walls, towers and the objective.
pub(crate) const LEASH: f64 = 1200.0;
/// Speed at which a team comes together to the fight.
pub(crate) const WALK: f64 = 340.0;

/// Seconds a heal waits for health to be missing before it is wasted. Healing used only as it is
/// needed comes out the same however long a step is.
pub(crate) const HEAL_WAIT: f64 = 8.0;
/// Share of health in unused heals and shields from which no more are cast on someone.
pub(crate) const COVERED: f64 = 0.2;

/// Share of its walk to the others that someone with an enemy in reach gives up: what a front line
/// is worth to whoever stands behind it. Not a knob: in the facts of a match it cannot be told
/// from how much attention a back liner draws, which is one.
pub(crate) const HOLD: f64 = 0.7;
/// How much people turn to whoever hurts: attention goes with this power of the threat. Not a
/// knob: who hurts most is also who is watched and protected most, and only the sum of the two is
/// ever seen.
pub(crate) const FOCUS_THREAT: f64 = 0.25;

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
