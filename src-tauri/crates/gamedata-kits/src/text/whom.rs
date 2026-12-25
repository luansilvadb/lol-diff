//! Who gets a heal, a shield or a state: the champion unless the words name its allies.

use gamedata::kit::{Help, Hit, HitKind, Slot, State, Target, Whom};
use lazy_regex::regex;
use serde_json::Value as Json;

use super::states;
use super::tokens::Tooltip;
use crate::game::Spell;

/// The flag of `mAffectsTypeFlags` on spells that cannot be cast on their owner.
const NOT_ON_ITSELF: u64 = 1 << 14;

fn only_on_others(spell: Spell) -> bool {
    let clicked = matches!(spell.targeting(), None | Some("Target" | "TargetOrLocation"));
    let flags = spell.field("mAffectsTypeFlags").and_then(Json::as_u64).unwrap_or(0);
    clicked && flags & NOT_ON_ITSELF != 0
}

/// Whom a sentence gives something to; None when it speaks of no ally.
fn said(sentence: &str, only_on_others: bool) -> Option<Whom> {
    let text = sentence.to_lowercase();
    let one = if only_on_others { Whom::OtherAlly } else { Whom::AllyOrSelf };
    let with_one = regex!(
        r"\b[\w']+ and (?:an?|the first)(?: nearby)? (?:ally|allied)\b|\b(?:them|(?:the|that|his|her) ally) and (?:himself|herself|themself)\b"
    );
    let everyone = regex!(r"\b(?:allies|(?:ally|allied) (?:champions|units))\b|\ball units\b");
    if with_one.is_match(&text) {
        Some(Whom::Both)
    } else if regex!(r"\banother (?:ally|allied)\b").is_match(&text) {
        Some(Whom::OtherAlly)
    } else if everyone.is_match(&text) {
        Some(Whom::Team)
    } else {
        regex!(r"\b(?:ally|allied)\b").is_match(&text).then_some(one)
    }
}

/// The heals, shields and states of a tooltip that are not for the champion alone.
pub fn helps(spell: Spell, slot: Slot, target: Target, tooltip: &Tooltip, hits: &[Hit], states: &[State]) -> Vec<Help> {
    let others = only_on_others(spell);
    // A key cast on allies gives them what it does not say otherwise.
    let ally = target == Target::Ally && slot != Slot::P;
    let unsaid = ally.then_some(if others { Whom::OtherAlly } else { Whom::AllyOrSelf });
    let mut out: Vec<Help> = Vec::new();
    let mut add = |what: String, whom: Option<Whom>| {
        let Some(whom) = whom.or(unsaid).filter(|whom| *whom != Whom::Caster) else { return };
        if !out.iter().any(|help| help.what == what) {
            out.push(Help { what, whom });
        }
    };
    for hit in hits.iter().filter(|hit| matches!(hit.kind, HitKind::Heal | HitKind::Shield)) {
        let marker = format!("@{}@", hit.source);
        let sentence = tooltip.sentences.iter().find(|s| s.text.contains(&marker));
        add(hit.source.clone(), sentence.and_then(|s| said(&s.text, others)));
    }
    for state in states {
        let sentence = states::said(tooltip, state.kind);
        add(format!("{:?}", state.kind), sentence.and_then(|s| said(&s.text, others)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_tell_who_gets_it() {
        let cases = [
            ("restores @H@ Health to another allied champion", Some(Whom::OtherAlly)),
            ("restoring @H@ Health to herself and a nearby allied champion", Some(Whom::Both)),
            ("grants them and himself @S@ Shield", Some(Whom::Both)),
            ("restoring @H@ Health to all allied champions", Some(Whom::Team)),
            ("grants an ally champion @S@ Shield", Some(Whom::AllyOrSelf)),
            ("gaining @S@ Shield", None),
        ];
        for (text, whom) in cases {
            assert_eq!(said(text, false), whom, "{text}");
        }
        assert_eq!(said("dashes to an allied champion, granting them @S@", true), Some(Whom::OtherAlly));
    }
}
