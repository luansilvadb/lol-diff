//! What to bring and what to buy. `coach` works it out by simulating the fights of the match, which
//! takes a second or two each; the table of usual builds says at once what the champion normally
//! does. This module holds everything between them and the screens:
//!
//! - `book`: the sheets and the table of a database
//! - `question`: a match as it is asked about, whole and in plain values, so that it can be saved
//!   and asked again
//! - `asked`: the question behind each screen's request
//! - `answer`: what is recommended: the usual build, the last one brought up to date, or a new one
//! - `steps`: how a new one is worked out, a part at a time
//! - `perks` and `skills`: its runes and summoner spells, and its order of abilities
//! - `memory`: what one question of a match has to know of those before
//! - `bags`: what was told for each inventory of the match, told again to whoever goes back to it
//! - `why` and `reasons`: what each item is there for, told by the same fights, and the words for it
//! - `held`: a recommendation before a match that stays while somebody else is picked
//! - `card`, `parts` and `words`: the same for the one item a player asks about, with the rest of the
//!   match
//! - `show`: a recommendation as the build the screens draw

mod answer;
mod asked;
mod bags;
mod book;
mod card;
mod held;
mod memory;
mod parts;
mod perks;
mod question;
mod reasons;
mod shelf;
mod show;
mod skills;
mod steps;
mod why;
mod words;

pub use answer::{unweighed, usual, Plan};
pub use asked::{draft_question, lane_question, match_question};
pub use book::Book;
pub(crate) use book::BookFiles;
pub use card::{card, whole_card};
pub use memory::MatchMemory;
pub use perks::Perks;
pub use question::{ItemQuestion, ItemSeat, LastPlan, SeenItem};
pub use skills::Skills;
pub use why::Whys;

pub(crate) use asked::boots_wait;
pub(crate) use shelf::is_any_boots;
pub(crate) use show::{put, Inventory};

use coach::Config;
pub use coach::{Effort, Stop, Why};

/// `threads` the fights are spread over.
pub fn effort(threads: usize) -> Effort {
    let planner = Config { threads: threads.max(1), ..Config::default() };
    Effort { planner, ..Effort::default() }
}
