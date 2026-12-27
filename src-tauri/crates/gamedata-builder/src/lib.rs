//! Builds the champion and item database from the files of the game client and of the game itself,
//! as CommunityDragon extracts them, and a fork of Meraki's champions file (champion positions,
//! archetypes and abilities).
//!
//! It is a port of the builder the app had in TypeScript and writes the same bytes from the same
//! inputs, which is why `js` reproduces the parts of JavaScript that one relied on.
//!
//! - `source`: where the bytes of a URL come from (HTTP, or recorded answers in a folder)
//! - `model`: the shapes of the source files
//! - `text`: reading and analysing their texts
//! - `assemble`: the database records
//! - `sheets`: the combat sheets, by `gamedata-kits` and `gamedata-gear`
//! - `review`: a last look at the files before they are written
//! - `typical`: the table of usual builds, by `coach`
//! - `kept`: what `coach` keeps with its code only once it was measured
//! - `output`: writing the files and downloading the icons

pub mod assemble;
pub mod database;
mod error;
pub mod js;
pub mod kept;
pub mod model;
pub mod output;
pub mod paths;
pub mod review;
mod sheets;
pub mod source;
pub mod text;
pub mod time;
pub mod typical;

pub use error::{Error, Result};
