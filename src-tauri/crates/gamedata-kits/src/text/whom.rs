//! Who gets a heal, a shield or a state: the champion unless the words name its allies.

use gamedata::kit::{Help, Hit, HitKind, Slot, State, Target, Whom};
use lazy_regex::regex;
use serde_json::Value as Json;

use super::states;
use super::tokens::Tooltip;
use super::words::seconds_after;
use crate::formula::{algebra, Context};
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

/// "... and the ally is also Shielded": what the champion gets by one sentence, an ally gets by
/// another.
fn an_ally_also(tooltip: &Tooltip, kind: HitKind) -> bool {
    let given = if kind == HitKind::Shield { "shield" } else { "heal" };
    let texts = tooltip.sentences.iter().map(|s| s.text.to_lowercase());
    let mut also = texts.filter(|text| regex!(r"\b(?:ally|allied champion) (?:is|are) also\b").is_match(text));
    also.any(|text| text.contains(given))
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
            out.push(Help { what, whom, within: None });
        }
    };
    for hit in hits.iter().filter(|hit| matches!(hit.kind, HitKind::Heal | HitKind::Shield)) {
        let marker = format!("@{}@", hit.source);
        let sentence = tooltip.sentences.iter().find(|s| s.text.contains(&marker));
        let whom = sentence.and_then(|s| said(&s.text, others));
        let both = || an_ally_also(tooltip, hit.kind).then_some(Whom::Both);
        add(hit.source.clone(), whom.or_else(both));
    }
    for state in states {
        let sentence = states::said(tooltip, state.kind);
        add(format!("{:?}", state.kind), sentence.and_then(|s| said(&s.text, others)));
    }
    out
}

/// The seconds everything a spell gives waits after the cast: "After @X@ seconds, nearby ally
/// champions become ...". Nothing when only a part of it does, or when something may hurry it.
pub fn lands_after(ctx: &Context, tooltip: &Tooltip, helps: &[Help], states: &[State]) -> Option<f64> {
    let said = |help: &Help| {
        let marker = format!("@{}@", help.what);
        let state = states.iter().find(|state| format!("{:?}", state.kind) == help.what);
        let sentence = tooltip.sentences.iter().find(|s| s.text.contains(&marker));
        sentence.or_else(|| states::said(tooltip, state?.kind))
    };
    let waits = |help: &Help| {
        let sentence = said(help)?;
        let (at, seconds) = seconds_after(ctx, sentence, "after", 0)?;
        let first = sentence.text.get(..at)?.trim().is_empty() && !sentence.text.contains(" or when ");
        first.then(|| algebra::by_rank(&seconds)?.first().copied()).flatten()
    };
    let each: Option<Vec<f64>> = helps.iter().map(waits).collect();
    each?.into_iter().reduce(f64::max)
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
