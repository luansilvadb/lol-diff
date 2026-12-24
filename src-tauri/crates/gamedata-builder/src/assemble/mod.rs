//! The database records, from the source files and what `text` reads in them.

mod category;
mod champions;
mod icons;
mod items;
mod positions;
mod profile;
mod runes;
mod texts;

pub use category::item_category;
pub use champions::champion;
pub use icons::{icon_downloads, Download};
pub use items::items;
pub use runes::{runes, summoners};
pub use texts::{champion_texts, texts_of};
