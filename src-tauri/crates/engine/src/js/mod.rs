//! The JavaScript behaviour the answers depend on, where Rust does it differently.

mod field;
mod map;
mod math;
mod number;

pub use field::Field;
pub use map::JsMap;
pub use math::{descending, max, or_zero, truthy};
pub use number::number_to_string;
