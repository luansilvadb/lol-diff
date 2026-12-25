//! The pieces a complement is made of. They name values of the game's records, never numbers of
//! their own, except counts the tooltip writes in words.

use gamedata::kit::{BoostStat, ControlKind, Slot, Trigger};

pub use super::fix::Fix;
pub use super::values::{At, Gain, Name, Num, Take};

#[derive(Clone, Copy, Debug)]
pub enum Piece {
    Fix(Fix),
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
}

/// Every `every`th of `counted` also deals `hits`: the most common piece.
pub const fn every_nth(counted: &'static [Trigger], every: Num, hits: &'static [Take]) -> Piece {
    Piece::EveryNth { counted, every, hits, per_stack: &[], controls: &[] }
}
