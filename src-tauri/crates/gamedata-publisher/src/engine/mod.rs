//! The check with the app's recommendation engine (the `engine` crate): every build and counter
//! list of the candidate database, compared with those of the published one.

mod across;
mod build_check;
mod compare;
mod counter_check;
mod guard;
mod rust_engine;
mod sweep;
mod table_check;

use std::path::Path;

use crate::Result;

pub use guard::guarded;
pub use rust_engine::RustEngine;
pub use sweep::check_engine;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EngineFailure {
    pub champion: Option<String>,
    pub role: Option<String>,
    pub enemy: Option<String>,
    pub reason: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EngineReport {
    /// Builds and counter lists computed.
    pub total: u32,
    pub failures: Vec<EngineFailure>,
    /// Usual builds of the published database, compared with those of this one.
    pub compared: u32,
    /// Share of them still as good as the new ones, or about, in %; None when nothing was compared.
    pub same_percent: Option<f64>,
    /// Champions with a build that is not.
    pub changed: Vec<String>,
}

/// A seam for the tests of the robot, which need no real database.
pub trait Engine {
    fn check(&self, candidate: &Path, published: Option<&Path>) -> Result<EngineReport>;
}
