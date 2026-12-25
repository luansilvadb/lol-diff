//! What a piece does once it goes off.

use serde::{Deserialize, Serialize};

use super::{Amplify, Convert, DamageFilter, Grant, Mitigate, Multiply, Refund, Shred, Stacking};
use crate::kit::{Boost, Control, Dash, Formula, Hit, State};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Effect {
    /// Damage, healing or a shield.
    Hit(Hit),
    /// Damage of the owner's adaptive kind: physical with more AD than AP from items, magic
    /// otherwise. The `kind` in the hit is what a tie gives.
    Adaptive(Hit),
    Control(Control),
    Boost(Boost),
    /// A stat `kit::BoostStat` cannot name.
    Grant(Grant),
    /// A stat worked out from another one (mana into attack damage).
    Convert(Convert),
    /// Raises a stat by a share of itself.
    Multiply(Multiply),
    State(State),
    Dash(Dash),
    /// More damage dealt by the unit it is on.
    Amplify(Amplify),
    /// More damage taken by the unit it is on, from anyone.
    Expose(Amplify),
    /// The share by which the damage the unit deals drops.
    Weaken {
        amount: Formula,
        seconds: Option<f64>,
    },
    Mitigate(Mitigate),
    Shred(Shred),
    /// Kills a champion left below this share of its health.
    Execute {
        below: Formula,
    },
    /// Healing and regeneration cut by this share.
    Grievous {
        amount: f64,
        seconds: f64,
    },
    Stacking(Stacking),
    Revive {
        health: Formula,
        mana: Option<Formula>,
        delay: f64,
    },
    Cleanse {
        suppression: bool,
        airborne: bool,
    },
    Refund(Refund),
    Restore {
        mana: Formula,
    },
    /// A share of the damage taken is dealt over `seconds` instead.
    Defer {
        share: Formula,
        seconds: f64,
    },
    /// A share of the damage the ally takes goes to the owner.
    Redirect {
        share: Formula,
    },
    /// Shields on the unit are this share weaker.
    ShieldBreak {
        amount: Formula,
        seconds: f64,
    },
    /// The attack's on-hit effects apply once more, at this share of their strength.
    OnHitAgain {
        share: f64,
    },
    /// The next `attacks` critically strike, for this share of the usual multiplier; one that
    /// would anyway also deals `true_bonus` of its damage as true damage.
    Crit {
        share: f64,
        true_bonus: f64,
        attacks: u8,
    },
    /// A shield that lasts, absorbing all damage or only one kind.
    Shield {
        hit: Hit,
        of: DamageFilter,
        seconds: Option<f64>,
    },
    /// Healing past full health is kept as a shield, up to `cap`.
    Overheal {
        cap: Formula,
    },
    /// The heal or shield also lands on another ally, at these shares.
    Chain {
        heal: f64,
        shield: f64,
    },
    /// Keeps this share of the damage dealt, up to `cap`, in the count `name`.
    Store {
        share: f64,
        cap: Formula,
        name: String,
    },
    /// Drops the damage still to be dealt by `Defer`.
    ClearDeferred,
    /// Energy towards the next Energized attack, out of the 100 it takes.
    Charge {
        energy: f64,
    },
    /// The owner gains levels.
    LevelUp {
        levels: u8,
    },
    /// Effects that hold for this long from the trigger, such as a damage on every attack lent
    /// for a while.
    Lasting {
        seconds: f64,
        effects: Vec<Effect>,
    },
}
