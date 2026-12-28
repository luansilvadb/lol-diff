//! What the ultimate's state takes from the rest of the kit: the control a key's words say it drops,
//! and what the blows that only land in it no longer get of a stat it cuts.

use gamedata::kit::{Ability, BoostStat, Factor, Mechanic, Scope, Slot, Stat, Term};
use lazy_regex::regex;

use crate::game::Records;
use crate::strings::Strings;
use crate::text;

/// "All Out: ... but no longer Knocks Back or Stuns".
fn lets_go(sentence: &str) -> bool {
    regex!(r"(?i)\bno longer (?:knocks? (?:\w+ )?(?:back|up|aside)|stuns?)\b").is_match(sentence)
}

/// The share of each bonus stat that the ultimate takes from its holder.
fn cuts(ultimate: &Ability) -> Vec<(Stat, f64)> {
    let cut = |boost: &gamedata::kit::Boost| {
        let stat = match boost.stat {
            BoostStat::Armor => Stat::Armor,
            BoostStat::MagicResist => Stat::MagicResist,
            _ => return None,
        };
        let [term] = boost.amount.terms.as_slice() else { return None };
        let own = matches!(term.factors.as_slice(), [Factor::Stat(of)] if of.stat == stat && of.scope == Scope::Bonus);
        let share = term.coef.first().filter(|coef| own && **coef < 0.0)?;
        Some((stat, (-share).min(1.0)))
    };
    ultimate.boosts.iter().filter_map(cut).collect()
}

/// Leaves of `term` what its holder still has of the stats it reads.
fn lessen(term: &mut Term, cuts: &[(Stat, f64)]) {
    for factor in &term.factors {
        let Factor::Stat(of) = factor else { continue };
        let mine = of.scope == Scope::Bonus && !of.target;
        let Some((_, share)) = cuts.iter().find(|(stat, _)| mine && *stat == of.stat) else { continue };
        term.coef.iter_mut().for_each(|coef| *coef *= 1.0 - share);
    }
}

pub fn read(records: &Records, strings: &Strings, abilities: &[Ability], mechanics: &mut Vec<Mechanic>) {
    let Some(ultimate) = abilities.iter().find(|a| a.slot == Slot::R && a.form.is_none()) else { return };
    let cuts = cuts(ultimate);
    let mut window = None;
    for mechanic in mechanics.iter_mut() {
        let Mechanic::During { slot: Slot::R, seconds, hits, .. } = mechanic else { continue };
        window = window.or_else(|| seconds.clone());
        hits.iter_mut().flat_map(|hit| hit.formula.terms.iter_mut()).for_each(|term| lessen(term, &cuts));
    }
    let Some(seconds) = window else { return };
    for ability in abilities.iter().filter(|a| matches!(a.slot, Slot::Q | Slot::W | Slot::E) && a.form.is_none()) {
        let Some(spell) = records.named(&ability.spell) else { continue };
        let words = text::tokenize(&super::tooltip(strings, spell).0);
        if words.sentences.iter().any(|sentence| lets_go(&sentence.text)) {
            let quieted = Mechanic::Quiets { slot: Slot::R, quieted: ability.slot, seconds: seconds.clone() };
            mechanics.push(quieted);
        }
    }
}

#[cfg(test)]
mod tests {
    use gamedata::kit::{Factor, Scope, Stat, StatRef, Term};

    use super::{lessen, lets_go};

    #[test]
    fn a_blow_gets_only_what_the_state_leaves_of_the_resistances_it_cuts() {
        let cuts = [(Stat::Armor, 0.75), (Stat::MagicResist, 0.5)];
        let left = |stat, scope, target| {
            let read = Factor::Stat(StatRef { stat, scope, target });
            let mut term = Term { coef: vec![1.0, 2.0], level: Vec::new(), factors: vec![read] };
            lessen(&mut term, &cuts);
            term.coef
        };
        assert_eq!(left(Stat::Armor, Scope::Bonus, false), [0.25, 0.5]);
        assert_eq!(left(Stat::MagicResist, Scope::Bonus, false), [0.5, 1.0]);
        // The base is not cut, nor the resistances of whoever is hit, nor any other stat.
        assert_eq!(left(Stat::Armor, Scope::Base, false), [1.0, 2.0]);
        assert_eq!(left(Stat::Armor, Scope::Bonus, true), [1.0, 2.0]);
        assert_eq!(left(Stat::Health, Scope::Bonus, false), [1.0, 2.0]);
    }

    #[test]
    fn only_a_key_that_says_it_no_longer_holds_anybody_lets_go() {
        assert!(lets_go("dash speed is increased, but no longer Knocks Back or Stuns"));
        assert!(!lets_go("Enemies hit are Knocked Back and Stunned"));
        assert!(!lets_go("Vi no longer stops at the first enemy"));
    }
}
