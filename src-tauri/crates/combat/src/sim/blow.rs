//! How damage arrives, and what of it finds someone else once whoever it was for is gone.

use super::aim::Aim;
use super::constants::MAX_SIDE;
use super::smooth::Bounds;
use crate::model::cast::Cast;

/// The part of what lands on each enemy that finds no one else once that one is gone.
type Stays = [f64; MAX_SIDE];

/// How damage arrives: what only basic attacks meet, and whether it could have gone elsewhere.
#[derive(Clone, Copy)]
pub(crate) struct Blow<'a> {
    pub attack: bool,
    /// Share of its physical damage that life steal reads, for what is no basic attack.
    pub steals: f64,
    /// Nothing of attacks and of a chosen target: they turn to someone else.
    pub stays: Option<&'a Stays>,
}

impl<'a> Blow<'a> {
    pub const ATTACK: Self = Self {
        attack: true,
        steals: 0.0,
        stays: None,
    };
    pub const AIMED: Self = Self {
        attack: false,
        steals: 0.0,
        stays: None,
    };
    /// What goes on over time, or around someone, is lost with whoever it was on.
    pub const STAYS: Self = Self {
        attack: false,
        steals: 0.0,
        stays: Some(&[1.0; MAX_SIDE]),
    };

    /// An ability, `kept` being what `kept` tells of it.
    pub fn of(kept: &'a Option<Stays>) -> Self {
        Self {
            attack: false,
            steals: 0.0,
            stays: kept.as_ref(),
        }
    }

    /// The same, applying `share` of the life steal.
    pub fn stealing(self, share: f64) -> Self {
        Self {
            steals: share,
            ..self
        }
    }

    pub fn staying(self) -> Self {
        Self {
            attack: self.attack,
            steals: 0.0,
            ..Self::STAYS
        }
    }
}

/// An area is aimed at someone too, and only gets one fewer of the others when it had room for all
/// of them. `crowd` is how many times it lands on each of the others: see `spread`.
#[inline]
pub(crate) fn kept(cast: &Cast, aim: &Aim, crowd: f64) -> Option<Stays> {
    if cast.area > 1.0 && cast.area + 1.0 > aim.foes {
        area(cast.area - 1.0, aim, crowd)
    } else {
        None
    }
}

fn area(room: f64, aim: &Aim, crowd: f64) -> Option<Stays> {
    let mut stays = [0.0; MAX_SIDE];
    let mut others = 0.0;
    for (k, beside) in stays.iter_mut().enumerate().take(aim.count) {
        *beside = aim.present(k) - aim.share[k];
        others += aim.caught[k] * *beside;
    }
    let got = room.at_most(others);
    let lost = crowd * (got + 2.0 - aim.foes);
    if got <= 0.0 || lost <= 0.0 {
        return None;
    }
    let each = crowd * got / others;
    for (k, stays) in stays.iter_mut().enumerate().take(aim.count) {
        *stays = lost / (aim.share[k] + each * *stays).at_least(lost);
    }
    Some(stays)
}
