//! Flags the full texts settle better than Data Dragon's short ones. Only called for items
//! Meraki knows; the others keep the flags read from Riot's text.

use gamedata::{ItemEffectText, OrderedMap};
use lazy_regex::{regex, Regex};

pub fn refine_flags(flags: &OrderedMap<bool>, effects: &[ItemEffectText], values: &OrderedMap<f64>) -> OrderedMap<bool> {
    let text = effects.iter().map(|e| e.text.as_str()).collect::<Vec<_>>().join(" ");
    let has = |pattern: &Regex| pattern.is_match(&text);
    let had = |flag: &str| flags.get(flag) == Some(&true);
    let value = |key: &str| values.get(key).is_some_and(|v| *v != 0.0 && !v.is_nan());
    let rules = [
        ("maxHpDamage", value("targetHp") || (had("maxHpDamage") && has(regex!(r"target's ((?-u:\w)+ )?health")))),
        ("onHitDamage", had("onHitDamage") || value("onHit")),
        ("burn", had("burn") || has(regex!(r"(?-u)\bburns?\b"i))),
        ("damageAmp", had("damageAmp") || value("amp")),
        // Armour and magic resist reduction help different damage.
        ("armorShred", value("armorShred") || (had("armorShred") && !value("mrShred") && has(regex!(r"(?-u)armor"i)))),
        ("mrShred", value("mrShred") || (had("armorShred") && has(regex!(r"(?-u)magic resistance"i)))),
        // Healing in a fight; not regeneration out of combat (Warmog's Armor) or a revive.
        (
            "healSelf",
            (had("healSelf") || has(regex!(r"(?-u)heals? you(rself)?\b|omnivamp"i)))
                && !has(regex!(r"(?-u)has not been taken|resurrection"i)),
        ),
        ("execute", has(regex!(r"(?-u)execute them"i))),
        ("onHitAmp", has(regex!(r"(?-u)appl(y|ies) on-hit effects"i))),
        ("manaScaling", has(regex!(r"(?-u)(attack damage|ability power) equal to [0-9.]+% (maximum|bonus) mana"i))),
    ];
    let mut out = flags.clone();
    for (flag, on) in rules {
        if on {
            out.insert(flag.to_string(), true);
        } else {
            out.shift_remove(flag);
        }
    }
    out
}
