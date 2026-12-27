//! Untargetable, invulnerable, invisible and the like, and whether the ability resets the attack.

use gamedata::kit::{Formula, Slot, State, StateKind};
use lazy_regex::{regex, Regex};

use super::tokens::{Sentence, Tooltip};
use super::words::seconds_after;
use super::{lasting, subject};
use crate::formula::Context;
use crate::game::Spell;

fn wording(kind: StateKind) -> Option<&'static Regex> {
    Some(match kind {
        StateKind::Untargetable => regex!(r"(?i)\b(?:untargetable)\b"),
        StateKind::Invulnerable => regex!(r"(?i)\b(?:invulnerable|invulnerability)\b"),
        StateKind::Stasis => regex!(r"(?i)\b(?:enters?|entering|into) stasis\b"),
        StateKind::Undying => regex!(
            r"(?i)\bimmune to death\b|\ballowing no unit\b[^.]*\bto die\b|\b(?:cannot|can't) (?:die|be killed)\b"
        ),
        // Camouflage is no state of a fight: whoever stands near sees through it.
        StateKind::Invisible => {
            regex!(r"(?i)\b(?:becomes?|becoming|gains?|grants?)\s+(?:\w+\s+)?(?:invisible|invisibility)\b")
        }
        StateKind::CcImmune => {
            regex!(r"(?i)\b(?:unstoppable|immune to crowd control|immunity to crowd control)\b")
        }
        StateKind::SpellShield => regex!(r"(?i)\bspell shield\b"),
        StateKind::SlowImmune => regex!(r"(?i)\b(?:immune to|immunity to|ignor(?:es|ing)) (?:all )?slows?\b"),
        StateKind::Dodge => {
            regex!(r"(?i)\b(?:dodg(?:es?|ing)|evad(?:es?|ing)) (?:all )?(?:incoming )?(?:basic )?attacks\b")
        }
        StateKind::Block => regex!(
            r"(?i)\bblock(?:s|ing)? (?:all )?(?:incoming )?(?:enemy )?(?:basic )?(?:attacks|projectiles|missiles)\b"
        ),
        // What only those far away cannot do has as many wordings as champions: the complement says it.
        StateKind::AttackReset | StateKind::Shrouded => return None,
    })
}

fn tagged(spell: Spell, kind: StateKind) -> bool {
    let tags: &[&str] = match kind {
        StateKind::Untargetable => &["Trait_Untargetable"],
        StateKind::Invisible => &["Trait_Invisibility"],
        StateKind::CcImmune => &["Trait_CCImmune"],
        StateKind::AttackReset => &["Trait_AttackReset"],
        _ => &[],
    };
    tags.iter().any(|tag| spell.has_tag(tag))
}

fn data_duration(ctx: &Context, kind: StateKind) -> Option<Formula> {
    let words: &[&str] = match kind {
        StateKind::Untargetable => &["untarget"],
        StateKind::Invisible => &["stealth", "invis"],
        StateKind::Stasis => &["stasis"],
        _ => return None,
    };
    let names: Vec<&str> = ctx.family.iter().flat_map(|s| s.data_names()).collect();
    let name = names.iter().find(|name| {
        let name = name.to_ascii_lowercase();
        words.iter().any(|w| name.contains(w)) && name.ends_with("duration")
    })?;
    ctx.data(name)
}

// Where the words first give the champion itself the state.
fn own<'a>(tooltip: &'a Tooltip, wording: &Regex) -> (bool, Option<&'a Sentence>) {
    let mut others = false;
    let said = tooltip.sentences.iter().filter(|s| !s.upgraded).find(|s| {
        let Some(found) = wording.find(&s.text) else { return false };
        let theirs = subject::someone_else(s, found.start());
        others |= theirs;
        !theirs
    });
    let upgraded = said.is_none() && tooltip.sentences.iter().any(|s| s.upgraded && wording.is_match(&s.text));
    (said.is_none() && (others || upgraded), said)
}

/// The sentence that gives the state, where the words do.
pub fn said(tooltip: &Tooltip, kind: StateKind) -> Option<&Sentence> {
    wording(kind).and_then(|wording| own(tooltip, wording).1)
}

pub fn read(ctx: &Context, tooltip: &Tooltip, spell: Spell, slot: Slot) -> Vec<State> {
    use StateKind::*;
    let kinds = [
        Untargetable,
        Invulnerable,
        Invisible,
        CcImmune,
        SpellShield,
        Stasis,
        Undying,
        AttackReset,
        SlowImmune,
        Dodge,
        Block,
    ];
    let states = kinds.into_iter().filter_map(|kind| {
        let (others, said) = wording(kind).map_or((false, None), |w| own(tooltip, w));
        let idle = said.is_some_and(|s| regex!(r"(?i)\bafter not taking damage\b").is_match(&s.text));
        if others || idle || said.is_none() && !tagged(spell, kind) {
            return None;
        }
        let timed = said.and_then(|s| seconds_after(ctx, s, "for|lasting", 0)).map(|(_, s)| s);
        // A shield's protection ends with the shield.
        let shared = || matches!(kind, CcImmune | SpellShield).then(|| lasting::general(ctx, slot)).flatten();
        let seconds = (kind != AttackReset).then(|| data_duration(ctx, kind).or(timed).or_else(shared)).flatten();
        Some(State { kind, seconds, within: None })
    });
    states.collect()
}
