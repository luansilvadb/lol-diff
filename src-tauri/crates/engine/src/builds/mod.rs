//! What to bring and what to buy in a match. A build starts from the items the champion goes for in
//! its lane, and twelve rules move it to what these five enemies ask for. It is plain arithmetic
//! over who the ten are and the items they finished, so the same match always gets the same build,
//! and it changes only when one of those does.
//!
//! - `question`: the match as it is asked about
//! - `scene`: what the five enemies are, against an ordinary five
//! - `rules`: the twelve rules
//! - `choose`: one item, by the lists and the rules
//! - `plan`: the whole build, with why each item
//! - `reasons`: the rule that weighed in an item, in words
//! - `show`: a plan as the build the screens draw

mod choose;
mod plan;
mod question;
mod reasons;
mod rules;
mod scene;
mod show;

pub use plan::{plan, Choice, Plan};
pub use question::{Match, Seat};
pub(crate) use show::{build_of, Inventory};
