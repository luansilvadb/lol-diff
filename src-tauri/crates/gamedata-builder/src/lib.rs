//! Builds the champion and item database from the files of the game client and of the game itself,
//! as CommunityDragon extracts them, and of what was counted from saved matches (data/).
//!
//! It is a port of the builder the app had in TypeScript and writes the same bytes from the same
//! inputs, which is why `js` reproduces the parts of JavaScript that one relied on.
//!
//! - `source`: where the bytes of a URL come from (HTTP, or recorded answers in a folder)
//! - `model`: the shapes of the source files
//! - `text`: reading and analysing their texts
//! - `assemble`: the database records
//! - `lanes`: what each champion starts from in each lane
//! - `output`: writing the files and downloading the icons

pub mod assemble;
pub mod database;
mod error;
pub mod js;
pub mod lanes;
pub mod model;
pub mod output;
pub mod paths;
pub mod source;
pub mod text;
pub mod time;

pub use error::{Error, Result};
