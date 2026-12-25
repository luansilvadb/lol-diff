//! The corrections a complement can make to what was read.

use gamedata::kit::{BoostStat, ControlKind, HitKind, Slot, When};

use super::piece::{At, Gain, Name, Num, Take};

#[derive(Clone, Copy, Debug)]
pub enum Fix {
    When(At, Name, When),
    Count(At, Name, Num),
    Drop(At, Name),
    /// A value of the records the tooltip leaves untagged or the reading missed.
    Add(At, HitKind, Name, When),
    /// The value, times another of the records, once for each stack on the target.
    AddPerStack(At, HitKind, Name, Option<Name>),
    /// The value times a share of the records, landing `count` more times (weaker extra missiles).
    AddWeaker {
        at: At,
        kind: HitKind,
        value: Name,
        share: Name,
        count: u8,
    },
    /// That share of the damage already dealt, as the records hold it (0.25).
    AddShareOfDealt(At, HitKind, Name),
    /// The hit lands once more (a last shot that deals double).
    Again(At, Name),
    /// The tooltip names one hit twice.
    Single(At, Name),
    /// Lands with every attack.
    PerAttack(At, Name),
    /// The whole damage of the next attack, in place of the plain one.
    ReplacesAttack(At, Name),
    /// A percentage of attack damage that every attack deals instead of its own.
    AttackShare(At, Name),
    /// The key is cast `more` times after the first, each one `step` stronger than the one before.
    Ramped {
        at: At,
        value: Name,
        step: Option<Name>,
        more: u8,
    },
    /// The hit lands as many times as that value of each rank says.
    Times(At, Name, Name),
    /// The hit also carries the damage of the attack that sets it off.
    PlusAttack(At, Name),
    /// The hit heals its owner by what it deals.
    Drain(At, Name),
    DropBoost(At, BoostStat),
    /// A bonus the champion always has.
    Grant(Gain),
    Lasts(At, ControlKind, Num),
    /// A formula over the champion's level that is the cooldown of each rank.
    Cooldown(At, Name),
    DropBoosts(At),
    DropControl(At, ControlKind),
    /// A control the tooltip does not mark, lasting that long.
    AddControl(At, ControlKind, Num),
    Conditional(At, ControlKind),
    /// A spell of this key that the champion's records do not place.
    Form(Slot, Name),
    /// Hits read on one ability that belong to another.
    Give(Take, At),
}
