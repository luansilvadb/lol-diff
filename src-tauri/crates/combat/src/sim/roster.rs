use std::ops::Range;

use super::chance::Quarters;
use super::constants::STINT;
use crate::input::Tag;
use crate::model::modifier::Mod;
use crate::model::unit::{Pool, Unit};
use crate::tuning::Tuning;

/// Both teams, which do not change during the fight. The fighters of side A come first.
pub(crate) struct Roster {
    pub units: Vec<Unit>,
    /// The temporary attribute changes any cast of the fight can put on someone.
    pub mods: Vec<Mod>,
    /// Those of them that two allies put and share.
    pub pools: Vec<Pool>,
    /// Those of `mods` that are a tag, by position.
    pub tags: Vec<(usize, Tag)>,
    /// Whether anything makes the next hits on someone do less, or counts the hits of allies.
    pub guarded: bool,
    pub shares_hits: bool,
    /// Whether anyone ever has a spell shield.
    pub veiled: bool,
    /// Whether anyone can be out of the reach of some enemies and not of others.
    pub secludes: bool,
    pub split: usize,
    pub tuning: Tuning,
    /// Seconds that go by for each one that someone in the fight spends fighting.
    pub stretch: f64,
    /// Of the others an area could get, how many are there to be hit by it.
    pub crowd: f64,
    /// What someone who leaves the fight with nothing left costs, in deaths.
    pub close_call: f64,
    /// How sharp the curve of deaths of each side is: `chance::sharpness`.
    pub sharp: [Quarters; 2],
}

impl Roster {
    /// Uses regained for each second spent fighting, of what regains `pace` a second by the clock.
    /// While out of it people get back the `stored` uses at most, however long they stay there.
    #[inline]
    pub fn regained(&self, pace: f64, stored: f64) -> f64 {
        (pace + stored / STINT).min(pace * self.stretch)
    }

    #[inline]
    pub fn side(&self, i: usize) -> usize {
        usize::from(i >= self.split)
    }

    #[inline]
    pub fn team(&self, side: usize) -> Range<usize> {
        if side == 0 {
            0..self.split
        } else {
            self.split..self.units.len()
        }
    }

    #[inline]
    pub fn foes(&self, i: usize) -> Range<usize> {
        self.team(1 - self.side(i))
    }

    /// Index of a fighter inside its own team.
    #[inline]
    pub fn local(&self, i: usize) -> usize {
        i - self.team(self.side(i)).start
    }
}
