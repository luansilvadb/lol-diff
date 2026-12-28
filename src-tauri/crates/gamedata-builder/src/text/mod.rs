//! Reading and analysing the source texts.
//!
//! The patterns ported from the TypeScript are written to match the same. JavaScript without the
//! `u` flag keeps `\b`, `\w` and `/i` to ASCII, which is `(?-u)` here; its `\d` is `[0-9]`, its
//! `\s` is `[\s\x{FEFF}--\x{85}]` and its `.` is `[^\n\r\x{2028}\x{2029}]`.

mod champion;
mod description;
mod effects;
mod game;
mod html;
mod item_features;
mod item_rules;
mod scaling;
mod sentences;
mod spell;
mod traits;

pub use champion::{blurb, champion_tips, cost_type};
pub use description::{from_game, lacks_value, missing_values, refuse_missing};
pub use effects::{effect_values, refine_flags};
pub use game::{
    effect_markup, effect_texts, figure, hashed, tooltip_passives, Amount, Markup, Scope, Span, Stat, Term, Unsolved,
    Value,
};
pub use html::{plain, sanitize_html, tidy};
pub use item_features::item_features;
pub use scaling::champion_scaling;
pub use spell::{by_rank, level_labels};
pub use traits::champion_traits;
