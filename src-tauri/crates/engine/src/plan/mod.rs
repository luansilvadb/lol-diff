//! What to buy. `coach` works it out by simulating the fights of the match, which takes a second or
//! two; the table of usual builds says at once what the champion normally buys. This module holds
//! everything between them and the screens:
//!
//! - `book`: the sheets and the table of a database
//! - `question`: a match as it is asked about, whole and in plain values, so that it can be saved
//!   and asked again
//! - `asked`: the question behind each screen's request
//! - `answer`: what is recommended: the usual build, the last one brought up to date, or a new one
//! - `memory`: what one question of a match has to know of those before
//! - `why`: what each item is there for, told by the same fights
//! - `show`: a recommendation as the build the screens draw

mod answer;
mod asked;
mod book;
mod memory;
mod question;
mod shelf;
mod show;
mod trial;
mod why;

pub use answer::{usual, Plan};
pub use asked::{draft_question, lane_question, match_question};
pub use book::Book;
pub(crate) use book::BookFiles;
pub use memory::MatchMemory;
pub use question::{ItemQuestion, ItemSeat, LastPlan, SeenItem};
pub use why::Why;

pub(crate) use show::{put, Inventory};

use coach::{Config, Effort};

/// `threads` the fights are spread over.
pub fn effort(threads: usize) -> Effort {
    let planner = Config { threads: threads.max(1), ..Config::default() };
    Effort { planner, ..Effort::default() }
}
