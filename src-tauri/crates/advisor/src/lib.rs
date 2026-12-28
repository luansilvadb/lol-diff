//! The purchase path of LoL Diff: in which order to buy, when, and when to change one's mind.
//!
//! Everything is measured in seconds of fighting my team gains, told by a [`Judge`] the crate
//! knows nothing else about: no champion, no simulation. It knows items (from
//! `gamedata::gear`), gold, the clock and the trips to base.
//!
//! The app calls [`advise`] with what it knows of the match; [`Timeline`] and
//! [`economy::income`] also serve whoever must guess what allies and enemies will hold later.

// A panic takes the whole app down with it.
#![deny(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]

mod advise;
mod catalog;
mod changes;
mod config;
mod curve;
pub mod economy;
mod explain;
mod hold;
mod judge;
mod lane;
mod margin;
mod next;
pub mod parallel;
mod request;
mod search;
mod stage;
mod timeline;
mod value;

pub use advise::{advise, sketch};
pub use catalog::{Catalog, Item, Kind};
pub use config::Config;
pub use explain::{appraise, explain, follow, follow_far, Explanation, Row};
pub use hold::needed;
pub use judge::{paired, Held, HeldItem, Judge, Scene};
pub use lane::Lane;
pub use margin::{handicap, item_handicap, Handicap, ITEM_MARGIN, MARGIN};
pub use next::Shop;
pub use request::{Advice, Previous, Request};
pub use search::{Apart, Places};
pub use stage::{
    encounters, people, pressure, scene_weights, Deadly, Met, Situation, DEADLY_AT, LANES_LAST,
};
pub use timeline::{visit_gap, Opening, Owned, Player, Slots, Timeline};
pub use value::outlook::{outlook, Span};
pub use value::profile::SECONDS_PER_SPEED;
pub use value::scale::worth_of;
