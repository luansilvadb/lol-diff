//! A bonus the words double while its holder is low on health.

use gamedata::kit::{Boost, Circumstance, Depends};
use lazy_regex::regex;

use super::tokens::{Sentence, Tooltip};
use super::words::lower;
use crate::formula::algebra;

fn says_so(sentence: &Sentence) -> bool {
    let whole = lower(sentence, 0..sentence.text.len());
    regex!(r"\bbonus is doubled (?:if|while|when)\b.*\bbelow\b.*\bhealth\b").is_match(&whole)
}

/// What has no end and is doubled below a share of health is written twice, plain and doubled, with
/// what the doubled one needs. How often its holder is that low is for the fight to weigh.
pub fn doubled_when_low(tooltip: &Tooltip, boosts: &mut Vec<Boost>) -> Vec<Depends> {
    if !tooltip.sentences.iter().any(says_so) {
        return Vec::new();
    }
    let lasting = |boost: &&Boost| boost.duration.is_none() && !boost.conditional;
    let plain: Vec<Boost> = boosts.iter().filter(lasting).cloned().collect();
    let needs = |boost: &Boost| Depends { what: format!("{:?}", boost.stat), on: Circumstance::Low, unless: false };
    let depends = plain.iter().map(needs).collect();
    let doubled =
        plain.into_iter().map(|boost| Boost { amount: algebra::scale(boost.amount, 2.0), conditional: true, ..boost });
    boosts.extend(doubled);
    depends
}

#[cfg(test)]
mod tests {
    use gamedata::kit::BoostStat;

    use super::*;
    use crate::text::tokenize;

    #[test]
    fn a_bonus_doubled_while_low_is_said_plain_and_doubled() {
        let boost = |duration: Option<f64>| Boost {
            stat: BoostStat::Armor,
            amount: algebra::constant(10.0),
            duration: duration.map(algebra::constant),
            ally: false,
            conditional: false,
        };
        let mut boosts = vec![boost(None), boost(Some(2.0))];
        let words = "Gains Armor. This bonus is doubled if below @Line*100@% Health.";
        let depends = doubled_when_low(&tokenize(words), &mut boosts);
        let told: Vec<_> = boosts.iter().map(|b| (algebra::by_rank(&b.amount), b.conditional)).collect();
        let armor = |amount: f64, conditional| (Some(vec![amount]), conditional);
        assert_eq!(told, [armor(10.0, false), armor(10.0, false), armor(20.0, true)]);
        assert_eq!(depends, [Depends { what: "Armor".to_string(), on: Circumstance::Low, unless: false }]);
    }
}
