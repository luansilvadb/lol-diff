//! The lasting effects that make a fighter hurt, lowered to the few mechanics the steps run.
//! `source` is the position in `Fighter::effects`, for the explanation of a fight.

use super::{compile_heals::Mending, compile_swap::Second};
use super::lower::Snare;
use super::payload::Hit;
use crate::input::{BoostStat, Condition, Counted};

#[derive(Clone, Debug, Default)]
pub(crate) struct Offense {
    pub on_hit: Vec<(u8, Hit)>,
    /// Replaces the attack damage when not empty.
    pub attack_is: Vec<(u8, Hit)>,
    pub second: Option<Second>,
    pub amps: Vec<(u8, f64, Condition)>,
    pub procs: Vec<Proc>,
    pub cycles: Vec<Cycle>,
    /// Hits past the first that one landing of the abilities in the mask is, for a count per enemy.
    pub further: Vec<(u16, f64)>,
    pub stored: Vec<Stored>,
    pub marks: Vec<Mark>,
    pub burns: Vec<Burn>,
    pub extras: Vec<Extra>,
    pub stacks: Vec<Stack>,
    pub resets: Vec<(u8, u8)>,
    pub magazine: Option<Magazine>,
    pub shreds: Vec<Shred>,
    /// The most stacks it keeps on someone.
    pub most_shred: f64,
    /// Share of the on-hit effects that each attack applies once more.
    pub again: f64,
    pub execute: f64,
    pub anti_heal: f64,
    pub slow_on_hit: Option<(f64, f64)>,
    /// Share of extra speed and the seconds from the start it lasts.
    pub speed: Vec<(f64, f64)>,
    pub empower: Empower,
    pub mending: Mending,
    /// Abilities a use of which counts for so many where uses are counted.
    pub times: Vec<(u8, f64)>,
}

/// Stacks on whoever it hits, each taking a share of its resistances.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shred {
    pub source: u8,
    pub armor: f64,
    pub magic: f64,
    pub max: f64,
    /// Owners with the same one put their stacks on one pile.
    pub group: Option<u32>,
}

impl Offense {
    pub fn shred(&mut self, new: Shred) {
        self.most_shred = self.most_shred.max(new.max);
        self.shreds.push(new);
    }
}

/// Multipliers that only some of the damage gets.
#[derive(Clone, Debug)]
pub(crate) struct Empower {
    pub kinds: [f64; 3],
    pub attacks: f64,
    /// Abilities in the mask and their multiplier.
    pub masks: Vec<(u16, f64)>,
}

impl Default for Empower {
    fn default() -> Self {
        Self {
            kinds: [1.0; 3],
            attacks: 1.0,
            masks: Vec::new(),
        }
    }
}

/// Damage limited by its own cooldown: on the next attack after a cast, or on a counted event.
#[derive(Clone, Debug)]
pub(crate) struct Proc {
    pub source: u8,
    /// `None` waits for a cast and lands on the next attack.
    pub counted: Option<Counted>,
    pub recharge: f64,
    pub hits: Vec<Hit>,
    pub crowd: Snare,
}

#[derive(Clone, Debug)]
pub(crate) struct Cycle {
    pub source: u8,
    pub counted: Counted,
    pub every: f64,
    pub already: f64,
    pub per_target: bool,
    /// How much of one each attack counts.
    pub attack_share: f64,
    /// Enemies its hits land on beside the one that was counted on, in place of it; 0 for that one.
    pub beside: f64,
    pub hits: Vec<Hit>,
    pub per_stack: Vec<Hit>,
    pub crowd: Snare,
}

#[derive(Clone, Debug)]
pub(crate) struct Stored {
    pub source: u8,
    pub counted: Counted,
    pub max: f64,
    pub release: Option<u8>,
    pub while_held: Vec<Hit>,
    pub first: Vec<Hit>,
    pub each: Vec<Hit>,
    pub at_max: Gains,
    /// Goes off on its own at the most stacks: there is no key to spend them and they do something.
    pub bursts: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct Mark {
    pub source: u8,
    pub applied: Counted,
    pub spent: Counted,
    pub seconds: f64,
    pub hits: Vec<Hit>,
    pub crowd: Snare,
}

#[derive(Clone, Debug)]
pub(crate) struct Burn {
    pub source: u8,
    pub applied: Counted,
    pub seconds: f64,
    pub hits: Vec<Hit>,
}

/// What adds attacks or hits around the basic attack or a cast.
#[derive(Clone, Debug)]
pub(crate) enum Extra {
    WhileReady {
        source: u8,
        ability: u8,
        hits: Vec<Hit>,
    },
    Armed {
        source: u8,
        ability: u8,
        held: f64,
        flight: f64,
        hits: Vec<Hit>,
    },
    Proxy {
        source: u8,
        ability: Option<u8>,
        max: f64,
        seconds: f64,
        hits: Vec<Hit>,
        replaces: bool,
        /// Blows of one unit per second; `None` follows the holder's attack speed.
        per_second: Option<f64>,
        on_hit: f64,
    },
    Echo {
        source: u8,
        ability: u8,
        copied: u16,
        seconds: f64,
        hits: Vec<Hit>,
    },
}

#[derive(Clone, Debug)]
pub(crate) struct Magazine {
    pub source: u8,
    pub shots: f64,
    pub reload: f64,
    pub last: Vec<Hit>,
}

/// The stats that something raises, and by how much. Not a whole `Bonus`: most raise one or two of
/// the twenty-three there are, and every step goes through them.
pub(crate) type Gains = Vec<(BoostStat, f64)>;

#[derive(Clone, Debug, Default)]
pub(crate) struct Stack {
    pub per_attack: f64,
    pub per_hit: f64,
    pub per_cast: f64,
    pub abilities: u16,
    pub per_second: f64,
    pub max: f64,
    /// 0 for those that never go.
    pub seconds: f64,
    pub each: Gains,
    pub at_max: Gains,
    /// The first attack's own: the second one neither builds it nor has what it gives.
    pub of_first: bool,
}
