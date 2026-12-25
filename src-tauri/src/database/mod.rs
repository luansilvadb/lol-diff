//! The champion and item database: a thread of its own keeps it up to date with `gamedata-client`,
//! and the windows read the base on screen and are told when it or its situation changes.
//! Downloaded bases go to `<data folder>/gamedata`; the installer's is `database` next to the app.

mod legacy;
mod payload;
mod source;
mod state;
mod worker;

pub use payload::payload;
#[cfg(test)]
pub use state::Published;
pub use state::{GameData, Shown};
pub use worker::start;

/// Under the data folder.
pub const FOLDER: &str = "gamedata";
