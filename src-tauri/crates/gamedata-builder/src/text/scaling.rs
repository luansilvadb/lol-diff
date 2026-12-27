//! What a champion's abilities scale with, read from the fork's ability data: the damage ratios
//! (AP, AD) and how much the kit leans on basic attacks, on-hit effects and critical strikes.
//! No recommendation reads it any more. It stays because the published format has it, and the
//! publisher holds a build whose champions lost it.

use gamedata::ChampionScaling;
use lazy_regex::regex;

use crate::js;
use crate::model::{AbilityForm, MerakiChampion, Modifier};

const SLOTS: [&str; 5] = ["P", "Q", "W", "E", "R"];
/// One ability counts at most this much: "total damage" rows of multi-hit abilities would
/// otherwise outweigh the rest of the kit.
const RATIO_CAP: f64 = 150.0;

// The modifiers of every damage row of one ability.
fn damage_modifiers(forms: &[AbilityForm]) -> impl Iterator<Item = &Modifier> {
    forms
        .iter()
        .flat_map(|form| form.effects.iter().flatten())
        .flat_map(|effect| effect.leveling.iter().flatten())
        .filter(|row| regex!(r"(?-u)damage"i).is_match(row.attribute.as_deref().unwrap_or("")))
        .flat_map(|row| row.modifiers.iter().flatten())
}

// The highest AP and AD damage ratio (%, at maximum rank) of one ability.
fn ratios(forms: &[AbilityForm]) -> (f64, f64) {
    let (mut ap, mut ad) = (0.0_f64, 0.0_f64);
    for modifier in damage_modifiers(forms) {
        let unit = modifier.units.as_ref().and_then(|units| units.last()).and_then(|unit| unit.as_deref());
        let unit = regex!(r"[\s\x{FEFF}--\x{85}]+").replace_all(unit.unwrap_or(""), " ");
        let value = modifier.values.as_ref().and_then(|values| values.last().copied()).flatten().unwrap_or(0.0);
        match js::trim(&unit) {
            "% AP" => ap = ap.max(value),
            "% AD" | "% bonus AD" => ad = ad.max(value),
            _ => {}
        }
    }
    (ap.min(RATIO_CAP), ad.min(RATIO_CAP))
}

/// None when the fork does not list the champion or has no abilities for it.
pub fn champion_scaling(meraki: Option<&MerakiChampion>) -> Option<ChampionScaling> {
    let abilities = meraki?.abilities.as_ref()?;
    let mut out = ChampionScaling { ap: 0.0, ad: 0.0, attack: 0, on_hit: 0, attack_speed: 0, crit: 0, crit_chance: 0 };
    for slot in SLOTS {
        let forms = abilities.get(slot).map_or(&[][..], Vec::as_slice);
        let effects = forms.iter().flat_map(|form| form.effects.iter().flatten());
        let text = effects.map(|e| e.description.as_deref().unwrap_or("")).collect::<Vec<_>>().join(" ");
        let (ap, ad) = ratios(forms);
        out.ap += ap;
        out.ad += ad;
        out.attack += u32::from(regex!(r"(?-u)basic attack|on-hit|attack speed"i).is_match(&text));
        out.on_hit += u32::from(regex!(r"(?-u)on-hit"i).is_match(&text));
        out.attack_speed += u32::from(regex!(r"(?-u)bonus attack speed"i).is_match(&text));
        out.crit += u32::from(regex!(r"(?-u)critical(ly)? strike"i).is_match(&text));
        out.crit_chance += u32::from(regex!(r"(?-u)critical strike chance"i).is_match(&text));
    }
    out.ap = js::round(out.ap);
    out.ad = js::round(out.ad);
    Some(out)
}
