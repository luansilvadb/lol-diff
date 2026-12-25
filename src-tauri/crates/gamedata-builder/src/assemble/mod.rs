//! The database records, from the source files and what `text` reads in them.

mod category;
mod champions;
mod icons;
mod item_effects;
mod item_tally;
mod items;
mod positions;
mod profile;
mod runes;
mod summoners;
mod texts;

pub use category::item_category;
pub use champions::{champion, ChampionSources};
pub use icons::{icon_downloads, Download, Records};
pub use items::{items, Shop, ShopEffects};
pub use runes::runes;
pub use summoners::summoners;
pub use texts::{champion_texts, texts_of, Language};
