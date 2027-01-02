//! The contract of the champion and item database: the files the builder writes and the app
//! reads, and how they are published (`cdn`). The app's TypeScript types of the files are written
//! from these structs (`typescript`). No network, no Tauri, nothing platform-specific.

pub mod cdn;
mod champion;
mod item;
mod js_number;
mod lanes;
mod locales;
mod meta;
mod runes;
mod texts;
#[cfg(test)]
mod typescript;
mod worth;

pub use champion::{Champion, ChampionSpell, DamageType, Role, ROLES};
pub use item::{GoldValue, Item, ItemEffectText, ItemFeatures};
pub use js_number::number_to_string;
pub use lanes::{Counted, Crosses, Kind, LaneMatchups, LaneStart, Lanes, Matchups, Shares, ENGINE_FILES, KINDS, LANES_FILE, LEAST_SHARE, MATCHUPS_FILE};
pub use locales::{DATA_LOCALES, FALLBACK_LOCALE};
pub use meta::{DbMeta, RawDatabase};
pub use runes::{Rune, RuneData, RuneTree, Shard, SummonerSpell};
pub use texts::{ChampionTexts, DbTexts, ItemText, PassiveText, RuneText, SpellText, SummonerText};
pub use worth::gold_worth;

/// Bump when the database layout or its languages change; the app's SCHEMA is written from this one.
pub const SCHEMA: u32 = 10;

/// A JSON object whose keys keep their order: the files are compared byte for byte.
pub type OrderedMap<V> = indexmap::IndexMap<String, V>;
