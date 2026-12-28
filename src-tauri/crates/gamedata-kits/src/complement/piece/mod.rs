//! The pieces a complement is made of: one enum, whose variants are written by subject, one file
//! each. They name values of the game's records, never numbers of their own, except counts the
//! tooltip writes in words. The files hold no imports: the names they use are those imported here.

mod counts;
mod growth;
mod keys;
mod life;
mod resource;
mod restore;
mod strikes;

pub use super::fix::{CritPart, Fix};
pub use super::goes::Goes;
pub use super::values::{At, Gain, Name, Num, Take};
pub use restore::{restore, Restore};
use counts::counts;
use growth::growth;
use keys::keys;
use life::life;
use resource::resource;
use strikes::strikes;

use gamedata::kit::{BoostStat, Circumstance, ControlKind, HitKind, Leaning, Slot, Stat, StateKind, Target, Trigger};

macro_rules! whole {
    ([] $($variant:tt)*) => {
        #[derive(Clone, Copy, Debug)]
        pub enum Piece {
            Fix(Fix),
            Goes(Goes),
            $($variant)*
        }
    };
}

// Each file hands its variants, after those it was given, to the next one named here.
counts! { [strikes keys growth life resource whole] }

/// Every `every`th of `counted` also deals `hits`: the most common piece.
pub const fn every_nth(counted: &'static [Trigger], every: Num, hits: &'static [Take]) -> Piece {
    Piece::EveryNth { counted, every, hits, per_stack: &[], controls: &[] }
}

/// What a key does to its target it does to those beside it as well.
pub const fn spreads(on: &'static [Trigger], over: Target, also: &'static [Take]) -> Piece {
    Piece::Spreads { on, every: Num::Said(1), cooldown: None, over, from: None, also, only: &[], controls: &[] }
}

/// The same, once per cooldown.
pub const fn spreads_every(on: &'static [Trigger], cooldown: (At, Name), over: Target, also: &'static [Take]) -> Piece {
    Piece::Spreads {
        on,
        every: Num::Said(1),
        cooldown: Some(cooldown),
        over,
        from: None,
        also,
        only: &[],
        controls: &[],
    }
}

/// What only those beside the target of a key take: a bounce, a chain, a smaller splash.
pub const fn passes_on(on: &'static [Trigger], over: Target, only: &'static [Take]) -> Piece {
    Piece::Spreads { on, every: Num::Said(1), cooldown: None, over, from: None, also: &[], only, controls: &[] }
}

/// The controls of a key also hold those beside its target.
pub const fn holds_more(on: &'static [Trigger], over: Target, controls: &'static [(At, ControlKind)]) -> Piece {
    Piece::Spreads { on, every: Num::Said(1), cooldown: None, over, from: None, also: &[], only: &[], controls }
}

/// Something the match gives once, which the champion had or not.
pub const fn had_or_not(name: Name) -> Piece {
    Piece::Counter { name, stacks: None, per: &[], max: Some(Num::Said(1)), boosts_of: None, gains: &[] }
}
