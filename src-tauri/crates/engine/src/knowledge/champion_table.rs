//! Data: per champion, the class (`cls`) and item style where the class rules get it wrong. Champions
//! or roles left out fall back to the rules.

use crate::{BuildClass, ItemStyle};

use super::champions::K;
use super::ChampKnowledge;

pub static CHAMPIONS: &[(&str, ChampKnowledge)] = &[
    ("Bard", K.cls(BuildClass::Enchanter)),
    ("Brand", K.cls(BuildClass::MageArtillery)),
    ("Fizz", K.cls(BuildClass::MageBurst)),
    ("Gragas", K.cls_by(&[("MIDDLE", BuildClass::MageBurst)])),
    ("Ivern", K.cls(BuildClass::Enchanter)),
    ("Jayce", K.cls(BuildClass::AssassinAd).style(ItemStyle::AssassinAd)),
    ("Kaisa", K.cls(BuildClass::Marksman).style(ItemStyle::ApAttacker)),
    ("Kayle", K.style(ItemStyle::ApAttacker)),
    ("Morgana", K.cls(BuildClass::MageBurst)),
    ("Neeko", K.cls(BuildClass::MageBurst)),
    ("Quinn", K.cls(BuildClass::AssassinAd).style(ItemStyle::AssassinAd)),
    ("Zilean", K.cls_by(&[("ANY", BuildClass::Enchanter), ("MIDDLE", BuildClass::MageArtillery)])),
    ("Zyra", K.cls(BuildClass::MageArtillery)),
];
