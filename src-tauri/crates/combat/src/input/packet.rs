use super::Formula;

/// One thing an ability does: a quantity, how it arrives and on whom.
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Packet {
    pub effect: PacketEffect,
    /// The damage, the heal, the shield, the stat gained or the share of resistance removed.
    pub amount: Formula,
    pub delivery: Delivery,
    pub aim: Aim,
    /// Scales with critical strikes by the attack's average multiplier.
    pub crit: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum PacketEffect {
    Damage(DamageType),
    Heal,
    /// Lasts for `seconds`, fading evenly over them.
    Shield {
        seconds: f64,
        magic_only: bool,
    },
    /// Raises a stat of the caster or of allies for `seconds`.
    Boost {
        stat: BoostStat,
        seconds: f64,
    },
    /// Removes a share of an enemy's resistance for `seconds`.
    Reduction {
        stat: Resist,
        seconds: f64,
    },
    /// A state of the caster or of allies; `amount` is not read.
    State {
        kind: StateKind,
        seconds: f64,
    },
}

/// Amounts are shares for attack speed, move speed and damage, flat for the rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd)]
pub enum BoostStat {
    AttackDamage,
    AbilityPower,
    AttackSpeed,
    MoveSpeed,
    Armor,
    MagicResist,
    DamageReduction,
    /// Extra share of damage dealt.
    Damage,
    AttackRange,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd)]
pub enum Resist {
    Armor,
    MagicResist,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd)]
pub enum StateKind {
    /// Takes no damage.
    Invulnerable,
    /// Cannot be chosen or hit.
    Untargetable,
    CcImmune,
    /// Cancels the next enemy ability that lands.
    SpellShield,
    /// Cannot die while it lasts.
    Undying,
    /// Untargetable and unable to act.
    Stasis,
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

/// Which ally a heal, shield or boost goes to. The caster counts only when nobody else is left,
/// except for `All`, which includes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd)]
pub enum AllyPick {
    /// The one that deals the most damage.
    Strongest,
    Weakest,
    /// The one missing the largest share of its health.
    Neediest,
    /// Every member of the team.
    All,
}
