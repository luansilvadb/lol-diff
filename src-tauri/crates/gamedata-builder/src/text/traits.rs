//! The traits of a champion's kit, detected with keyword rules, so they work for every champion
//! without a hand-written table — including new ones after a patch.

use gamedata::OrderedMap;
use lazy_regex::{regex, Regex};

use super::plain;
use crate::model::{DdChampion, DdSpell};

fn spell_rules() -> [(&'static str, &'static Regex); 11] {
    [
        (
            "hardCC",
            regex!(
                r"(?-u)\b(stun(s|ned)?|knock(s|ed)? ?(up|back|aside)|airborne|root(s|ed)?|snare|suppress(es|ed)?|charm(s|ed)?|fear(s|ed)?|flee|taunt(s|ed)?|sleep|drowsy|pull(s|ed)?|polymorph|ground(s|ed)?|berserk)\b"i
            ),
        ),
        ("slow", regex!(r"(?-u)\bslow(s|ed|ing)?\b"i)),
        ("dash", regex!(r"(?-u)\b(dash(es)?|leap(s)?|lunge(s)?|blink(s)?|jump(s)?|vault(s)?|teleport(s)?|charges? forward|flies)\b"i)),
        (
            "heal",
            regex!(
                r"(?-u)\b(heal(s|ing)?|restor(e|es|ing) (?u:[^\n\r\x{2028}\x{2029}]){0,25}health|life ?steal|omnivamp|physical vamp|regenerat(e|es|ion))\b"i
            ),
        ),
        ("shield", regex!(r"(?-u)\bshield(s|ed)?\b"i)),
        ("stealth", regex!(r"(?-u)\b(invisib(le|ility)|camouflage(d)?|stealth)\b"i)),
        ("untargetable", regex!(r"(?-u)\buntargetable|invulnerab(le|ility)|stasis\b"i)),
        (
            "percentHp",
            regex!(
                r"(?-u)(maximum|max|missing|current) health (as |in )?(bonus )?(physical|magic|true )?damage|% of (the )?target's (maximum|max|missing|current) health"i
            ),
        ),
        ("trueDamage", regex!(r"(?-u)true damage"i)),
        ("execute", regex!(r"(?-u)\bexecute(s|d)?\b"i)),
        ("zone", regex!(r"(?-u)\b(zone|field|area for [0-9]|pool|wall)\b"i)),
    ]
}

// The spell's longest range; values from 25000 on mean "anywhere". Like Math.max of an empty
// list, a spell with no range left reaches -infinity.
fn reach(spell: &DdSpell) -> f64 {
    let ranges = spell.range.as_deref().unwrap_or(&[0.0]);
    ranges.iter().copied().filter(|range| *range < 25000.0).fold(f64::NEG_INFINITY, f64::max)
}

/// Counts of abilities that have each trait, plus range figures.
pub fn champion_traits(champion: &DdChampion) -> OrderedMap<f64> {
    let spells = champion.spells.iter().map(|s| format!("{} {}", s.description, s.tooltip.as_deref().unwrap_or("")));
    let texts: Vec<String> = spells.chain([champion.passive.description.clone()]).map(|text| plain(&text)).collect();
    let mut traits: OrderedMap<f64> = spell_rules()
        .iter()
        .map(|(name, rule)| (name.to_string(), texts.iter().filter(|text| rule.is_match(text)).count() as f64))
        .collect();
    let long_range = champion.spells.iter().filter(|spell| reach(spell) >= 1000.0).count();
    traits.insert("longRange".into(), long_range as f64);
    if let Some(range) = champion.stats.get("attackrange") {
        traits.insert("range".into(), *range);
    }
    traits
}
