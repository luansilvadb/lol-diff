//! The contract of the champion and item database: the files the builder writes and the app
//! reads, and how they are published (`cdn`). The app's TypeScript types of the files are written
//! from these structs (`typescript`). No network, no Tauri, nothing platform-specific.

pub mod cdn;
mod champion;
/// Items', runes', shards' and summoner spells' sheets, made by `gamedata-gear` (`GEAR_FILE`).
pub mod gear;
mod item;
mod js_number;
/// Champions' combat sheets, made by `gamedata-kits` (`KITS_FILE`).
pub mod kit;
mod locales;
mod meta;
mod progress;
mod runes;
mod sheets;
mod texts;
#[cfg(test)]
mod typescript;

pub use champion::{Champion, ChampionScaling, ChampionSpell, DamageType, Role, ROLES};
pub use item::{GoldValue, Item, ItemEffectText, ItemFeatures};
pub use js_number::number_to_string;
pub use locales::{DATA_LOCALES, FALLBACK_LOCALE};
pub use meta::{DbMeta, RawDatabase};
pub use progress::{ProgressFile, ProgressLane, ProgressReading, ProgressTier, ProgressTotal, Verdict, PROGRESS_FILE};
pub use runes::{Rune, RuneData, RuneTree, Shard, SummonerSpell};
pub use sheets::{kit_key, Kits, COUNTED_FILES, FORCE_FILE, GEAR_FILE, KITS_FILE, STRENGTH_FILE, TESTED_FILE, TYPICAL_FILE};
pub use texts::{ChampionTexts, DbTexts, ItemText, PassiveText, RuneText, SpellText, SummonerText};

/// Bump when the database layout or its languages change; the app's SCHEMA is written from this one.
pub const SCHEMA: u32 = 9;

/// A JSON object whose keys keep their order: the files are compared byte for byte.
pub type OrderedMap<V> = indexmap::IndexMap<String, V>;
