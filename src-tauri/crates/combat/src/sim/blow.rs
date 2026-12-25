use crate::model::cast::Cast;

/// How damage arrives: what only basic attacks meet, and whether it could have gone elsewhere.
#[derive(Clone, Copy)]
pub(crate) struct Blow {
    pub attack: bool,
    /// Lands where it lands: areas and damage over time do not move on when a target falls,
    /// while whoever was hitting it with attacks or a chosen target turns to someone else.
    pub stays: bool,
}

impl Blow {
    pub const ATTACK: Self = Self {
        attack: true,
        stays: false,
    };
    pub const AIMED: Self = Self {
        attack: false,
        stays: false,
    };
    pub const STAYS: Self = Self {
        attack: false,
        stays: true,
    };

    pub fn of(cast: &Cast) -> Self {
        if cast.area > 1.0 {
            Self::STAYS
        } else {
            Self::AIMED
        }
    }

    pub fn staying(self) -> Self {
        Self {
            stays: true,
            ..self
        }
    }
}
