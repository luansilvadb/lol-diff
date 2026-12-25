//! The check with the app's recommendation engine (the `engine` crate): every build and counter
//! list of the candidate database, compared with those of the published one.

mod build_check;
mod counter_check;
mod guard;
mod rust_engine;
mod sweep;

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
    /// Main builds that could be compared with the published database.
    pub compared: u32,
    /// Share of them that stayed the same, in %; None when nothing was compared.
    pub same_percent: Option<f64>,
    /// Champions with a main build that changed.
    pub changed: Vec<String>,
}

/// A seam for the tests of the robot, which need no real database.
pub trait Engine {
    fn check(&self, candidate: &Path, published: Option<&Path>) -> Result<EngineReport>;
}
