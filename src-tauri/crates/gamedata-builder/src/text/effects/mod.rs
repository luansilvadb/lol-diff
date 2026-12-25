//! The few numbers the engine scores items with, and the flags the full texts settle better than
//! Data Dragon's short ones. Both read the game's English effects with their markup, whose tags
//! are firmer than the prose, and their numbers set apart (`text::Markup`).

mod boosts;
mod conditions;
mod damage;
mod flags;
mod reading;
mod values;

pub use flags::refine_flags;
pub use values::effect_values;
