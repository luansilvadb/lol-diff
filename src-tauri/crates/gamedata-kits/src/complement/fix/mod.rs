//! The corrections a complement can make to what was read: one enum, whose variants are written by
//! subject, one file each. The files hold no imports: the names they use are those imported here.

mod added;
mod amounts;
mod bonuses;
mod controls;
mod keys;
mod landing;
mod needs;
mod waits;

use added::added;
use amounts::amounts;
use bonuses::bonuses;
use controls::controls;
use keys::keys;
use landing::landing;
use needs::needs;
use waits::waits;

use gamedata::kit::{
    BoostStat, Circumstance, ControlKind, HitKind, Refunded, Slot, Stat, StateKind, Target, Trigger, When,
};

use super::values::{At, Gain, Name, Num, Take};

#[derive(Clone, Copy, Debug)]
pub enum CritPart {
    /// Only terms multiplied by attack damage can critically strike.
    AttackDamage,
    /// All terms except those multiplied by a stored stack can critically strike.
    ExceptStacks,
    /// Only the ordinary attack is critical; the modified damage itself is not.
    BaseAttack,
    /// Only that share of total attack damage is critical, when the damage is more than one attack's
    /// worth and the rest of it, base and ability power included, is not.
    TotalAttack(f64),
}

macro_rules! whole {
    ([] $($variant:tt)*) => {
        // Some corrections wait for their first champion; the tests of `complement` apply each one.
        #[cfg_attr(not(test), allow(dead_code))]
        #[derive(Clone, Copy, Debug)]
        pub enum Fix {
            $($variant)*
        }
    };
}

// Each file hands its variants, after those it was given, to the next one named here.
landing! { [amounts added bonuses controls waits keys needs whole] }
