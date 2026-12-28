//! Whether whoever bought what the engine would have told them to won more. Real purchases are read
//! one by one, the engine is asked about each as it stood at that second, and those who did what it
//! says are held against those who did what most people do. For development only.
//!
//! The engine sees neither what was bought nor who won, and what most people do is counted in the
//! other half of the matches.

mod account;
mod ask;
mod bring;
mod choice;
mod compared;
mod effects;
mod equal;
mod excess;
mod kinds;
mod lane;
mod look;
mod loss;
mod made;
mod many;
mod merge;
mod pages;
mod read;
mod record;
mod report;
mod side;
mod situation;
mod tell;
mod told;
mod untried;
mod verdict;
mod weigh;

pub use crate::judge::Duels;
pub use account::{Account, Figure, Sided};
pub use ask::{answered, ask};
pub use bring::{brings, brought_in_full, lesser_row, Bringing};
pub use choice::open_to;
pub use compared::Compared;
pub use equal::FIGURES;
pub use excess::{excesses, Excess, Excesses};
pub use kinds::{of_item, of_rune, Kind};
pub use lane::OfLane;
pub use loss::{loss, Loss};
pub use made::{Made, UNTRIED};
pub use many::surviving;
pub use merge::merged;
pub use pages::{page_id, pages_of, Page, Pages, Place};
pub use read::{champions, decisions, drawn, hidden, name};
pub use record::{Decision, Someone, TEAM};
pub use report::{Agreement, Brought, Report, Said, Whole};
pub use side::{Side, Taught};
pub use situation::{draft, situation};
pub use tell::{Teller, BEFORE};
pub use told::{Spot, Told};
pub use untried::{unheard, unproven, Unheard, Unproven};
pub use verdict::{sides, worth_asking, Verdict};
pub use weigh::Weighed;
