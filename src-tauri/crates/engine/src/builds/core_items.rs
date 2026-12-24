//! Data: proven core items per style, best first. Stat value alone misses what passives give
//! (Trinity Force's Spellblade, Sterak's Gage's lifeline), so these get a bonus.

use crate::ItemStyle;

pub(super) fn core_items(style: ItemStyle) -> &'static [&'static str] {
    use ItemStyle as S;
    match style {
        S::Bruiser => &["Trinity Force", "Sundered Sky", "Black Cleaver", "Sterak's Gage", "Death's Dance", "Spear of Shojin",
            "Eclipse", "Hullbreaker", "Titanic Hydra", "Ravenous Hydra"],
        S::Marksman => &["Infinity Edge", "Kraken Slayer", "Yun Tal Wildarrows", "The Collector", "Phantom Dancer",
            "Lord Dominik's Regards", "Bloodthirster", "Runaan's Hurricane", "Statikk Shiv", "Navori Flickerblade"],
        S::AssassinAd => &["Youmuu's Ghostblade", "Profane Hydra", "Voltaic Cyclosword", "Edge of Night", "Serylda's Grudge",
            "Axiom Arc", "Hubris", "The Collector", "Eclipse"],
        S::MageBurst => &["Stormsurge", "Shadowflame", "Malignance", "Rabadon's Deathcap", "Void Staff", "Zhonya's Hourglass",
            "Lich Bane", "Blackfire Torch"],
        S::MageBattle => &["Liandry's Torment", "Rylai's Crystal Scepter", "Malignance", "Cosmic Drive", "Rabadon's Deathcap",
            "Void Staff", "Zhonya's Hourglass", "Blackfire Torch"],
        S::MageArtillery => &["Malignance", "Blackfire Torch", "Shadowflame", "Rabadon's Deathcap", "Void Staff",
            "Liandry's Torment"],
        S::ApBruiser => &["Riftmaker", "Liandry's Torment", "Hextech Rocketbelt", "Cosmic Drive", "Nashor's Tooth",
            "Zhonya's Hourglass", "Rabadon's Deathcap"],
        S::Onhit => &["Blade of The Ruined King", "Guinsoo's Rageblade", "Kraken Slayer", "Terminus", "Wit's End",
            "Immortal Shieldbow", "Death's Dance", "Experimental Hexplate", "Runaan's Hurricane", "Phantom Dancer"],
        S::CritFighter => &["Infinity Edge", "Blade of The Ruined King", "Immortal Shieldbow", "Kraken Slayer",
            "Death's Dance", "Phantom Dancer", "The Collector", "Lord Dominik's Regards", "Bloodthirster", "Trinity Force"],
        S::ApAttacker => &["Nashor's Tooth", "Guinsoo's Rageblade", "Rabadon's Deathcap", "Shadowflame",
            "Zhonya's Hourglass", "Void Staff", "Lich Bane", "Terminus"],
        S::CasterAd => &["Trinity Force", "Manamune", "Spear of Shojin", "Serylda's Grudge", "Bloodthirster",
            "Essence Reaver", "Black Cleaver"],
        S::Tank => &["Heartsteel", "Sunfire Aegis", "Jak'Sho, The Protean", "Hollow Radiance", "Unending Despair",
            "Randuin's Omen", "Kaenic Rookern", "Force of Nature", "Warmog's Armor", "Dead Man's Plate"],
        S::Enchanter | S::SupportTank => &[],
    }
}
