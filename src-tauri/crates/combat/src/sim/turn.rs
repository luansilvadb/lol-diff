use super::constants::{MAX_SIDE, MAX_UNITS};
use super::foes::Foes;
use super::inbox::Inbox;
use super::roster::{Board, Roster};
use super::view::Picture;
use crate::model::amount::Gained;

/// What one fighter has at hand while acting.
pub(crate) struct Turn {
    pub i: usize,
    /// Its index inside its own team.
    pub local: usize,
    pub dt: f64,
    /// Share of the step in which it can act (alive, present, not stunned, already reacting).
    pub free: f64,
    pub foes: Foes,
    pub gained: Gained,
    /// Hits landed on each enemy this step, which executes need.
    pub landed: [f64; MAX_SIDE],
    /// Distance its dashes add to this step's movement.
    pub dash: f64,
}

/// The shared side of a step: the fighters, the frozen picture and everyone's mail.
pub(crate) struct Step<'a> {
    pub roster: &'a Roster,
    pub board: &'a mut Board,
    pub picture: &'a Picture,
    pub inbox: &'a mut [Inbox; MAX_UNITS],
    /// Seconds of control each fighter applied this step.
    pub control: &'a mut [f64; MAX_UNITS],
}
