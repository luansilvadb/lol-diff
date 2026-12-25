//! What an effect multiplies or takes away: increased damage, resistance reduction, penetration
//! and ability power.

use lazy_regex::regex;

use super::conditions::{growth_share, low_health_share};
use super::reading::Effect;

// The number of times the effect stacks, 1 when it does not.
fn stacks(effect: &Effect) -> f64 {
    let times = regex!(r"(?i)stacks #([0-9]+) times").captures(&effect.bare);
    times.and_then(|found| found.get(1)).map_or(1.0, |index| effect.number(index.as_str()))
}

// The increase one sentence speaks of, before what a condition on the target leaves of it.
fn amp_in(effect: &Effect, sentence: &str) -> Option<f64> {
    // "damage" in lower case: "increased Attack Damage" is a stat, not more damage dealt.
    let said = regex!(r"#([0-9]+)% (?i:(bonus|increased|more)) (?:(\w+) )?damage\b");
    let mut found: Vec<f64> = Vec::new();
    for hit in said.captures_iter(sentence) {
        // "5% bonus true damage" is an amount of damage, not an increase.
        let typed = hit.get(3).is_some_and(|kind| ["physical", "magic", "true"].contains(&kind.as_str()));
        if typed && hit.get(2).is_some_and(|word| word.as_str() == "bonus") {
            continue;
        }
        let (Some(whole), Some(index)) = (hit.get(0), hit.get(1)) else { continue };
        found.push(effect.number(index.as_str()) * growth_share(sentence, &sentence[..whole.start()]));
    }
    let total = if found.is_empty() { None } else { regex!(r"damage, up to #([0-9]+)%").captures(sentence) };
    let vulnerable = regex!(r"#([0-9]+)% Vulnerable").captures(sentence);
    let also = [total, vulnerable].into_iter().filter_map(|hit| hit?.get(1));
    found.extend(also.map(|index| effect.number(index.as_str())));
    let stacked = regex!(r"(?i)\bincreases your .{0,60}?damage by #([0-9]+)%").captures(sentence);
    let stacked = stacked.and_then(|hit| hit.get(1)).map(|index| effect.number(index.as_str()) * stacks(effect));
    found.into_iter().chain(stacked).reduce(f64::max)
}

/// Increased damage: the percentage itself, or the total it stacks up to; of a conditional one,
/// what it yields on average.
pub(super) fn amp(effect: &Effect) -> Option<f64> {
    let each = Effect::sentences(&effect.bare).filter_map(|sentence| {
        amp_in(effect, sentence).map(|amp| amp * low_health_share(effect, sentence))
    });
    each.reduce(f64::max)
}

/// Percent reduction of the target's resistance at full stacks, with which one.
pub(super) fn shred(effect: &Effect) -> Option<(&'static str, f64)> {
    let cut = regex!(r"(?i)\breduces .{0,30}?(Armor|Magic Resist) by #([0-9]+)%").captures(&effect.bare)?;
    let key = if cut.get(1)?.as_str().eq_ignore_ascii_case("armor") { "armorShred" } else { "mrShred" };
    Some((key, effect.number(cut.get(2)?.as_str()) * stacks(effect)))
}

/// Penetration of both resistances at full stacks.
pub(super) fn penetration(effect: &Effect) -> Option<f64> {
    let both = effect.bare.contains("Armor Penetration") && effect.bare.contains("Magic Penetration");
    let most = regex!(r"up to #([0-9]+)%").captures(&effect.bare).filter(|_| both)?;
    Some(effect.number(most.get(1)?.as_str()))
}

pub(super) fn ap_multiplier(effect: &Effect) -> Option<f64> {
    let more = regex!(r"(?i)Ability Power by #([0-9]+)%|\bgain #([0-9]+)% Ability Power").captures(&effect.bare)?;
    Some(effect.number(more.get(1).or_else(|| more.get(2))?.as_str()))
}
