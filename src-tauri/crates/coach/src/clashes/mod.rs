//! Whether the simulator knows who comes out ahead: fights that really happened, told one by one,
//! are fought again with what everybody had at that moment. For development only.
//!
//! What it says is held against guesses that know no champion and no item: who has more gold, and
//! gold, levels and numbers together. The question is whether the simulator adds anything to them.

mod against;
mod beyond;
mod bout;
mod channels;
mod field;
mod files;
mod fit;
mod groups;
mod knobs;
mod models;
mod places;
mod read;
mod record;
mod score;
mod weigh;

pub use bout::{Bout, Held, There};
pub use channels::{parted, without, yields, Channel, Parted, Yield, Yields};
pub use field::Said;
pub use files::deal;
pub(crate) use files::{files, lines};
pub(crate) use fit::solve;
pub use groups::{apart, groups, Group};
pub use knobs::Fields;
pub use models::{models, Judged, Model, FOLDS};
pub use places::{places, Place, Thing};
pub use read::{bouts, Reading, Told};
pub use record::{Clash, Standing};
pub use score::{calibration, Bin, Score};
pub(crate) use score::{mean, spread};
