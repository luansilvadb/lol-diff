//! What real players have tried with each champion in each lane, which is all the engine chooses
//! from. What nobody ever bought with a champion may still win a few fights on paper, by effects the
//! simulator takes to be perfect, and nobody has a reason to trust that.
//!
//! How often something was tried says nothing more than that it was: the fights choose. Where it was
//! counts for the first two items of a build: some are bought by many, and by nobody first. So does
//! what it was tried with: two things that are each chosen by many, and never by the same person, are
//! no build, be they items, boots, the keystone or the ability finished first (`pairs`). The order of the abilities goes by the same rule (`keys`), and so do the
//! starting item and the stat shards (`outset`).
//!
//! The table is counted from matches (`count`) and goes inside the one of usual builds (`Typical::tested`), made by the same rule, so that the two never part. Without it, and
//! for a champion nobody had played by then, anything goes.

mod allowed;
mod answers;
mod begun;
mod choices;
mod count;
mod going;
mod handicap;
mod keys;
mod lanes;
mod mixed;
mod offered;
mod outset;
mod pairs;
mod shares;
mod table;
mod usage;

pub(crate) use allowed::Allowed;
pub use choices::{first_ability, keystone, Choices};
pub use count::{count, Counted};
pub(crate) use keys::FINISHED;
pub use keys::{ranked, Keys, Ranked};
pub use lanes::ByLane;
pub use outset::{begun, Begun, Outset};
pub use pairs::Together;
pub use shares::{usage, Kinds};
pub use table::{Enough, Tested, Tried, ALL};
pub use usage::{Shares, Usage};

/// The table kept with the code, as it goes into the database (`gamedata::TESTED_FILE`).
pub const KEPT: &str = include_str!("../../data/tested.json");
