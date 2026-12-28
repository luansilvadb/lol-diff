//! Cooldown given back: by how much, to which ability and what does it.

use gamedata::kit::{CooldownRefund, Formula, Refund, Refunded, Slot, Trigger, Unresolved};
use lazy_regex::regex;

use super::tokens::{Sentence, Tooltip};
use super::words::{lower, markers, Marker};
use crate::formula::{self, algebra, Context};

fn trigger(whole: &str, slot: Slot) -> Option<Trigger> {
    let found = |pattern: &lazy_regex::Regex| pattern.is_match(whole);
    // A critical strike, a marked target and "the next 2 Attacks" are not every attack.
    if found(regex!(r"\bcritic\w+|\b(?:marked|gloomed)\b|\bnext \d+ attacks\b")) {
        return None;
    }
    Some(if found(regex!(r"\btakedowns?\b|\bkill(?:s|ing|ed)?\b|\bdies\b")) {
        Trigger::Takedown
    } else if found(regex!(r"\b(?:is|are) (?:hit|attacked)\b|\bbeing (?:hit|attacked)\b|\btakes? damage\b")) {
        Trigger::Attacked
    } else if found(regex!(
        r"\battacks\b[^,.]{0,40}\b(?:reduc|lower|refund)|\bon[- ]hit\b|\battacking\b|\b(?:basic )?attacks? (?:against|on)\b|\beach (?:basic )?attack\b|\bwith an attack\b|\bthe first (?:one )?to hit\b"
    )) {
        // Only the first of them: once for each cast.
        if whole.contains("first") {
            Trigger::Hit(slot)
        } else {
            Trigger::Attack
        }
    } else if found(regex!(r"\b(?:hits?|hitting|damag\w+|strik\w+|collid\w+|catch\w*|lands?|affects?)\b")) {
        // The passive's own is fed by any ability.
        if slot == Slot::P && whole.contains("abilit") {
            Trigger::AbilityHit
        } else {
            Trigger::Hit(slot)
        }
    } else if found(regex!(r"\bcast\w*\b|\busing (?:an?|her|his) abilit")) {
        Trigger::AnyCast
    } else {
        return None;
    })
}

fn target(whole: &str) -> Option<Refunded> {
    let found = |pattern: &lazy_regex::Regex| pattern.is_match(whole);
    Some(if found(regex!(r"\bbasic abilit")) {
        Refunded::BasicAbilities
    } else if found(regex!(r"\bultimate\b[^.]{0,20}\bcooldown|\bcooldown of (?:his|her|their|its) ultimate")) {
        Refunded::Ultimate
    } else if found(regex!(
        r"\b(?:this (?:ability|spell)(?:'s)?|its|the) (?:remaining )?cooldown\b|\bcooldown of this ability\b|\bof (?:its|the) cooldown\b|^[^,.]*\bcooldown is (?:reduced|refunded)|\bthis (?:effect|passive)(?:'s)? (?:has[^.]*)?cooldown\b"
    )) {
        Refunded::Itself
    } else if found(regex!(
        r"\babilit(?:y|ies)(?:'s?)? (?:remaining )?cooldowns?\b|\bcooldowns? of (?:his|her|their|all|other)"
    )) {
        Refunded::Abilities
    } else {
        return None;
    })
}

/// What is given back when the words name the wait that is left instead of what goes.
fn down_to(waits: &[f64], left: &Formula) -> Option<Formula> {
    let left = algebra::by_rank(left)?.first().copied()?;
    let gone = waits.iter().map(|wait| (wait - left).max(0.0)).collect();
    (!waits.is_empty()).then(|| algebra::per_rank(gone))
}

fn one(
    ctx: &Context,
    sentence: &Sentence,
    marker: &Marker,
    slot: Slot,
    waits: &[f64],
) -> Option<Result<CooldownRefund, String>> {
    let before = lower(sentence, 0..marker.range.start);
    let after = lower(sentence, marker.range.end..sentence.text.len());
    let whole = lower(sentence, 0..sentence.text.len());
    let seconds = regex!(r"^\s*(?:seconds?\b|s\b)").is_match(&after);
    let by = regex!(r"\b(?:by|refunds?|refunding)\s+(?:up to |an additional )?$").is_match(&before);
    let part = regex!(r"^\s*%?\s*(?:of (?:its|the|this|that) (?:(?:ability|spell)'s )?(?:remaining )?)?cooldown")
        .is_match(&after);
    if regex!(r"^\s*%?\s*(?:of (?:its |the )?)?mana\b").is_match(&after) {
        return None;
    }
    let value = formula::shown(ctx, marker.name).ok()?;
    let percent = value.percent || after.trim_start().starts_with('%');
    // Only a kill says it so for every fight: the other such texts hang on a place or a thing picked up.
    let new_wait = seconds
        && regex!(r"\b(?:cooldown of this (?:ability|spell)|this (?:ability|spell)'s cooldown) to\s+$").is_match(&before);
    let new_wait = new_wait && trigger(&whole, slot) == Some(Trigger::Takedown);
    if !(seconds && by || new_wait || percent && (by || part)) {
        return None;
    }
    let (Some(on), Some(what)) = (trigger(&whole, slot), target(&whole)) else {
        return Some(Err("the words do not say what gives it back, or to which ability".to_string()));
    };
    let (seconds, share) = match percent {
        true => (None, Some(algebra::scale(value.formula, 0.01))),
        false if new_wait => (Some(down_to(waits, &value.formula)?), None),
        false => (Some(value.formula), None),
    };
    Some(Ok(CooldownRefund { on, refund: Refund { what, seconds, share } }))
}

pub fn read(ctx: &Context, tooltip: &Tooltip, slot: Slot, waits: &[f64]) -> (Vec<CooldownRefund>, Vec<Unresolved>) {
    let (mut refunds, mut unresolved) = (Vec::<CooldownRefund>::new(), Vec::new());
    for sentence in tooltip.sentences.iter().filter(|s| !s.upgraded) {
        let whole = lower(sentence, 0..sentence.text.len());
        if !whole.contains("cooldown") || !regex!(r"reduc|lower|refund|refresh").is_match(&whole) {
            continue;
        }
        let refreshed = regex!(r"\b(?:takedowns?|kills?)\b[^.]*\brefresh(?:es)? (?:this ability's |its )?cooldown");
        if refreshed.is_match(&whole) {
            let refund = Refund { what: Refunded::Itself, seconds: None, share: Some(algebra::constant(1.0)) };
            refunds.push(CooldownRefund { on: Trigger::Takedown, refund });
        }
        for marker in markers(sentence) {
            match one(ctx, sentence, &marker, slot, waits) {
                Some(Ok(found))
                    if found.refund.seconds.iter().chain(&found.refund.share).all(|f| f.terms.is_empty()) => {}
                Some(Ok(found)) if !refunds.iter().any(|r| r.on == found.on && r.refund.what == found.refund.what) => {
                    refunds.push(found);
                }
                Some(Err(why)) => unresolved.push(Unresolved { what: format!("refund {}", marker.name), why }),
                _ => {}
            }
        }
    }
    (refunds, unresolved)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::game::Records;
    use crate::text::tokenize;

    #[test]
    fn a_share_of_this_spells_cooldown_is_the_keys_own() {
        let values = json!([{ "name": "Share", "values": [0.0, 0.3] }]);
        let file = json!({
            "Characters/X/CharacterRecords/Root": {},
            "X/Q": { "__type": "SpellObject", "mSpell": { "DataValues": values } },
        });
        let records = Records::read("x", &file).expect("a root");
        let family = [records.spell("X/Q").expect("a spell")];
        let ctx = Context { records, family: &family, ranks: 1 };
        let words = tokenize("Takedowns refund @Share*100@% of this spell's cooldown.");
        let (found, unsaid) = read(&ctx, &words, Slot::Q, &[]);
        assert!(unsaid.is_empty(), "{unsaid:?}");
        let [only] = found.as_slice() else { panic!("{found:?}") };
        assert_eq!((only.on, only.refund.what), (Trigger::Takedown, Refunded::Itself));
    }

    #[test]
    fn a_kill_that_leaves_a_wait_of_so_long_gives_back_the_rest_of_it() {
        let values = json!([{ "name": "Left", "values": [1.0, 1.0, 1.0] }]);
        let file = json!({
            "Characters/X/CharacterRecords/Root": {},
            "X/W": { "__type": "SpellObject", "mSpell": { "DataValues": values } },
        });
        let records = Records::read("x", &file).expect("a root");
        let family = [records.spell("X/W").expect("a spell")];
        let ctx = Context { records, family: &family, ranks: 2 };
        let words = tokenize("If this Attack kills, it reduces the cooldown of this Ability to @Left@ second.");
        let (found, unsaid) = read(&ctx, &words, Slot::W, &[7.0, 6.0]);
        assert!(unsaid.is_empty(), "{unsaid:?}");
        let [only] = found.as_slice() else { panic!("{found:?}") };
        assert_eq!((only.on, only.refund.what), (Trigger::Takedown, Refunded::Itself));
        assert_eq!(only.refund.seconds.as_ref().and_then(algebra::by_rank), Some(vec![6.0, 5.0]));
    }
}
