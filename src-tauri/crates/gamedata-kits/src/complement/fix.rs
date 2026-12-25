//! The corrections a complement can make to what was read.

use gamedata::kit::{BoostStat, ControlKind, HitKind, Refunded, Resource, Slot, Stat, StateKind, Trigger, When};

use super::values::{At, Gain, Name, Num, Take};

// Some corrections wait for their first champion; the tests of `complement` apply each one.
#[cfg_attr(not(test), allow(dead_code))]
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
    /// A bonus that lasts that long; without a time it is for ever, like `Grant`.
    Boost(Gain, Option<Num>),
    /// The bonus counts once every so many stacks, not once each.
    Per(At, BoostStat, Num),
    /// The bonus holds only on a condition.
    ConditionalBoost(At, BoostStat),
    /// `to` gains this share of the champion's own `from` (its bonus part when `bonus`).
    Convert {
        at: At,
        to: BoostStat,
        from: Stat,
        bonus: bool,
        share: Num,
    },
    State(At, StateKind, Option<Num>),
    /// The target loses armor, magic resist or both.
    Shred {
        at: At,
        armor: Option<Name>,
        magic_resist: Option<Name>,
        percent: bool,
        seconds: Num,
    },
    /// `on` gives cooldown of `what` back: the seconds, or the percent of it, a value holds.
    Refund {
        at: At,
        on: Trigger,
        what: Refunded,
        seconds: Option<Name>,
        share: Option<Name>,
    },
    /// The next so many attacks are empowered, for that long.
    Empowers(At, Num, Option<Num>),
    /// How long the same target cannot be affected again.
    TargetCooldown(At, Name),
    /// The hit repeats each so many seconds, for that long.
    Every(At, Name, Num, Option<Num>),
    /// A state the champion does not have, or not from this key alone.
    DropState(At, StateKind),
    DropDash(At),
    /// The champion moves that far; None where the files do not say.
    Dash {
        at: At,
        distance: Option<Num>,
        blink: bool,
    },
    /// The control grows up to that long, with distance or charge.
    UpTo(At, ControlKind, Num),
    /// A slow the tooltip does not mark, in percent.
    AddSlow {
        at: At,
        percent: Name,
        seconds: Num,
    },
    /// A bonus for an ally, not for the champion.
    ToAlly(At, BoostStat),
    /// A bonus that normal use always has.
    CertainBoost(At, BoostStat),
    /// Lands with the next attack, on top of it.
    NextAttack(At, Name),
    /// A bonus of so many percent the tooltip writes in its own words, without a value.
    WrittenBoost {
        at: At,
        stat: BoostStat,
        percent: u8,
        seconds: Option<Num>,
    },
    /// The slow read is as strong as the share of health the target misses, up to that percent.
    SlowByMissingHealth(At, Name),
    /// Bonus attack speed also shortens the cooldown.
    CooldownByAttackSpeed {
        at: At,
        per_bonus: Num,
        at_most: Num,
    },
    /// The hit takes critical strikes.
    Crit(At, Name),
    /// It takes them, but only that share (0..1) of what they add to an attack.
    CritWeight(At, Name, Num),
    /// The hit applies on-hit effects.
    OnHit(At, Name),
    /// The hit times that number.
    Scale(At, Name, Num),
    /// All at once, not over a time the tooltip gives for something else.
    Instantly(At, Name),
    /// Lands `base` times, and once more for each `per` of bonus attack speed (0.4: 40%).
    MoreByAttackSpeed {
        at: At,
        value: Name,
        base: Num,
        per: Num,
    },
    /// The hit grows by up to `most` of itself with the health missing (of the target, or the
    /// champion's own), all of it once `full` (0..1) of the maximum is missing.
    ByMissingHealth {
        at: At,
        value: Name,
        target: bool,
        most: Num,
        full: Num,
    },
    /// The hit is that value of the ultimate, by the rank it has at each champion level.
    ByUltimate {
        at: At,
        hit: Name,
        value: Name,
    },
    /// The same for a bonus, shown in percent.
    BoostByUltimate {
        at: At,
        stat: BoostStat,
        value: Name,
    },
    /// The records time the animation, not what the champion waits (a cast without a pause, a
    /// channel).
    CastTime(At, Num),
    /// How much a slow takes, in percent.
    Strength(At, ControlKind, Name),
    /// The cooldown of each rank, as the records hold it.
    CooldownByRank(At, Name),
    /// One more thing that gives cooldown back, beside those already there.
    AlsoRefund {
        at: At,
        on: Trigger,
        what: Refunded,
        seconds: Option<Name>,
        share: Option<Name>,
    },
    /// The whole cooldown comes back.
    Renewed(At, Trigger),
    /// The bonus an ally gets is the champion's too.
    SelfToo(At, BoostStat),
    /// What the reading left open under that name is said by another piece.
    Explained(At, Name),
    /// `low` grows into `high` with the health missing, all the way once `full` (0..1) is gone.
    GrowsTo {
        at: At,
        low: Name,
        high: Name,
        target: bool,
        full: Num,
    },
    /// The figure is the hit at its best; normal use deals that share of it.
    UsuallyLess(At, Name, Num),
    /// How much a slow takes, by the rank the ultimate has at each champion level.
    StrengthByUltimate(At, ControlKind, Name),
    /// A bonus each point put in `to` adds once more.
    PerPoint {
        to: At,
        gain: Gain,
    },
    /// Lands as often as the champion attacks, for that long.
    AtAttackSpeed(At, Name, Num),
    /// `held` uses side by side, each with that cooldown of its own (one for each direction).
    SideBySide {
        at: At,
        held: Num,
        each: Name,
    },
    /// The hit does not apply on-hit effects.
    NoOnHit(At, Name),
    /// The bonus grows evenly with the health the champion is missing.
    BoostByMissingHealth(At, BoostStat),
    /// The hit gains `each` for every `every` of the `Counter` of that name.
    PerCount {
        at: At,
        value: Name,
        counter: Name,
        each: Name,
        every: Name,
    },
    /// The attack the hit lands with is its own, cannot be a critical strike, and deals that share
    /// (in percent) as true damage.
    PartlyTrue {
        at: At,
        value: Name,
        share: Name,
    },
    /// Spread over that long.
    Over(At, Name, Num),
    /// A state that lasts as long as the value of each rank says.
    StateFor(At, StateKind, Num),
    /// The control lasts that value, by rank or champion level.
    LastsBy(At, ControlKind, Name),
    /// The hit deals no less and no more than those values.
    Bounded {
        at: At,
        value: Name,
        least: Option<Name>,
        most: Option<Name>,
    },
    /// Everything the ability deals grows with the ultimate's rank, not with one of its own.
    FollowsUltimate(At),
    /// Bonus health turns into one `to` for each `per` of it, and is no health any more.
    HealthBecomes {
        at: At,
        to: BoostStat,
        per: Num,
    },
    /// `on` gives back that share (in percent) of the whole cooldown, not of what is left of it.
    RefundOfWhole {
        at: At,
        on: Trigger,
        share: Name,
    },
    /// Keys that do not make the champion stop: the records time their animation.
    NoCast(&'static [At]),
    /// Keys whose records give no cast time, which the game then takes as half a second.
    DefaultCast(&'static [At]),
    /// The bonus grows with the health the champion is missing, all of it once `full` (0..1) of the
    /// maximum is gone.
    BoostFullAt {
        at: At,
        stat: BoostStat,
        full: Num,
    },
    /// The control lasts as long as the hit of that name goes on.
    AsLongAs(At, ControlKind, Name),
    /// How long a bonus already read lasts.
    BoostLasts(At, BoostStat, Num),
    /// How long what the target loses is gone.
    ShredLasts(At, Num),
    /// The bonus is that share of the champion's own stat.
    OfOwn(At, BoostStat, Stat),
    /// The share of health the hit is counted on is the target's.
    OfTarget(At, Name),
    /// The champion has no mana: the resource the hit grows with is worth that much when used.
    ResourceIs(At, Name, Num),
    /// The hit lands once more with the next attack, in place of its damage.
    AgainByAttack(At, Name),
    /// The same hit as another kind of damage.
    AsKind {
        at: At,
        value: Name,
        kind: HitKind,
        when: When,
    },
    /// Every attack also deals that share (in percent) of its own damage.
    AddShareOfAttack(At, HitKind, Name),
    /// The key gets seconds of its cooldown back, a number the tooltip writes in words.
    GivenBack(At, Trigger, Num),
    /// An attack gives the key `critical` seconds back when it is a critical strike, `plain` (or
    /// nothing) when it is not: what attacks give on average.
    GivenBackByCrit {
        at: At,
        plain: Option<Name>,
        critical: Name,
    },
    /// A control that normal use always has.
    Certain(At, ControlKind),
    /// `of` keeps only what it deals beyond `over`, so that the two add up.
    OnlyMore {
        at: At,
        of: Name,
        over: Name,
    },
    /// Each of `shots` deals the hit once for every one before it: none, one, two and so on.
    OncePerEarlier {
        at: At,
        value: Name,
        shots: Name,
    },
    /// The ability heals for that percent, which the tooltip writes in words, of what it deals.
    HealsDealt(At, u8),
    /// A critical attack also deals that share (in percent) of its whole damage as `kind`.
    AddOnCrit {
        at: At,
        kind: HitKind,
        share: Name,
    },
    /// The second hit lands when the first one does.
    Alike(At, Name, Name),
    /// The key is aimed as that spell of its own: how far, how fast, at what.
    AimedAs(At, At),
    /// So many percent of a stat, of the target's own when `target`.
    AddShareOf {
        at: At,
        kind: HitKind,
        value: Name,
        of: Stat,
        target: bool,
    },
    /// What an attack that is always a critical strike deals beyond the average one, under a name
    /// of its own; `weight` (0..1) is what the champion's critical strikes keep of the multiplier.
    SureCrit {
        at: At,
        name: Name,
        weight: Num,
    },
    /// The base attack speed grows by that much per level, and nothing else raises it.
    OwnPace(At, Name),
    /// The attacks are ranged and reach that far, which the champion's record does not say.
    Shoots(u16),
    /// That share (0..1) of the hit is dealt as `kind` instead.
    SplitKind {
        at: At,
        value: Name,
        share: Num,
        kind: HitKind,
    },
    /// A hit already on the sheet also lands with this key, `count` times; with `share` (0..1), only
    /// that much of it, under the name of the share.
    AddPartOf {
        at: At,
        of: Take,
        share: Option<Name>,
        count: Num,
        kind: Option<HitKind>,
    },
    /// `PlusAttack` with the attack's critical strikes, which leave the hit's own damage alone.
    PlusCritAttack(At, Name),
    /// `on` gives back so many percent of what is left of the cooldown, written in words.
    WrittenRefund {
        at: At,
        on: Trigger,
        percent: u8,
    },
    DropRefunds(At),
    /// A channel that has no end at some ranks: one as long as at the first, and at those ranks the
    /// next follows at once.
    Endless(At, Name),
    /// How many points the key takes, where the files list fewer.
    Points(At, u8),
    /// The hit times that value of the ultimate, in percent, by the rank it has at each level.
    TimesByUltimate {
        at: At,
        value: Name,
        share: Name,
    },
    /// On a condition (`Empower`) everything the key does to health lands once more: it is cast
    /// twice.
    CastTwice(At),
    /// What the ability is paid with, where the records say another.
    Pays(At, Resource),
    /// It costs a whole gauge, and is ready again once that much a second has filled it.
    FillsUp {
        at: At,
        whole: Name,
        per_second: Name,
    },
    /// The hit is that much for each such share (0..1) of the champion's own health missing.
    ForEachMissing {
        at: At,
        value: Name,
        each: Name,
    },
    /// The hit is only there from the champion level that value holds.
    HitFromLevel(At, Name, Name),
    /// The champion's attacks reach that far from those levels on: (level, whole range).
    ReachByLevel(At, &'static [(Name, Name)]),
    /// Seconds to get a charge back, by rank.
    RechargeByRank(At, Name),
    /// The hit cannot be a critical strike.
    NoCrit(At, Name),
    /// The key as it is in a form of the champion, a copy to correct under the name "Form/Q".
    Variant(At, Name),
}
