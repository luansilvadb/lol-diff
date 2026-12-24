//! What an item's passives and actives are worth to a build class on top of its stats: each
//! kind of effect has a value in thousands of gold for the classes that use it, scaled by the
//! effect's own number where the database has one.

use gamedata::Item;

use crate::attributes::ItemNumbers;
use crate::js::{max, min, truthy};
use crate::ItemStyle;
use ItemStyle::{
    ApAttacker as ApA, ApBruiser as ApB, AssassinAd as Ass, Bruiser as Bru, CasterAd as Cas, CritFighter as Crf,
    MageArtillery as Art, MageBattle as Bat, MageBurst as Bur, Marksman as Mar, Onhit as Hit, SupportTank as Sup, Tank,
};

const DEALERS: &[ItemStyle] = &[Mar, Ass, Bru, Hit, Crf, Cas, ApB, ApA, Bur, Bat, Art];

// (flag, value, styles that use it), in the order the values are added in.
const EFFECTS: &[(&str, f64, &[ItemStyle])] = &[
    // Bonus damage on every attack: for those who attack all fight long.
    ("onHitDamage", 0.5, &[Mar, Bru, ApB, Hit, Crf, ApA]),
    // An empowered attack after each ability.
    ("spellblade", 0.6, &[Bru, ApB, Ass, Bur, Tank, Crf, Cas]),
    // Damage over time, strongest in long fights and on area abilities.
    ("burn", 0.5, &[Bat, Art, ApB, Tank, Sup]),
    // On-hit effects applied a second time, or by extra bolts (Guinsoo's Rageblade, Runaan's Hurricane).
    ("onHitAmp", 0.5, &[Hit, ApA]),
    // Damage that grows with the mana the item itself builds up (Manamune, Archangel's Staff).
    ("manaScaling", 0.9, &[Cas, Bur, Bat, Art]),
    ("apMultiplier", 0.4, &[Bur, Bat, Art, ApB, ApA]),
    ("damageAmp", 0.4, DEALERS),
    ("maxHpDamage", 0.3, DEALERS),
    ("armorShred", 0.3, &[Mar, Ass, Bru, Hit, Crf, Cas]),
    ("mrShred", 0.3, &[Bur, Bat, Art, ApB, ApA]),
    ("execute", 0.2, DEALERS),
    ("healSelf", 0.4, &[Bru, ApB, Tank, Sup, Hit, Crf]),
    ("shieldSelf", 0.3, &[Mar, Ass, Hit, Crf, Bru, ApB, Tank, Sup]),
    ("slowOnHit", 0.25, &[Bru, ApB, Tank, Sup, Bat]),
];

// The number of an effect kind and its typical size.
fn typical(kind: &str) -> Option<(&'static str, f64)> {
    Some(match kind {
        "onHitDamage" => ("onHit", 40.0),
        "spellblade" => ("spellblade", 175.0),
        "maxHpDamage" => ("targetHp", 6.0),
        "damageAmp" => ("amp", 10.0),
        "armorShred" => ("armorShred", 30.0),
        "mrShred" => ("mrShred", 30.0),
        "apMultiplier" => ("apMult", 30.0),
        _ => return None,
    })
}

/// How strong the item's effect of this kind is next to a typical one (1 when unknown): an
/// effect is worth its value at that size, and up to 60% more or less with it.
pub fn effect_scale(item: &Item, kind: &str) -> f64 {
    let Some((name, size)) = typical(kind) else { return 1.0 };
    let value = item.value(name);
    if truthy(value) {
        min(1.6, max(0.4, value / size))
    } else {
        1.0
    }
}

/// The score in thousands of gold and the effects that count for this style.
pub fn effect_score(item: &Item, cls: ItemStyle) -> (f64, Vec<&'static str>) {
    let counted: Vec<_> = EFFECTS.iter().filter(|(flag, _, styles)| item.flag(flag) && styles.contains(&cls)).collect();
    let score = counted.iter().fold(0.0, |s, (kind, value, _)| s + value * effect_scale(item, kind));
    (score, counted.iter().map(|(kind, _, _)| *kind).collect())
}
