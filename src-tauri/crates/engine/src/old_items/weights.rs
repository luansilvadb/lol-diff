//! Stat weights per item style: how much each point of a stat matters to it (absent: none).

use crate::ItemStyle;

pub fn weights(style: ItemStyle) -> &'static [(&'static str, f64)] {
    use ItemStyle as S;
    match style {
        S::Marksman => &[("ad", 1.0), ("as", 1.0), ("crit", 1.2), ("lifesteal", 0.5), ("armorPen", 0.7), ("msPct", 0.3)],
        S::MageBurst => &[("ap", 1.1), ("magicPen", 0.5), ("magicPenFlat", 1.0), ("haste", 0.8), ("mana", 0.6)],
        S::MageBattle => &[("ap", 1.0), ("hp", 0.7), ("haste", 0.7), ("magicPen", 0.6), ("mana", 0.3), ("omnivamp", 0.3)],
        S::MageArtillery => &[("ap", 1.1), ("haste", 1.0), ("mana", 0.7), ("magicPen", 0.5), ("magicPenFlat", 0.8)],
        S::AssassinAd => &[("ad", 1.1), ("lethality", 1.2), ("haste", 0.8), ("msPct", 0.4), ("armorPen", 0.5)],
        S::Bruiser => &[
            ("ad", 1.0), ("hp", 0.9), ("haste", 0.8), ("armor", 0.35), ("mr", 0.3), ("omnivamp", 0.4),
            ("lifesteal", 0.2), ("as", 0.2), ("armorPen", 0.4),
        ],
        S::ApBruiser => &[
            ("ap", 1.0), ("hp", 0.8), ("haste", 0.6), ("armor", 0.3), ("mr", 0.3), ("omnivamp", 0.5),
            ("magicPen", 0.4), ("as", 0.2),
        ],
        S::Tank => &[("hp", 1.0), ("armor", 1.0), ("mr", 1.0), ("haste", 0.6)],
        S::Enchanter => &[("hsp", 1.2), ("haste", 1.0), ("ap", 0.5), ("manaRegen", 1.0), ("mana", 0.3), ("hp", 0.2)],
        S::SupportTank => &[("hp", 0.9), ("armor", 0.8), ("mr", 0.8), ("haste", 0.8)],
        S::Onhit => &[("ad", 0.9), ("as", 1.1), ("lifesteal", 0.5), ("hp", 0.3), ("crit", 0.3), ("armorPen", 0.3), ("haste", 0.2)],
        S::CritFighter => &[("ad", 1.0), ("as", 0.8), ("crit", 1.2), ("lifesteal", 0.5), ("armorPen", 0.5), ("hp", 0.25)],
        S::ApAttacker => &[("ap", 1.0), ("as", 0.9), ("haste", 0.4), ("magicPen", 0.5), ("magicPenFlat", 0.7), ("ad", 0.2)],
        S::CasterAd => &[("ad", 1.1), ("haste", 1.0), ("mana", 0.5), ("armorPen", 0.6), ("lethality", 0.4), ("hp", 0.3)],
    }
}

/// The weight of a stat for a style; NaN when the style gives it none.
pub fn weight(style: ItemStyle, stat: &str) -> f64 {
    weights(style).iter().find(|(name, _)| *name == stat).map_or(f64::NAN, |(_, w)| *w)
}
