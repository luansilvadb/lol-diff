//! Reusable pieces for how a champion works, beyond what each ability's numbers say. They never
//! say what to build; the numbers in them are the game's.

use serde::{Deserialize, Serialize};

use super::{Boost, BoostStat, Control, Formula, Hit, Slot};

/// What counts towards a piece, or sets it off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trigger {
    Attack,
    Cast(Slot),
    AnyCast,
    /// An ability of that key lands on an enemy.
    Hit(Slot),
    AbilityHit,
    Takedown,
    /// An enemy attack or hit lands on the champion.
    Attacked,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Mechanic {
    /// Every `every`th of `counted` on a target also deals `hits`; each one before it deals
    /// `per_stack` once for every one already counted.
    EveryNth {
        counted: Vec<Trigger>,
        every: u8,
        hits: Vec<Hit>,
        per_stack: Vec<Hit>,
        controls: Vec<Control>,
    },
    /// `counted` leave stacks on the target, each dealing `while_held`. Casting `release` spends
    /// them all: `first` once there is one stack, `each` for every stack after it.
    Stored {
        counted: Vec<Trigger>,
        release: Option<Slot>,
        max: Option<u16>,
        /// None where the game's files give no time.
        seconds: Option<f64>,
        while_held: Vec<Hit>,
        first: Vec<Hit>,
        each: Vec<Hit>,
        /// The champion's while `max` stacks are reached.
        at_max: Vec<Boost>,
    },
    /// A thrown weapon: the attack it empowers sends it up, and catching it arms the next one.
    Boomerang {
        slot: Slot,
        held: u8,
        flight_seconds: f64,
    },
    /// Within `seconds` of a cast, the next attack also deals `hits`.
    AfterCast {
        seconds: Option<f64>,
        hits: Vec<Hit>,
        controls: Vec<Control>,
    },
    /// `applied` mark the target; `spent` on a marked one also deals `hits`.
    Mark {
        applied: Vec<Trigger>,
        spent: Vec<Trigger>,
        seconds: Option<f64>,
        hits: Vec<Hit>,
        controls: Vec<Control>,
    },
    /// Casting `slot` lets it be cast again within `seconds`, `times` more, each dealing `hits`.
    Recast {
        slot: Slot,
        times: u8,
        seconds: Option<f64>,
        hits: Vec<Hit>,
    },
    /// While `slot` lasts it fires `per_second` shots of its own hits, applying this share of
    /// on-hit effects, instead of the champion's attacks when `replaces_attacks`.
    RapidFire {
        slot: Slot,
        per_second: f64,
        seconds: f64,
        on_hit_share: f64,
        replaces_attacks: bool,
        /// The shots of the whole channel, when they grow with the champion's stats.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        total: Option<Formula>,
    },
    /// A target left below `below` (0..1 of its health) dies to `slot`.
    Execute { slot: Slot, below: f64 },
    /// Each of `counted` adds `boosts` once more, up to `max` times, for `seconds`.
    Stacking {
        counted: Vec<Trigger>,
        max: u16,
        seconds: f64,
        boosts: Vec<Boost>,
    },
    /// Up to `max` units of `slot` strike with `hits`, in place of the champion's attacks when
    /// `replaces_attacks`, beside them otherwise. Each one strikes every `interval` seconds.
    Proxy {
        slot: Slot,
        max: u8,
        seconds: Option<f64>,
        hits: Vec<Hit>,
        replaces_attacks: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        interval: Option<f64>,
    },
    /// The attacks come in a magazine; the last shot also deals `last`.
    Magazine {
        shots: u8,
        reload_seconds: Option<f64>,
        last: Vec<Hit>,
    },
    /// While what `slot` placed lasts, casting one of `copied` also deals `hits` from there.
    Echo {
        slot: Slot,
        copied: Vec<Slot>,
        seconds: f64,
        hits: Vec<Hit>,
    },
    /// Attacks deal these in place of the plain attack.
    AttackIs { hits: Vec<Hit> },
    /// At most once per `cooldown` seconds, one of `counted` also deals `hits`.
    OnCooldown {
        counted: Vec<Trigger>,
        cooldown: Formula,
        hits: Vec<Hit>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        controls: Vec<Control>,
    },
    /// While `slot` is off cooldown, attacks also deal `hits`.
    WhileReady { slot: Slot, hits: Vec<Hit> },
    /// A target marked by `applied` lets `reset` be cast again at once.
    Reset {
        applied: Vec<Trigger>,
        reset: Slot,
        seconds: f64,
    },
    /// Stacks the champion keeps from earlier in the match, which formulas name; `boosts` are
    /// gained once for each.
    Counter {
        name: String,
        per: Vec<Trigger>,
        max: Option<u16>,
        boosts: Vec<Boost>,
    },
    /// Critical strikes work differently for this champion: `chance` and `damage` multiply the
    /// chance and the critical multiplier (0: a critical strike deals no more than a plain one).
    /// Each percent of chance past 100% becomes that much attack damage, or that fraction of life
    /// steal.
    CritRule {
        chance: f64,
        damage: f64,
        excess_to_attack_damage: f64,
        excess_to_life_steal: f64,
    },
    /// `slot` (None: something that fills up) transforms the champion for `seconds`: its
    /// abilities become those of `forms` (none: they stay), with `boosts`, and `attack_range` added
    /// to its own.
    Transform {
        slot: Option<Slot>,
        forms: Vec<String>,
        seconds: Option<f64>,
        boosts: Vec<Boost>,
        attack_range: Option<f64>,
    },
    /// While `slot` lasts the target loses `share` (0..1) of each of `stats`, and the champion
    /// gains it.
    Steal {
        slot: Slot,
        stats: Vec<BoostStat>,
        share: f64,
        seconds: Option<f64>,
    },
    /// `slot` can be cast only after `count` of `counted`, each unlike the one before it.
    Gate {
        slot: Slot,
        counted: Vec<Trigger>,
        count: u8,
    },
    /// After every `every` of `counted`, the next basic ability also does what it only does on a
    /// condition: its empowered version.
    Empower { counted: Vec<Trigger>, every: u8 },
}
