use super::{Aim, Formula, Tag};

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
    /// Stands for `seconds`, all that is left of it until they are over.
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
    /// Lifts stuns, roots, silences, disarms and slows; `airborne` lifts knock-ups too. Cast while
    /// controlled; `amount` is not read.
    Cleanse {
        airborne: bool,
    },
    /// Cuts the healing of whom it lands on for `seconds`; `amount` is not read.
    Wound {
        seconds: f64,
    },
    /// Takes `amount` points of a resistance away for `seconds`.
    Strip {
        stat: Resist,
        seconds: f64,
    },
    /// The shields whom it lands on gains are `amount` (a share) weaker for `seconds`.
    ShieldBreak {
        seconds: f64,
    },
    /// Gives back `amount` mana.
    Mana,
    /// Gives back cooldown to the abilities in the mask: `amount` seconds, or that share of what
    /// is left.
    Refund {
        abilities: u16,
        share: bool,
    },
    /// The empowered attacks (`Delivery::NextAttacks`) strike critically for `amount` of what a
    /// critical strike deals; one that would anyway also deals `true_bonus` of it as true damage.
    Crit {
        true_bonus: f64,
    },
    /// Moves the caster `amount` units away from the enemies (a blink to get out).
    Retreat,
    /// Moves whom it lands on `amount` units towards the caster's team, or away from it: never past
    /// where each of that team wants the enemy.
    Pull,
    Push,
    /// Takes whom it lands on and the caster out of everybody else's reach for `seconds`; `amount` is
    /// not read.
    Isolate {
        seconds: f64,
    },
    /// Destroys that share of the shields of whom it lands on, one for a blow that always does: less
    /// is what does it in part of its uses. `amount` is not read.
    Shatter {
        share: f64,
    },
    /// Drops the damage `Effect::Defer` still has to deal; `amount` is not read.
    ClearDeferred,
    /// Leaves `tag` on whom it lands on for `seconds`, for whatever reads it: the same fighter or
    /// any ally of it. A new one refreshes it; `amount` is not read.
    Tag {
        tag: Tag,
        seconds: f64,
    },
    /// Each of the next `hits` attacks or abilities that hit whom it is given to does `amount`
    /// less, `at_most` that share of it, for `seconds`. Damage over time neither meets it nor
    /// spends it.
    Guard {
        hits: f64,
        seconds: f64,
        at_most: f64,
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
    /// Bonus health that lasts: raises both health and its maximum; not a shield.
    Health,
    /// Flat movement speed.
    FlatMoveSpeed,
    Lethality,
    /// Shares of armor and magic resistance the attacks and abilities ignore.
    ArmorPen,
    MagicPen,
    MagicPenFlat,
    CritChance,
    /// Added to the multiplier of a critical strike.
    CritDamage,
    LifeSteal,
    Omnivamp,
    AbilityHaste,
    Tenacity,
    SlowResist,
    HealShieldPower,
    HealingReceived,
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
    /// Basic attacks miss.
    Evasive,
    /// Unseen: draws little attention, but area damage still hits.
    Invisible,
    /// What flies at it is stopped: attacks from afar and projectiles, never what is at arm's length.
    Walled,
    /// Out of reach of whoever is farther from it than the plain number its packet has for amount.
    Shrouded,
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
    /// `amount` is added to every basic attack for `seconds`.
    OnAttacks {
        seconds: f64,
    },
}
