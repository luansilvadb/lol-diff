//! Mana or energy an ability's words give back: how much, and what brings it.

use gamedata::kit::{Formula, Slot, Trigger};
use lazy_regex::regex;

use super::tokens::{Sentence, Tooltip};
use super::words::{lower, markers};
use crate::formula::{self, algebra, Context};

/// What comes back when `on` happens: `amount`, or `of_cost` of what the key itself takes.
#[derive(Debug, PartialEq)]
pub struct Back {
    pub on: Trigger,
    pub amount: Formula,
    pub of_cost: Option<f64>,
    /// Only a blow of the key itself brings it.
    pub own: bool,
}

// A cast given up, one that misses or ground that is hit is not what an ordinary fight does, so
// those words bring nothing.
fn brought_by(whole: &str, slot: Slot) -> Option<(Trigger, bool)> {
    if regex!(r"\bnot\b|\bcancel|\bterrain\b").is_match(whole) {
        return None;
    }
    if regex!(r"\bif\b[^,]{0,40}\b(?:kills?|dies)\b").is_match(whole) {
        return Some((Trigger::Takedown, true));
    }
    // What it marked is hit sooner or later in any fight.
    regex!(r"\bif\b[^,]{0,40}\bhits the (?:target|mark)").is_match(whole).then_some((Trigger::Hit(slot), false))
}

// A share that is the same at every rank is said as one; one that climbs is the value itself.
fn of_cost(share: Formula) -> (Formula, Option<f64>) {
    match algebra::by_rank(&share).as_deref() {
        Some([first, rest @ ..]) if rest.iter().all(|other| other == first) => (Formula::default(), Some(*first)),
        _ => (share, Some(0.0)),
    }
}

fn given(ctx: &Context, sentence: &Sentence) -> Option<(Formula, Option<f64>)> {
    for marker in markers(sentence) {
        let before = lower(sentence, 0..marker.range.start);
        let after = lower(sentence, marker.range.end..sentence.text.len());
        let part = regex!(r"^\s*%?\s*of (?:the|its) mana cost").is_match(&after);
        let flat = regex!(r"\brefunds?\s+$").is_match(&before) && regex!(r"^\s*(?:mana|energy)\b").is_match(&after);
        if !part && !flat {
            continue;
        }
        let value = formula::shown(ctx, marker.name).ok()?;
        return Some(match part {
            true if value.percent || after.trim_start().starts_with('%') => {
                of_cost(algebra::scale(value.formula, 0.01))
            }
            true => of_cost(value.formula),
            false => (value.formula, None),
        });
    }
    let whole = lower(sentence, 0..sentence.text.len());
    let all = regex!(r"\brefunds? (?:the|its) (?:mana |energy )?cost\b").is_match(&whole);
    all.then(|| (Formula::default(), Some(1.0)))
}

pub fn read(ctx: &Context, tooltip: &Tooltip, slot: Slot) -> Option<Back> {
    tooltip.sentences.iter().filter(|s| !s.upgraded).find_map(|sentence| {
        let whole = lower(sentence, 0..sentence.text.len());
        if !whole.contains("refund") {
            return None;
        }
        let (on, own) = brought_by(&whole, slot)?;
        let (amount, of_cost) = given(ctx, sentence)?;
        Some(Back { on, amount, of_cost, own })
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::game::Records;
    use crate::text::tokenize;

    fn back(text: &str) -> Option<Back> {
        let values = json!([{ "name": "Refund", "values": [0.0, 30.0, 40.0] }]);
        let file = json!({
            "Characters/X/CharacterRecords/Root": {},
            "X/W": { "__type": "SpellObject", "mSpell": { "DataValues": values } },
        });
        let records = Records::read("x", &file).expect("a root");
        let family = [records.spell("X/W").expect("a spell")];
        read(&Context { records, family: &family, ranks: 2 }, &tokenize(text), Slot::W)
    }

    #[test]
    fn what_comes_back_is_read_with_what_brings_it() {
        let kill = back("If this kills an enemy, it refunds @Refund@ Mana.").expect("a refund");
        assert_eq!((kill.on, kill.of_cost, kill.own), (Trigger::Takedown, None, true));
        assert_eq!(algebra::by_rank(&kill.amount), Some(vec![30.0, 40.0]));
        let hit = back("If the attack hits the target, it refunds its Mana cost.").expect("a refund");
        assert_eq!((hit.on, hit.of_cost, hit.own), (Trigger::Hit(Slot::W), Some(1.0), false));
    }

    #[test]
    fn what_an_ordinary_fight_does_not_do_brings_nothing() {
        assert_eq!(back("If cancelled, it refunds its Mana cost."), None);
        assert_eq!(back("If it does not hit the target, it refunds its cost."), None);
        assert_eq!(back("If it hits terrain, it refunds @Refund@ Mana."), None);
    }
}
