//! A bonus the words double while its holder is low on health.

use gamedata::kit::Boost;
use lazy_regex::regex;

use super::tokens::{Sentence, Tooltip};
use super::words::{lower, markers};
use crate::formula::{self, algebra, Context};

/// The share of its holder's health under which the words double a bonus.
fn line(ctx: &Context, sentence: &Sentence) -> Option<f64> {
    let whole = lower(sentence, 0..sentence.text.len());
    if !regex!(r"\bbonus is doubled (?:if|while|when)\b.*\bbelow\b.*\bhealth\b").is_match(&whole) {
        return None;
    }
    let marker = markers(sentence).into_iter().next()?;
    let value = formula::shown(ctx, marker.name).ok()?;
    let percent = value.percent || lower(sentence, marker.range.end..sentence.text.len()).starts_with('%');
    let share = algebra::by_rank(&value.formula)?.first().copied()?;
    Some(if percent { share * 0.01 } else { share })
}

/// What has no end and is doubled below a share of health counts that share more: the health under
/// that line is that much of all there is to take from its holder.
pub fn doubled_when_low(ctx: &Context, tooltip: &Tooltip, boosts: &mut [Boost]) {
    let Some(share) = tooltip.sentences.iter().find_map(|sentence| line(ctx, sentence)) else { return };
    for boost in boosts.iter_mut().filter(|boost| boost.duration.is_none() && !boost.conditional) {
        boost.amount = algebra::scale(std::mem::take(&mut boost.amount), 1.0 + share);
    }
}

#[cfg(test)]
mod tests {
    use gamedata::kit::BoostStat;
    use serde_json::json;

    use super::*;
    use crate::game::Records;
    use crate::text::tokenize;

    #[test]
    fn a_bonus_doubled_while_low_counts_the_share_of_health_it_holds_on() {
        let values = json!([{ "name": "Line", "values": [0.4, 0.4] }]);
        let file = json!({
            "Characters/X/CharacterRecords/Root": {},
            "X/W": { "__type": "SpellObject", "mSpell": { "DataValues": values } },
        });
        let records = Records::read("x", &file).expect("a root");
        let family = [records.spell("X/W").expect("a spell")];
        let ctx = Context { records, family: &family, ranks: 1 };
        let boost = |duration: Option<f64>| Boost {
            stat: BoostStat::Armor,
            amount: algebra::constant(10.0),
            duration: duration.map(algebra::constant),
            ally: false,
            conditional: false,
        };
        let mut boosts = [boost(None), boost(Some(2.0))];
        let words = "Gains Armor. This bonus is doubled if below @Line*100@% Health.";
        doubled_when_low(&ctx, &tokenize(words), &mut boosts);
        let raised: Vec<_> = boosts.iter().map(|b| algebra::by_rank(&b.amount)).collect();
        assert_eq!(raised, [Some(vec![14.0]), Some(vec![10.0])]);
    }
}
