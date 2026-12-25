//! When a piece goes off, under which conditions, and whom it touches.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Trigger {
    /// Holds all the time.
    #[default]
    Always,
    /// A basic attack landing.
    Attack,
    /// The first attack within `window` seconds of casting an ability.
    AttackAfterCast {
        window: f64,
    },
    NthAttack {
        every: u8,
    },
    /// The `hits`th separate attack or ability on one champion within `window` seconds.
    NthHit {
        hits: u8,
        window: Option<f64>,
    },
    /// The attack made with a full energy bar, filled by moving and attacking.
    Energized,
    /// The same, which an ability hit can also set off.
    EnergizedOrAbility,
    /// Damage worth this share of the target's maximum health within `window` seconds.
    HealthDealt {
        share: f64,
        window: f64,
    },
    /// An attack or ability damaging a champion.
    Hit,
    AbilityHit,
    UltimateHit,
    Cast,
    UltimateCast,
    /// Any damage dealt to a champion.
    Damage,
    PhysicalDamage,
    /// Magic or true damage.
    MagicDamage,
    DamageTaken,
    PhysicalDamageTaken,
    MagicDamageTaken,
    AttackTaken,
    /// Slowing or immobilizing a champion.
    Impair,
    Immobilize,
    /// Healing or shielding an ally.
    Support,
    /// The owner gaining a shield.
    Shielded,
    /// A kill or assist on a champion.
    Takedown,
    Kill,
    /// The player presses it.
    Active,
    Every {
        seconds: f64,
    },
    /// The owner's health falling below this share.
    LowHealth {
        below: f64,
    },
    /// Damage that would kill the owner.
    Lethal,
    OutOfCombat {
        seconds: f64,
    },
    SummonerCast,
    /// The owner being crowd controlled.
    Controlled,
    /// The owner being immobilized.
    Immobilized,
    /// The ally the piece is tied to damaging a champion.
    AllyDamage,
    /// A basic attack that critically strikes. `Attack` pieces go off on it too.
    CriticalStrike,
    /// The first basic attack of a fight: what was built up walking into it is let go on it.
    OpeningAttack,
    /// Killing a minion or a monster, never a champion.
    UnitKill,
    /// Dealing damage or taking it, whichever comes first.
    DamageDealtOrTaken,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Condition {
    TargetBelow(f64),
    TargetAbove(f64),
    OwnerBelow(f64),
    OwnerAbove(f64),
    TargetWithin(f64),
    TargetBeyond(f64),
    TargetImpaired,
    /// After that many seconds in combat.
    InCombat(f64),
    AfterMinutes(f64),
    MinLevel(u8),
    InRiver,
    /// Within a few seconds of a dash, blink or leaving stealth.
    AfterDash(f64),
    /// After going unseen by enemies for this long.
    Unseen(f64),
    /// The effect's own stacks are full.
    FullStacks,
    /// At least this many units of the effect's growth.
    AtLeast(f64),
    BonusHealthAtLeast(f64),
    /// Only for abilities that immobilize.
    ImmobilizingAbility,
    /// Usable a single time in the whole match.
    OncePerGame,
    /// The summoner spell just cast has at least this cooldown.
    SummonerCooldownAtLeast(f64),
    /// The owner is a champion that has no mana.
    Manaless,
    /// The owner is a champion that has mana.
    UsesMana,
    /// The ability or damage that set the piece off is magic.
    DamageIsMagic,
    /// The target dies within this many seconds of the trigger.
    TargetDiesWithin(f64),
    /// That much damage lands within `window` seconds: `first` at level 1, `last` at level 18.
    DamageWithin {
        first: f64,
        last: f64,
        window: f64,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum On {
    /// The unit that set the piece off.
    #[default]
    Target,
    Owner,
    /// The ally helped.
    Ally,
    /// The owner and the ally helped.
    OwnerAndAlly,
    /// The owner and allies within the piece's radius.
    Allies,
    /// Enemies within the piece's radius of the target, the target left out.
    Splash,
    /// Enemies within the piece's radius of the owner.
    Around,
    /// Every enemy in the area, the target included.
    Area,
}
