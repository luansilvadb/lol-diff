//! Whom a packet goes to.

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum Aim {
    Enemy,
    Caster,
    Ally(AllyPick),
    /// Every enemy within `radius` of the caster, each in full.
    Around {
        radius: f64,
    },
    /// Up to `targets` enemies beside the one hit, each in full.
    Splash {
        targets: f64,
    },
}

/// Which ally a heal, shield or boost goes to. With no other ally left what is for one is lost,
/// except where it says that the caster may have it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd)]
pub enum AllyPick {
    /// The one that deals the most damage.
    Strongest,
    Weakest,
    /// The one missing the largest share of its health.
    Neediest,
    /// Every member of the team in its reach, the caster included.
    All,
    /// The one with the most damage to lose: strong and being hit.
    StrongestInDanger,
    /// `Neediest`, the caster counting like anyone else.
    NeediestOrCaster,
    /// `Strongest`, or the caster when nobody else is left.
    StrongestOrCaster,
    /// `StrongestInDanger`, or the caster when nobody else is left.
    StrongestInDangerOrCaster,
    /// Every member of the team in its reach but the caster.
    Others,
}

impl AllyPick {
    /// Whether the caster has what no other ally is left to have.
    pub(crate) fn or_caster(self) -> bool {
        matches!(
            self,
            Self::NeediestOrCaster | Self::StrongestOrCaster | Self::StrongestInDangerOrCaster
        )
    }
}
