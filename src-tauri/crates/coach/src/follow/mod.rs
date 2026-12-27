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
mod effects;
mod equal;
mod excess;
mod kinds;
mod look;
mod loss;
mod made;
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

pub use account::{Account, Figure, Sided};
pub use ask::{answered, ask};
pub use bring::{brings, brought_in_full, pages_of, Bringing, Page};
pub use choice::open_to;
pub use equal::FIGURES;
pub use excess::{excesses, Excess, Excesses};
pub use kinds::{of_item, of_rune, Kind};
pub use loss::{loss, Loss};
pub use made::{Made, UNTRIED};
pub use read::{champions, decisions, drawn, hidden, name};
pub use record::{Decision, Someone, TEAM};
pub use report::{Brought, OfLane, Report, Said};
pub use side::{Side, Taught};
pub use situation::{draft, situation};
pub use tell::{Teller, BEFORE};
pub use told::{Spot, Told};
pub use untried::{unheard, unproven, Unheard, Unproven};
pub use verdict::Verdict;
pub use weigh::Weighed;
