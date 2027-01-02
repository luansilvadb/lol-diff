//! The data robot: builds the newest database, checks that it is whole and publishes it as static
//! files. It runs every hour and does nothing while the sources are as they were.
//!
//! - `run`: one run, and the way back to the release before
//! - `judge`: what keeps a database from going out
//! - `site`: the published files and their order of writing
//! - `state`: what one run leaves for the next

mod error;
mod judge;
mod run;
mod site;
mod state;

pub use error::{Error, Result};
pub use judge::judge;
pub use run::{rollback, run, Done, Robot};
pub use site::{files_of, Site};
pub use state::State;
