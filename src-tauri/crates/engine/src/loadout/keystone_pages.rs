//! A full rune page (without shards) around a champion's own keystone, for when it is not the
//! keystone of its class preset. The secondary tree follows how the champion deals damage.

use serde::Serialize;

use crate::BuildClass;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeystonePage {
    pub tree: &'static str,
    pub keystone: &'static str,
    pub rows: [&'static str; 3],
    pub sub: &'static str,
    pub sub_runes: [&'static str; 2],
}

type Second = (&'static str, [&'static str; 2]);

const SORCERY: Second = ("Sorcery", ["Manaflow Band", "Transcendence"]);
const INSPIRATION: Second = ("Inspiration", ["Magical Footwear", "Biscuit Delivery"]);
const SUPPORT_INSP: Second = ("Inspiration", ["Biscuit Delivery", "Cosmic Insight"]);
const RESOLVE: Second = ("Resolve", ["Bone Plating", "Unflinching"]);
const RESOLVE_WIND: Second = ("Resolve", ["Second Wind", "Overgrowth"]);
const PRECISION_AD: Second = ("Precision", ["Triumph", "Last Stand"]);

/// None for a keystone without a page of its own.
pub fn keystone_page(keystone: &'static str, cls: BuildClass, ap: bool, melee: bool) -> Option<KeystonePage> {
    let tank = matches!(cls, BuildClass::Tank | BuildClass::SupportTank);
    let page = |tree, rows, (sub, sub_runes): Second| Some(KeystonePage { tree, keystone, rows, sub, sub_runes });
    let by_damage = if ap { SORCERY } else { PRECISION_AD };
    match keystone {
        "Conqueror" if ap => page("Precision", ["Presence of Mind", "Legend: Haste", "Last Stand"], SORCERY),
        "Conqueror" if melee => page("Precision", ["Triumph", "Legend: Alacrity", "Last Stand"], RESOLVE),
        "Conqueror" => page("Precision", ["Presence of Mind", "Legend: Haste", "Cut Down"], INSPIRATION),
        "Lethal Tempo" if melee => {
            page("Precision", ["Triumph", "Legend: Alacrity", "Last Stand"], ("Resolve", ["Bone Plating", "Overgrowth"]))
        }
        "Lethal Tempo" => {
            let second = if ap { RESOLVE_WIND } else { INSPIRATION };
            page("Precision", ["Presence of Mind", "Legend: Alacrity", "Cut Down"], second)
        }
        "Fleet Footwork" => page("Precision", ["Presence of Mind", "Legend: Bloodline", "Coup de Grace"], INSPIRATION),
        "Press the Attack" => {
            let second = if ap { RESOLVE_WIND } else { INSPIRATION };
            page("Precision", ["Presence of Mind", "Legend: Bloodline", "Coup de Grace"], second)
        }
        "Electrocute" if ap => page("Domination", ["Taste of Blood", "Grisly Mementos", "Ultimate Hunter"], SORCERY),
        "Electrocute" => page("Domination", ["Sudden Impact", "Grisly Mementos", "Relentless Hunter"], PRECISION_AD),
        "Dark Harvest" => page("Domination", ["Cheap Shot", "Grisly Mementos", "Ultimate Hunter"], by_damage),
        "Hail of Blades" => page("Domination", ["Sudden Impact", "Grisly Mementos", "Relentless Hunter"], by_damage),
        "Arcane Comet" => page("Sorcery", ["Manaflow Band", "Transcendence", "Scorch"], SUPPORT_INSP),
        "Summon Aery" => {
            page("Sorcery", ["Manaflow Band", "Transcendence", "Scorch"], ("Resolve", ["Font of Life", "Revitalize"]))
        }
        "First Strike" => {
            let second = if ap { SORCERY } else { ("Precision", ["Presence of Mind", "Cut Down"]) };
            page("Inspiration", ["Magical Footwear", "Biscuit Delivery", "Cosmic Insight"], second)
        }
        "Grasp of the Undying" if tank => page("Resolve", ["Demolish", "Bone Plating", "Overgrowth"], INSPIRATION),
        "Grasp of the Undying" => {
            page("Resolve", ["Demolish", "Second Wind", "Overgrowth"], ("Precision", ["Triumph", "Legend: Alacrity"]))
        }
        "Aftershock" => page("Resolve", ["Font of Life", "Bone Plating", "Unflinching"], SUPPORT_INSP),
        "Guardian" => page("Resolve", ["Font of Life", "Bone Plating", "Revitalize"], SUPPORT_INSP),
        _ => None,
    }
}
