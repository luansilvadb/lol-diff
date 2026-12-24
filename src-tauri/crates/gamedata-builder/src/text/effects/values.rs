//! The numbers of one effect text. The readers give None when the text says nothing of their
//! kind: 0 is a value they read.

use gamedata::ItemEffectText;
use lazy_regex::{regex, Captures, Regex};

use crate::js::{max, number_to_string, parse_number};

// "9% (melee) / 6% (ranged)" and "150–200" become one number (the mean) for the rules below.
fn flatten(text: &str) -> String {
    let mean = |a: &str, b: &str| number_to_string((parse_number(a) + parse_number(b)) / 2.0);
    let text = regex!(r"([0-9.]+)–([0-9.]+)").replace_all(text, |c: &Captures| mean(&c[1], &c[2]));
    regex!(r"([0-9.]+)(%?)( AD)? \(melee\) / ([0-9.]+)%?(?: AD)? \(ranged\)")
        .replace_all(&text, |c: &Captures| {
            let ad = c.get(3).map_or("", |m| m.as_str());
            format!("{}{}{ad}", mean(&c[1], &c[4]), &c[2])
        })
        .into_owned()
}

fn number_in(text: &str, pattern: &Regex) -> Option<f64> {
    pattern.captures(text).map(|c| parse_number(&c[1]))
}

fn ap_ratio(text: &str) -> f64 {
    number_in(text, regex!(r"\(\+ ([0-9.]+)% AP\)")).unwrap_or(0.0)
}

fn spellblade(name: &str, text: &str) -> Option<f64> {
    let base = (name == "Spellblade").then(|| number_in(text, regex!(r"deals ([0-9.]+)% base AD"))).flatten();
    // 1% AP is counted as 4% base AD: about what an AP build's ability power is to its base AD.
    base.map(|base| base + 4.0 * ap_ratio(text))
}

// Bonus damage of the owner's basic attacks (not against wards or structures).
fn on_hit(text: &str) -> Option<f64> {
    if !regex!(r"(?-u)basic attack"i).is_match(text) || regex!(r"turret|to wards").is_match(text) {
        return None;
    }
    let pattern = regex!(r"deal(?:s|ing)? ([0-9.]+) (?:\(\+ [^)]*\) )?bonus (?:magic|physical|true) damage");
    // An empowered attack now and then, not every attack.
    let sometimes = regex!(r"(?-u)next ([0-9]+ )?basic attacks?|fully Energized|At [0-9]+ stacks"i);
    number_in(text, pattern).map(|damage| (damage + ap_ratio(text)) / if sometimes.is_match(text) { 3.0 } else { 1.0 })
}

// Damage in % of the target's health; over time, all the ticks together.
fn target_hp(text: &str) -> Option<f64> {
    let percent = number_in(text, regex!(r"([0-9.]+)% of (?:the )?target's (?:current|maximum) health"))?;
    let ticks = regex!(r"every ([0-9.]+) seconds over ([0-9.]+) seconds").captures(text);
    Some(percent * ticks.map_or(1.0, |t| parse_number(&t[2]) / parse_number(&t[1])))
}

// Increased damage: the percentage itself, or the total it stacks up to.
fn amp(text: &str) -> Option<f64> {
    let says_so = regex!(r"increased ((?-u:\w)+ )?damage|damage dealt to them by");
    let percentages = regex!(
        r"([0-9.]+)% (?:\(\+ [^)]*\) )?(?:[a-z' ]{0,40} )?increased (?:(?-u:\w)+ )?damage|total (?:increase )?of ([0-9.]+)%|damage dealt to them by ([0-9.]+)%"
    );
    let mut amp: Option<f64> = None;
    for sentence in text.split(". ").filter(|sentence| says_so.is_match(sentence)) {
        let found = percentages.captures_iter(sentence).filter_map(|c| c.get(1).or_else(|| c.get(2)).or_else(|| c.get(3)));
        let found: Vec<f64> = found.map(|m| parse_number(m.as_str())).collect();
        if !found.is_empty() {
            amp = Some(found.into_iter().fold(amp.filter(|v| !v.is_nan()).unwrap_or(0.0), max));
        }
    }
    amp
}

/// The values of one effect, in the order their keys are first met.
pub(super) fn values_of(effect: &ItemEffectText) -> Vec<(&'static str, f64)> {
    let text = flatten(&effect.text);
    let blade = spellblade(&effect.name, &text);
    let shred = regex!(r"% (armor|magic resistance) reduction, up to ([0-9.]+)%").captures(&text);
    let shred_key = shred.as_ref().map_or("mrShred", |c| if &c[1] == "armor" { "armorShred" } else { "mrShred" });
    let read = [
        ("spellblade", blade),
        // A Spellblade's damage is not counted a second time as on-hit damage.
        ("onHit", if blade.is_none() { on_hit(&text) } else { None }),
        ("targetHp", target_hp(&text)),
        ("amp", amp(&text)),
        (shred_key, shred.as_ref().map(|c| parse_number(&c[2]))),
        ("penPct", number_in(&text, regex!(r"([0-9.]+)% resistances penetration"))),
        ("apMult", number_in(&text, regex!(r"(?-u)your ability power by ([0-9.]+)%"i))),
    ];
    read.into_iter().filter_map(|(key, value)| Some((key, value?))).collect()
}
