//! Builds the champion and item database from Riot's Data Dragon (official, public CDN), a fork of
//! Meraki Analytics (champion positions, archetypes and abilities), the game's own files as
//! CommunityDragon extracts them (champion profiles and pick rates) and Meraki Analytics (full item
//! effects).
//!
//! It is a port of the builder the app had in TypeScript and writes the same bytes from the same
//! inputs, which is why `js` reproduces the parts of JavaScript that one relied on.
//!
//! - `source`: where the bytes of a URL come from (HTTP, or recorded answers in a folder)
//! - `model`: the shapes of the source files
//! - `text`: reading and analysing their texts
//! - `assemble`: the database records
//! - `output`: writing the files and downloading the icons

pub mod assemble;
pub mod database;
mod error;
pub mod js;
pub mod model;
pub mod output;
pub mod paths;
pub mod source;
pub mod text;
pub mod time;

pub use error::{Error, Result};
