//! Reusable pieces for how a champion works, beyond what each ability's numbers say. They never
//! say what to build; the numbers in them are the game's. One enum, whose variants are written by
//! subject, one file each; the files hold no imports: the names they use are those imported here.

mod counts;
mod growth;
mod keys;
mod life;
mod resource;
mod strikes;

use counts::counts;
use growth::growth;
use keys::keys;
use life::life;
use resource::resource;
use strikes::strikes;

use serde::{Deserialize, Serialize};

use super::{Boost, BoostStat, Circumstance, Control, CooldownRefund, Formula, Hit, HitKind, Slot, StatRef, State, Target};

/// What counts towards a piece, or sets it off. One that stands twice in a list counts twice.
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

/// What a build is mostly made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Leaning {
    Attack,
    Magic,
    Health,
}

macro_rules! whole {
    ([] $($variant:tt)*) => {
        #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
        pub enum Mechanic {
            $($variant)*
        }
    };
}

// Each file hands its variants, after those it was given, to the next one named here.
counts! { [strikes keys growth life resource whole] }
