use super::Formula;

/// One thing an ability does: a quantity, how it arrives and on whom.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Packet {
    pub effect: PacketEffect,
    pub amount: Formula,
    pub delivery: Delivery,
    pub aim: Aim,
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum PacketEffect {
    Damage(DamageType),
    Heal,
    /// Lasts for `seconds`, fading evenly over them.
    Shield {
        seconds: f64,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd)]
pub enum DamageType {
    Physical,
    Magic,
    True,
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum Delivery {
    Instant,
    /// `amount` is the total, spread evenly over `seconds`.
    OverTime {
        seconds: f64,
    },
    /// `amount` is added to each of the next `attacks` basic attacks.
    NextAttacks {
        attacks: f64,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum Aim {
    Enemy,
    Caster,
    Ally(AllyPick),
}

/// Which ally a heal or shield goes to. The caster counts only when nobody else is left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd)]
pub enum AllyPick {
    /// The one that deals the most damage.
    Strongest,
    Weakest,
    /// The one missing the largest share of its health.
    Neediest,
}
