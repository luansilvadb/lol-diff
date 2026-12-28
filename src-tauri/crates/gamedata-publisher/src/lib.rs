//! The data robot: builds the newest database, checks it against the published one and publishes
//! it as static files. The site folder (the published tree) is also everything it remembers. A new
//! format has none of it yet and starts from the folders of the one before, which it only reads.
//!
//! - `commands`: check (the scheduled run), approve and rollback
//! - `candidate`: the build waiting to be judged
//! - `validate`: what makes it unpublishable or suspicious
//! - `problems`: what tells one held reason from another, for the warnings
//! - `proof`: what each combat sheet lacks, and which new one may not take the published one's place
//! - `site`: the published files and their order of writing
//! - `state`: what one run leaves for the next
//! - `net`: the outside world, replaceable in tests
//! - `engine`: the app's recommendations over a database, replaceable in tests
//! - `typical`: the table of usual builds, which takes minutes and is made only when it can change

// A panic of the engine has to hold the data it happened on; a build that aborts on a panic
// cannot do that.
#[cfg(panic = "abort")]
compile_error!("build the publisher with `--profile robot`: it has to catch a panic of the engine");

pub mod candidate;
pub mod commands;
pub mod engine;
mod env;
mod error;
pub mod files;
pub mod fingerprint;
pub mod limits;
pub mod net;
pub mod problems;
pub mod proof;
pub mod report;
pub mod site;
pub mod state;
pub mod typical;
pub mod validate;

pub use env::Env;
pub use error::{Error, Result};
