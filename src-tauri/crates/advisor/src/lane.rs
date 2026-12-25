//! The position a player plays, which decides income, growth pace and which fights matter.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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

    pub(crate) fn index(self) -> usize {
        match self {
            Lane::Top => 0,
            Lane::Jungle => 1,
            Lane::Middle => 2,
            Lane::Bottom => 3,
            Lane::Support => 4,
        }
    }
}
