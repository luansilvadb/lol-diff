//! What a champion buys: its class, or a narrower style read from its kit.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "kebab-case")]
pub enum BuildClass {
    Marksman,
    MageBurst,
    MageBattle,
    MageArtillery,
    AssassinAd,
    Bruiser,
    ApBruiser,
    Tank,
    Enchanter,
    SupportTank,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "kebab-case")]
pub enum ItemStyle {
    Marksman,
    MageBurst,
    MageBattle,
    MageArtillery,
    AssassinAd,
    Bruiser,
    ApBruiser,
    Tank,
    Enchanter,
    SupportTank,
    Onhit,
    CritFighter,
    ApAttacker,
    CasterAd,
}

impl ItemStyle {
    pub const ALL: [ItemStyle; 14] = [
        ItemStyle::Marksman,
        ItemStyle::MageBurst,
        ItemStyle::MageBattle,
        ItemStyle::MageArtillery,
        ItemStyle::AssassinAd,
        ItemStyle::Bruiser,
        ItemStyle::ApBruiser,
        ItemStyle::Tank,
        ItemStyle::Enchanter,
        ItemStyle::SupportTank,
        ItemStyle::Onhit,
        ItemStyle::CritFighter,
        ItemStyle::ApAttacker,
        ItemStyle::CasterAd,
    ];

    /// The class of the same name; None for the narrower styles.
    pub fn class(self) -> Option<BuildClass> {
        BuildClass::ALL.into_iter().find(|&class| ItemStyle::from(class) == self)
    }
}

impl BuildClass {
    pub const ALL: [BuildClass; 10] = [
        BuildClass::Marksman,
        BuildClass::MageBurst,
        BuildClass::MageBattle,
        BuildClass::MageArtillery,
        BuildClass::AssassinAd,
        BuildClass::Bruiser,
        BuildClass::ApBruiser,
        BuildClass::Tank,
        BuildClass::Enchanter,
        BuildClass::SupportTank,
    ];
}

impl From<BuildClass> for ItemStyle {
    fn from(class: BuildClass) -> Self {
        match class {
            BuildClass::Marksman => ItemStyle::Marksman,
            BuildClass::MageBurst => ItemStyle::MageBurst,
            BuildClass::MageBattle => ItemStyle::MageBattle,
            BuildClass::MageArtillery => ItemStyle::MageArtillery,
            BuildClass::AssassinAd => ItemStyle::AssassinAd,
            BuildClass::Bruiser => ItemStyle::Bruiser,
            BuildClass::ApBruiser => ItemStyle::ApBruiser,
            BuildClass::Tank => ItemStyle::Tank,
            BuildClass::Enchanter => ItemStyle::Enchanter,
            BuildClass::SupportTank => ItemStyle::SupportTank,
        }
    }
}
