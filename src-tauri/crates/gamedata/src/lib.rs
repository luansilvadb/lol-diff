//! The contract of the champion and item database: the files the builder writes and the app
//! reads, as in src/core/data/types.ts, and how they are published (`cdn`). No network, no Tauri,
//! nothing platform-specific.

pub mod cdn;
mod champion;
mod item;
mod locales;
mod meta;
mod runes;
mod texts;

pub use champion::{Champion, ChampionScaling, ChampionSpell, DamageType, Role, ROLES};
pub use item::{GoldValue, Item, ItemEffectText, ItemFeatures};
pub use locales::{DATA_LOCALES, FALLBACK_LOCALE};
pub use meta::{DbMeta, RawDatabase};
pub use runes::{Rune, RuneData, RuneTree, Shard, SummonerSpell};
pub use texts::{ChampionTexts, DbTexts, ItemText, PassiveText, RuneText, SpellText, SummonerText};

/// Bump when the database layout or its languages change (same as SCHEMA in data/store.ts).
pub const SCHEMA: u32 = 6;

/// A JSON object whose keys keep their order: the files are compared byte for byte.
pub type OrderedMap<V> = indexmap::IndexMap<String, V>;
