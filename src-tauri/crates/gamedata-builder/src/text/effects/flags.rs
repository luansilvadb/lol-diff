//! Flags the full texts settle better than the shop's short ones. Only called for items with
//! effects in the game's files; the others keep the flags read from that short text.

use gamedata::OrderedMap;
use lazy_regex::{regex, Regex};

use super::damage;
use super::reading::Effect;
use crate::text::{Markup, Stat};

// An item whose AD or AP is a share of the owner's mana.
fn scales_with_mana(effect: &Effect, markup: &Markup) -> bool {
    let gained = regex!(r"(?i)\bgain #([0-9]+) (?:bonus )?(?:Attack Damage|Ability Power)\b").captures(&effect.bare);
    let value = gained.and_then(|found| found.get(1)?.as_str().parse::<usize>().ok());
    let value = value.and_then(|index| markup.values.get(index));
    let by_value = value.is_some_and(|value| value.melee.terms.iter().any(|term| term.stat == Stat::Mana));
    by_value || regex!(r"(?i)(Attack Damage|Ability Power) equal to #[0-9]+% (bonus |max )?Mana").is_match(&effect.bare)
}

// Healing in a fight; not regeneration out of combat (Warmog's Armor) or a revive.
fn heals(had: bool, text: &str) -> bool {
    (had || regex!(r"(?i)\bheals? you(rself)?\b|\bheal #[0-9]+ Health|omnivamp").is_match(text))
        && !regex!(r"(?i)have not taken damage|resurrect|lethal damage").is_match(text)
}

// The flags the full texts settle, whatever was read before.
fn settled(flags: &OrderedMap<bool>, effects: &[Markup], values: &OrderedMap<f64>) -> [(&'static str, bool); 10] {
    let read: Vec<Effect> = effects.iter().map(Effect::of).collect();
    let text = read.iter().map(|effect| effect.bare.as_str()).collect::<Vec<_>>().join(" ");
    let has = |pattern: &Regex| pattern.is_match(&text);
    let had = |flag: &str| flags.get(flag) == Some(&true);
    let value = |key: &str| values.get(key).is_some_and(|v| *v != 0.0);
    [
        ("maxHpDamage", value("targetHp") || (had("maxHpDamage") && has(regex!(r"(?i)(target's|enemy's|their) (\w+ )?health")))),
        ("onHitDamage", had("onHitDamage") || value("onHit") || read.iter().any(damage::attack_takes_health)),
        ("burn", had("burn") || has(regex!(r"(?i)\bburns?\b")) || read.iter().any(damage::over_time)),
        ("damageAmp", had("damageAmp") || value("amp")),
        // Armor and magic resist reduction help different damage.
        ("armorShred", value("armorShred") || (had("armorShred") && !value("mrShred") && has(regex!(r"(?i)armor")))),
        ("mrShred", value("mrShred") || (had("armorShred") && has(regex!(r"(?i)magic resist")))),
        ("healSelf", heals(had("healSelf"), &text)),
        ("execute", has(regex!(r"(?i)\bexecutes? (them|(enemy )?champions)"))),
        ("onHitAmp", has(regex!(r"(?i)appl(y|ies) on-hit effects"))),
        ("manaScaling", read.iter().zip(effects).any(|(effect, markup)| scales_with_mana(effect, markup))),
    ]
}

pub fn refine_flags(flags: &OrderedMap<bool>, effects: &[Markup], values: &OrderedMap<f64>) -> OrderedMap<bool> {
    let mut out = flags.clone();
    for (flag, on) in settled(flags, effects, values) {
        if on {
            out.insert(flag.to_string(), true);
        } else {
            out.shift_remove(flag);
        }
    }
    out
}
