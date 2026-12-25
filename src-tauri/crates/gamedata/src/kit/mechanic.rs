//! Reusable pieces for how a champion works, beyond what each ability's numbers say. They never
//! say what to build; the numbers in them are the game's.

use serde::{Deserialize, Serialize};

use super::{Boost, Control, Formula, Hit, Slot};

/// What counts towards a piece, or sets it off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trigger {
    Attack,
    Cast(Slot),
    AnyCast,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Mechanic {
    /// Every `every`th of `counted` on a target also deals `hits`; each one before it deals
    /// `per_stack` once for every one already counted.
    EveryNth { counted: Vec<Trigger>, every: u8, hits: Vec<Hit>, per_stack: Vec<Hit>, controls: Vec<Control> },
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
    Boomerang { slot: Slot, held: u8, flight_seconds: f64 },
    /// Within `seconds` of a cast, the next attack also deals `hits`.
    AfterCast { seconds: Option<f64>, hits: Vec<Hit>, controls: Vec<Control> },
    /// `applied` mark the target; `spent` on a marked one also deals `hits`.
    Mark { applied: Vec<Trigger>, spent: Vec<Trigger>, seconds: Option<f64>, hits: Vec<Hit>, controls: Vec<Control> },
    /// Casting `slot` lets it be cast again within `seconds`, `times` more, each dealing `hits`.
    Recast { slot: Slot, times: u8, seconds: Option<f64>, hits: Vec<Hit> },
    /// While `slot` lasts it fires `per_second` shots of its own hits, applying this share of
    /// on-hit effects, instead of the champion's attacks when `replaces_attacks`.
    RapidFire { slot: Slot, per_second: f64, seconds: f64, on_hit_share: f64, replaces_attacks: bool },
    /// A target left below `below` (0..1 of its health) dies to `slot`.
    Execute { slot: Slot, below: f64 },
    /// Each of `counted` adds `boosts` once more, up to `max` times, for `seconds`.
    Stacking { counted: Vec<Trigger>, max: u16, seconds: f64, boosts: Vec<Boost> },
    /// Up to `max` units of `slot` strike with `hits`, in place of the champion's attacks when
    /// `replaces_attacks`, beside them otherwise.
    Proxy { slot: Slot, max: u8, seconds: Option<f64>, hits: Vec<Hit>, replaces_attacks: bool },
    /// The attacks come in a magazine; the last shot also deals `last`.
    Magazine { shots: u8, reload_seconds: Option<f64>, last: Vec<Hit> },
    /// While what `slot` placed lasts, casting one of `copied` also deals `hits` from there.
    Echo { slot: Slot, copied: Vec<Slot>, seconds: f64, hits: Vec<Hit> },
    /// Attacks deal these in place of the plain attack.
    AttackIs { hits: Vec<Hit> },
    /// At most once per `cooldown` seconds, one of `counted` also deals `hits`.
    OnCooldown { counted: Vec<Trigger>, cooldown: Formula, hits: Vec<Hit> },
    /// While `slot` is off cooldown, attacks also deal `hits`.
    WhileReady { slot: Slot, hits: Vec<Hit> },
    /// A target marked by `applied` lets `reset` be cast again at once.
    Reset { applied: Vec<Trigger>, reset: Slot, seconds: f64 },
    /// Stacks the champion keeps from earlier in the match, which formulas name.
    Counter { name: String, per: Vec<Trigger>, max: Option<u16>, boosts: Vec<Boost> },
}
