//! What the "?" of an item or of a build opens: a drawing of what weighed in the choice, from the
//! match through its fights to what the item does. Every weight is a share of what the item gives,
//! measured by the fights themselves.

use serde::{Deserialize, Serialize};

use crate::plan::ItemQuestion;
use crate::TextKey;

/// With it the same card can be made again from a file: it asks nothing of the screen.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct WhyRequest {
    /// The question the recommendation answered.
    pub question: ItemQuestion,
    /// The recommendation, in the order of purchase.
    pub order: Vec<u32>,
    /// The item asked about; null for the build as a whole.
    pub item: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum FactorKind {
    Enemy,
    /// Who plays with me.
    Allies,
    /// What I have to spend.
    Gold,
    /// How far everyone is from where people usually are by then.
    Lead,
}

/// Something of the match.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct WhyFactor {
    pub kind: FactorKind,
    pub champion: Option<String>,
    pub weight: f64,
    /// What it weighs in each of `WhyCard::fights`.
    pub fights: [f64; 3],
}

/// Something of the item: its stats or one of its effects; of a build, one of its items.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct WhyPart {
    /// The item, in a build.
    pub item: Option<u32>,
    /// The effect, in English.
    pub effect: Option<String>,
    /// Its place among those the texts tell of the item, for its name in other languages.
    pub place: Option<usize>,
    pub weight: f64,
    /// What it weighs in each of `WhyCard::fights`.
    pub fights: [f64; 3],
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct WhySecond {
    pub id: u32,
    /// How far behind it is, in words.
    pub key: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct WhyCard {
    /// Whether the fights have been asked: until then every weight is 0.
    pub known: bool,
    /// The item only comes in a match longer than usual.
    pub long: bool,
    pub factors: Vec<WhyFactor>,
    /// Lane trades, encounters and team fights.
    pub fights: [f64; 3],
    pub parts: Vec<WhyPart>,
    /// The two that weigh most, each as a part of one sentence.
    #[cfg_attr(test, ts(type = "TextKey[]"))]
    pub because: Vec<TextKey>,
    pub second: Option<WhySecond>,
}
