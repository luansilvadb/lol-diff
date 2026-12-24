//! The database on the player's PC: downloading it from the published site (`gamedata::cdn`),
//! checking it, mending it and choosing which one to show. No Tauri.
//!
//! Everything that reaches the network blocks: call it from a plain thread, never from inside an
//! async runtime (reqwest's blocking client panics there).

mod accept;
mod assemble;
mod base;
mod bases;
mod cleanup;
mod disk;
mod error;
mod hash;
mod install;
mod keeper;
mod layout;
pub mod limits;
mod local;
mod net;
mod parallel;
mod prepare;
mod remote;
mod repair;
mod schedule;
mod seal;
mod situation;
mod status;
mod swap;
mod update;
mod verify;
mod windows_names;

pub use base::{Base, Origin};
pub use bases::Bases;
pub use error::{Error, Result};
pub use gamedata::cdn::{FileEntry, Held, Index, Manifest};
pub use keeper::Keeper;
pub use net::{Fetch, HttpFetch, HttpOptions};
pub use prepare::prepare;
pub use remote::read_index;
pub use schedule::Schedule;
pub use seal::seal;
pub use situation::{Cause, Problem, Situation};
pub use status::{status, Outdated, Seen, Status};
#[doc(hidden)] // Only the tests call it: it is how `prepare` exchanges the folders.
pub use swap::swap;
pub use update::Round;
pub use verify::{damaged, is_readable, Depth};

/// Where the robot publishes (GitHub Pages).
pub const DEFAULT_URL: &str = "https://luansilvadb.github.io/lol-diff/";
