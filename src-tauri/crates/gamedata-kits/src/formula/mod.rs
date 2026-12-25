//! The game's formulas turned into `Formula`: a sum of per-rank coefficients, level curves and
//! stats, which a fight evaluates without the files.

pub mod algebra;
mod calc;
mod context;
pub mod curve;
mod level_parts;
mod marker;
mod part;
mod stats;
mod zeroed;

pub use calc::Calculated;
pub use context::Context;
pub use marker::shown;
pub use zeroed::zeroed;
