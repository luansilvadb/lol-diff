//! The position a player plays, which decides income, growth pace and which fights matter.

use serde::{Deserialize, Serialize};

/// Written as `gamedata::ROLES` names it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Lane {
    Top,
    Jungle,
    #[default]
    Middle,
    Bottom,
    Support,
}

impl Lane {
    /// Reads one of `gamedata::ROLES`; the client names others now and then.
    pub fn from_role(role: &str) -> Option<Lane> {
        match role {
            "TOP" => Some(Lane::Top),
            "JUNGLE" => Some(Lane::Jungle),
            "MIDDLE" => Some(Lane::Middle),
            "BOTTOM" => Some(Lane::Bottom),
            "SUPPORT" => Some(Lane::Support),
            _ => None,
        }
    }

    /// Its own of five things kept in the order top, jungle, middle, bottom, support.
    pub fn of<T>(self, [top, jungle, middle, bottom, support]: &[T; 5]) -> &T {
        match self {
            Lane::Top => top,
            Lane::Jungle => jungle,
            Lane::Middle => middle,
            Lane::Bottom => bottom,
            Lane::Support => support,
        }
    }
}
