//! Reading and analysing the source texts.
//!
//! The patterns are those of the TypeScript, written to match the same. JavaScript without the
//! `u` flag keeps `\b`, `\w` and `/i` to ASCII, which is `(?-u)` here; its `\d` is `[0-9]`, its
//! `\s` is `[\s\x{FEFF}--\x{85}]` and its `.` is `[^\n\r\x{2028}\x{2029}]`.

mod effects;
mod html;
mod item_features;
mod item_rules;
mod scaling;
mod traits;
mod wiki;

pub use effects::{effect_texts, effect_values, refine_flags};
pub use html::{plain, sanitize_html};
pub use item_features::item_features;
pub use scaling::champion_scaling;
pub use traits::champion_traits;
pub use wiki::wiki_to_plain;
