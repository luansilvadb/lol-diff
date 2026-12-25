//! The damage an effect adds: a Spellblade's, the on-hit damage of attacks, damage by the
//! target's health and damage over time.

use lazy_regex::regex;

use super::reading::Effect;
use crate::text::{Scope, Stat};

/// 1% AP is counted as 4% base AD: about what an AP build's ability power is to its base AD.
const AP_IN_BASE_AD: f64 = 4.0;

/// An empowered attack comes now and then, not every time.
const ATTACKS_PER_PROC: f64 = 3.0;

pub(super) fn spellblade(effect: &Effect) -> Option<f64> {
    if effect.name != "Spellblade" {
        return None;
    }
    let damage = regex!(r"(?i)\bdeals <(?:physical|magic)Damage>\s*#([0-9]+)").captures(&effect.tagged)?;
    let index = damage.get(1)?.as_str();
    let base = effect.ratio(index, Stat::AttackDamage, Scope::Base);
    let ap = effect.ratio(index, Stat::AbilityPower, Scope::Total);
    (base > 0.0 || ap > 0.0).then_some(base + AP_IN_BASE_AD * ap)
}

fn not_on_champions(effect: &Effect) -> bool {
    regex!(r"(?i)\b(?:turrets?|structures?|wards?)\b").is_match(&effect.bare)
}

/// Damage that goes on for some seconds, as a burn does.
pub(super) fn over_time(effect: &Effect) -> bool {
    let lasting = regex!(
        r"(?i)\bdeals? (?:an additional )?<(?:physical|magic|true)Damage>[^<]*</(?:physical|magic|true)Damage> (?:per second for|over) #[0-9]+ seconds"
    );
    !not_on_champions(effect) && lasting.is_match(&effect.tagged)
}

/// Whether an attack itself deals a share of the target's health.
pub(super) fn attack_takes_health(effect: &Effect) -> bool {
    regex!(r"(?i)\b(?:attacks deal|energized attack deals) #[0-9]+%").is_match(&effect.bare)
}

// How many attacks share what an empowered one adds; 1 for what every attack adds.
fn attacks_per_proc(effect: &Effect) -> f64 {
    let sometimes = regex!(
        r"(?i)next (?:\w+ )?(?:basic )?attacks?\b|Energized|every (?:third|fifth) attack|at [0-9]+ stacks"
    );
    if sometimes.is_match(&effect.bare) { ATTACKS_PER_PROC } else { 1.0 }
}

// Bonus damage of the owner's attacks: not of a spell or item of its own, and not an ally's.
fn of_attacks(sentence: &str) -> bool {
    regex!(r"(?i)\battacks?\b|Energized|On-Hit").is_match(sentence)
        && !regex!(r"(?i)\btheir (?:next )?(?:damaging )?attack|\ballies\b").is_match(sentence)
}

/// Flat damage and ability power ratio an attack adds (other ratios are left to the engine).
pub(super) fn on_hit(effect: &Effect) -> Option<f64> {
    if not_on_champions(effect) {
        return None;
    }
    let dealt = regex!(
        r"(?i)\b(?:deals?|dealing|applies) (an additional )?<(?:physical|magic|true)Damage>\s*#([0-9]+)(%?)"
    );
    let energized = effect.bare.contains("Energized");
    let mut found: Option<f64> = None;
    for sentence in Effect::sentences(&effect.tagged).filter(|sentence| of_attacks(sentence)) {
        for hit in dealt.captures_iter(sentence) {
            let (Some(index), Some(sign)) = (hit.get(2), hit.get(3)) else { continue };
            // "15 bonus damage", or "70 plus 6% of your max Health as bonus damage".
            let after = &sentence[index.end()..];
            let extra = regex!(r"^(?:\s+bonus\b|\s+plus\b.*\bbonus\b)").is_match(after);
            if !sign.as_str().is_empty() || !(extra || energized || hit.get(1).is_some()) {
                continue;
            }
            let damage = effect.number(index.as_str()) + effect.ratio(index.as_str(), Stat::AbilityPower, Scope::Total);
            found = Some(found.unwrap_or(0.0).max(damage));
        }
    }
    found.filter(|damage| *damage > 0.0).map(|damage| damage / attacks_per_proc(effect))
}

/// Damage in % of the target's health; over time, all the ticks together; of an empowered
/// attack, its share of each attack.
pub(super) fn target_hp(effect: &Effect) -> Option<f64> {
    let damage = regex!(
        r"(?i)#([0-9]+)% (?:of )?(?:(?:the )?(?:target's|enemy's|their) )?(?:max|maximum|current) Health(?: (?:physical|magic|true))?(?: damage| as bonus (?:(?:physical|magic|true) )?damage)"
    );
    let found = damage.captures(&effect.bare)?;
    let (whole, index) = (found.get(0)?, found.get(1)?);
    let over = regex!(r"(?i)^ per second for #([0-9]+) seconds").captures(&effect.bare[whole.end()..]);
    let ticks = over.and_then(|over| over.get(1)).map_or(1.0, |index| effect.number(index.as_str()));
    Some(effect.number(index.as_str()) * ticks / attacks_per_proc(effect))
}
