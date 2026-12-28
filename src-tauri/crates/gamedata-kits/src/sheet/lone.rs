//! A figure the words keep for a single enemy ("increased to X if it hits only a single enemy"):
//! what it deals over the ordinary blow lands on one target, and only with nobody beside it.

use gamedata::kit::{Ability, Mechanic, Slot, Trigger, When};
use lazy_regex::regex;

use crate::complement::whose;
use crate::formula::algebra;
use crate::game::Records;
use crate::strings::Strings;
use crate::text;

/// The name of the figure that only one enemy takes.
fn kept_for_one(sentence: &str) -> Option<&str> {
    let one = regex!(
        r"(?i)\b(?:(?:hits?|strikes?) only|only (?:hits?|strikes?)) (?:a single|one) (?:enemy|champion|target)\b"
    );
    let raised = regex!(r"(?i)\b(?:increased to|instead deals?) @([^@]+)@");
    let found = one.is_match(sentence).then(|| raised.captures(sentence))??;
    found.get(1).map(|name| name.as_str())
}

/// Moves what only a lone target takes from the key to what it sets off on one.
pub fn split(records: &Records, strings: &Strings, abilities: &mut [Ability], mechanics: &mut Vec<Mechanic>) {
    for ability in abilities.iter_mut().filter(|ability| ability.slot != Slot::P) {
        let Some(spell) = records.named(&ability.spell) else { continue };
        let words = text::tokenize(&super::tooltip(strings, spell).0);
        let Some(name) = words.sentences.iter().find_map(|sentence| kept_for_one(&sentence.text)) else { continue };
        // Who counts as beside the target: those the key itself would get to.
        let Some(within) = ability.width else { continue };
        let Some(at) = ability.hits.iter().position(|hit| hit.source == name) else { continue };
        let ordinary = |kind| ability.hits.iter().find(move |hit| hit.kind == kind && hit.source != name);
        let base = ability.hits.get(at).and_then(|hit| ordinary(hit.kind)).filter(|base| base.when == When::Always);
        let Some(less) = base.map(|base| algebra::scale(base.formula.clone(), -1.0)) else { continue };
        let mut more = ability.hits.remove(at);
        more.formula = algebra::add(std::mem::take(&mut more.formula), less);
        more.when = When::Always;
        let hits = vec![whose::lent(records, ability, &more)];
        mechanics.push(Mechanic::OnLone { on: vec![Trigger::Hit(ability.slot)], within, hits });
    }
}

#[cfg(test)]
mod tests {
    use super::kept_for_one;

    #[test]
    fn only_the_figure_said_for_a_single_enemy_is_kept_for_one() {
        let mordekaiser = "dealing @QDamage@ magic damage, increased to @Empowered@ if it hits only a single enemy";
        assert_eq!(kept_for_one(mordekaiser), Some("Empowered"));
        let karthus = "If the blast hits only one enemy, it instead deals @QSingleTargetDamage@ magic damage";
        assert_eq!(kept_for_one(karthus), Some("QSingleTargetDamage"));
        assert_eq!(kept_for_one("dealing @QDamage@ magic damage, increased to @Max@ if it hits a champion"), None);
        assert_eq!(kept_for_one("If it hits only one enemy, it heals"), None);
    }
}
