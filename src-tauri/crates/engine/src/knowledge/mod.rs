//! Curated data the rules read, kept apart from them: the tables are in their own modules.

mod archetype_table;
mod champion_table;
mod champions;
mod counter_table;
mod tips_table;

pub use archetype_table::ARCH_BEATS;
pub use champion_table::CHAMPIONS;
pub use champions::{known_class, known_keystone, known_max_order, known_style, ByRole, ChampKnowledge};
pub use counter_table::COUNTERS;
pub use tips_table::{BRIEFS, KEYSTONE_TIPS};

/// The curated counters of an enemy champion, strongest first.
pub fn curated_counters(id: &str) -> Option<&'static [&'static str]> {
    COUNTERS.iter().find(|(enemy, _)| *enemy == id).map(|(_, list)| *list)
}
