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

/// Which ally a heal, shield or boost goes to. The caster counts only when nobody else is left,
/// except where it says so.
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
    /// Every member of the team in its reach but the caster.
    Others,
}
