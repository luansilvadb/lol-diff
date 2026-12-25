//! The pieces a complement is made of. They name values of the game's records, never numbers of
//! their own, except counts the tooltip writes in words.

use gamedata::kit::{BoostStat, ControlKind, Slot, Trigger};

pub use super::fix::Fix;

/// Where a name is looked up: "P", "Q", "W", "E", "R" for a key's own ability, else a spell.
pub type At = &'static str;
pub type Name = &'static str;

#[derive(Clone, Copy, Debug)]
pub enum Num {
    /// A data value or formula of the records, as a tooltip would name it ("Damage*100").
    Of(At, Name),
    /// The same, one past: "4 stacks, then the next attack" is every 5th.
    Past(At, Name),
    /// One value divided by another: shots over seconds.
    Ratio(At, Name, Name),
    /// How many charges the ability holds.
    Charges(At),
    /// The flight time of a spell's missile.
    Flight(Name),
    /// A count the tooltip writes in words ("every third attack").
    Said(u8),
}

/// A hit the automatic reading put on an ability, by the name of its value.
#[derive(Clone, Copy, Debug)]
pub struct Take(pub At, pub Name);

/// A bonus read from a value shown in percent for speeds and reductions, `less` what the
/// champion already has of it.
#[derive(Clone, Copy, Debug)]
pub struct Gain {
    pub at: At,
    pub stat: BoostStat,
    pub value: Name,
    pub less: Option<Name>,
}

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
    Counter {
        name: Name,
        per: &'static [Trigger],
        max: Option<Num>,
        boosts_of: Option<At>,
    },
}
