//! The pieces a complement is made of. They name values of the game's records, never numbers of
//! their own, except counts the tooltip writes in words.

use gamedata::kit::{BoostStat, ControlKind, HitKind, Slot, Stat, StateKind, Trigger};

pub use super::fix::Fix;
pub use super::goes::Goes;
pub use super::values::{At, Gain, Name, Num, Take};

#[derive(Clone, Copy, Debug)]
pub enum Piece {
    Fix(Fix),
    Goes(Goes),
    EveryNth {
        counted: &'static [Trigger],
        every: Num,
        hits: &'static [Take],
        per_stack: &'static [Take],
        controls: &'static [(At, ControlKind)],
    },
    Stored {
        counted: &'static [Trigger],
        release: Option<Slot>,
        max: Option<Num>,
        seconds: Option<Num>,
        while_held: &'static [Take],
        first: &'static [Take],
        each: &'static [Take],
        at_max: Option<At>,
    },
    Boomerang {
        slot: Slot,
        held: Num,
        flight: Num,
    },
    AfterCast {
        seconds: Option<Num>,
        hits: &'static [Take],
    },
    Mark {
        applied: &'static [Trigger],
        spent: &'static [Trigger],
        seconds: Option<Num>,
        hits: &'static [Take],
    },
    Recast {
        slot: Slot,
        times: Num,
        seconds: Option<Num>,
        hits: &'static [Take],
    },
    RapidFire {
        slot: Slot,
        per_second: Num,
        seconds: Num,
        on_hit_share: Option<Num>,
        replaces: bool,
        total: Option<(At, Name)>,
    },
    Execute {
        slot: Slot,
        below: Num,
    },
    Stacking {
        counted: &'static [Trigger],
        max: Num,
        seconds: Num,
        boosts_of: Option<At>,
        gains: &'static [Gain],
    },
    Proxy {
        slot: Slot,
        max: Num,
        seconds: Option<Num>,
        /// Seconds between each unit's attacks.
        interval: Option<Num>,
        hits: &'static [Take],
        replaces: bool,
    },
    Echo {
        slot: Slot,
        copied: &'static [Slot],
        seconds: Num,
        hits: &'static [Take],
    },
    Magazine {
        shots: Num,
        reload: Option<Num>,
        last: &'static [Take],
    },
    AttackIs {
        hits: &'static [Take],
    },
    OnCooldown {
        counted: &'static [Trigger],
        cooldown: Num,
        hits: &'static [Take],
    },
    WhileReady {
        slot: Slot,
        hits: &'static [Take],
    },
    Reset {
        applied: &'static [Trigger],
        reset: Slot,
        seconds: Num,
    },
    /// Stacks kept from earlier in the match.
    Counter {
        name: Name,
        /// What the game's formulas call them; the sheet says `name` instead.
        stacks: Option<Name>,
        per: &'static [Trigger],
        max: Option<Num>,
        boosts_of: Option<At>,
        /// Gained once for each stack.
        gains: &'static [Gain],
    },
    /// Left out: the plain rule (chance and damage times 1, nothing from what is past 100%).
    CritRule {
        chance: Option<Num>,
        damage: Option<Num>,
        excess_to_attack_damage: Option<Num>,
        excess_to_life_steal: Option<Num>,
    },
    Transform {
        slot: Option<Slot>,
        /// The `form` of the abilities the champion uses while transformed.
        forms: &'static [Name],
        seconds: Option<Num>,
        boosts_of: Option<At>,
        gains: &'static [Gain],
        attack_range: Option<Num>,
    },
    Steal {
        slot: Slot,
        stats: &'static [BoostStat],
        /// In percent, as the game shows it.
        share: Num,
        seconds: Option<Num>,
    },
    Gate {
        slot: Slot,
        counted: &'static [Trigger],
        count: Num,
    },
    Empower {
        counted: &'static [Trigger],
        every: Num,
    },
    /// While `slot` lasts, each of `on` also does this.
    During {
        slot: Slot,
        seconds: Option<Num>,
        on: &'static [Trigger],
        hits: &'static [Take],
        controls: &'static [(At, ControlKind)],
        gains: &'static [Gain],
        states: &'static [(StateKind, Option<Num>)],
        /// In percent, as the game shows it.
        cooldown_less: Option<(At, Name)>,
    },
    /// What the target's own stats lose, as positive values.
    Weaken {
        slot: Slot,
        seconds: Num,
        takes: &'static [Gain],
    },
    Revive {
        cooldown: Option<(At, Name)>,
        health: (At, Name),
        seconds: Option<Num>,
    },
    /// What a count kept through the match unlocks.
    Milestone {
        name: Name,
        at: Num,
        slot: Option<Slot>,
        hits: &'static [Take],
        controls: &'static [(At, ControlKind)],
        boosts_of: Option<At>,
        gains: &'static [Gain],
        charges: Option<Num>,
        /// In percent, as the game shows it.
        execute_below: Option<Num>,
    },
    AtMaxStacks {
        counted: &'static [Trigger],
        max: Num,
        seconds: Num,
        hits: &'static [Take],
        /// The bonuses of the `Stacking` of the same stacks count so many times over.
        times: Option<Num>,
    },
    /// Attacks that never come faster than `cap` a second; what is past it becomes attack damage.
    SpeedCap {
        cap: Num,
        excess_to_attack_damage: Num,
    },
    /// `Revive` by a key, once per its cooldown.
    RevivedBy {
        slot: Slot,
        health: Take,
        seconds: Num,
    },
    /// What `needs` stacks on the target add to one of `on`; a trigger listed twice leaves two.
    Primed {
        counted: &'static [Trigger],
        needs: Num,
        seconds: Option<Num>,
        on: &'static [Trigger],
        hits: &'static [Take],
        controls: &'static [(At, ControlKind)],
    },
    /// Damage that grows with the time since the attack before.
    BuildsUp {
        seconds: Num,
        least: &'static [Take],
        most: &'static [Take],
    },
    /// Several of the same, each with its own cooldown.
    EachOnCooldown {
        count: Num,
        counted: &'static [Trigger],
        cooldown: Num,
        hits: &'static [Take],
    },
    SpendsCharges {
        slot: Slot,
        gained_by: &'static [Trigger],
    },
    /// Stacks kept through the match shorten a key's cooldown; `less` in percent.
    QuickerBy {
        slot: Slot,
        name: Name,
        every: Num,
        less: (At, Name),
    },
    /// Some attacks deal a share of their damage, in percent, as another kind.
    SplitsAttack {
        every: Num,
        share: (At, Name),
        kind: HitKind,
    },
    KeyHaste {
        by: Slot,
        slot: Slot,
        amount: (At, Name),
    },
    /// Shares in percent, as the game shows them.
    KeepsDamage {
        slot: Slot,
        share: (At, Name),
        max: Option<(At, Name)>,
        seconds: Num,
        healed: Option<(At, Name)>,
    },
    /// `EveryNth` with what else it can carry: a wait per target, a bonus, attacks that count more
    /// than once.
    Rhythm {
        counted: &'static [Trigger],
        per_attack: Option<Num>,
        every: Num,
        wait: Option<(At, Name)>,
        hits: &'static [Take],
        controls: &'static [(At, ControlKind)],
        gains: &'static [Gain],
        /// How long `gains` last.
        lasts: Option<Num>,
    },
    /// `Stored` stacks that are only held, each after the first dealing a share of it.
    Bleed {
        counted: &'static [Trigger],
        max: Num,
        seconds: Num,
        while_held: &'static [Take],
        further: Num,
    },
    /// `Proxy` units that deal less together, or apply only a share of on-hit effects.
    Summons {
        slot: Slot,
        max: Num,
        seconds: Option<Num>,
        interval: Option<Num>,
        hits: &'static [Take],
        replaces: bool,
        further: Option<Num>,
        on_hit_share: Option<Num>,
    },
    /// A key that costs stacks.
    Charged {
        slot: Slot,
        counted: &'static [Trigger],
        count: Num,
        seconds: Option<Num>,
    },
    ExecuteUnder {
        slot: Slot,
        at: At,
        health: Name,
    },
    Lifeline {
        /// 0..1 of the maximum health.
        below: Num,
        cooldown: (At, Name),
        hits: &'static [Take],
    },
    /// The hit stays on its ability; `share` is what each landing applies, `times` how many land.
    OnHitShare {
        slot: Slot,
        take: Take,
        share: Num,
        times: Option<(At, Name)>,
    },
    Cleanse {
        slot: Slot,
        only_slows: bool,
    },
    EnemyStasis {
        slot: Slot,
        seconds: (At, Name),
    },
    /// `OnCooldown` with a control.
    Waits {
        counted: &'static [Trigger],
        cooldown: (At, Name),
        hits: &'static [Take],
        controls: &'static [(At, ControlKind)],
    },
    Building {
        counted: &'static [Trigger],
        max: Option<Num>,
        seconds: Option<Num>,
        hits: &'static [Take],
    },
    /// Healing for a share of what is dealt, shown in percent.
    Drain {
        slot: Option<Slot>,
        seconds: Option<Num>,
        on: &'static [Trigger],
        share: (At, Name),
    },
    /// The share is shown in percent.
    DealtAgain {
        of: HitKind,
        share: (At, Name),
        kind: HitKind,
    },
    InForm {
        form: Option<Name>,
        hits: &'static [Take],
        controls: &'static [(At, ControlKind)],
        gains: &'static [Gain],
    },
    BlocksFirst {
        slot: Slot,
        seconds: (At, Name),
    },
    /// `Revive` with all of the health.
    Rebirth {
        cooldown: (At, Name),
        seconds: Num,
    },
    Extends {
        slot: Slot,
        on: &'static [Trigger],
        seconds: (At, Name),
    },
    /// What a key gains once the champion's own stat is high enough.
    Evolves {
        slot: Slot,
        stat: Stat,
        bonus: bool,
        at: Num,
        hits: &'static [Take],
        states: &'static [(StateKind, Option<Num>)],
        /// What landing `slot` gives back of its cooldown, in percent.
        refund: Option<(At, Name)>,
    },
    /// `EveryNth` goes off sooner while `slot` lasts.
    CountsSooner {
        slot: Slot,
        seconds: (At, Name),
        every: Num,
    },
    /// While `slot` lasts, `key` has this cooldown instead of its own.
    CooldownDuring {
        slot: Slot,
        seconds: (At, Name),
        key: Slot,
        becomes: (At, Name),
    },
    /// Shares as the records hold them (0.25).
    GivesBack {
        slot: Slot,
        seconds: Num,
        first: (At, Name),
        first_seconds: Num,
        share: (At, Name),
    },
    Shrugs {
        cooldown: (At, Name),
    },
    /// In percent, as the game shows it.
    Pierces {
        slot: Slot,
        armor: (At, Name),
    },
    /// `stronger` in percent, as the game shows it.
    Ramps {
        slot: Slot,
        max: Num,
        seconds: Num,
        sooner: (At, Name),
        stronger: (At, Name),
    },
    NeedsForm {
        slot: Slot,
    },
    /// `KeepsDamage` that also keeps a share of what the champion deals, and gives part of the shield
    /// back as health when the key is cast again. Shares in percent, as the game shows them.
    Banks {
        slot: Slot,
        dealt: (At, Name),
        taken: (At, Name),
        least: (At, Name),
        most: (At, Name),
        seconds: Num,
        healed: (At, Name),
    },
    /// What the champion still does once it is dead.
    PastDeath {
        seconds: Num,
        casts: bool,
        attacks: bool,
        hits: &'static [Take],
    },
}

/// Every `every`th of `counted` also deals `hits`: the most common piece.
pub const fn every_nth(counted: &'static [Trigger], every: Num, hits: &'static [Take]) -> Piece {
    Piece::EveryNth { counted, every, hits, per_stack: &[], controls: &[] }
}
