//! Untargetable, invulnerable, invisible and the like, and whether the ability resets the attack.

use gamedata::kit::{Formula, State, StateKind};
use lazy_regex::{regex, Regex};

use super::tokens::Tooltip;
use super::words::seconds_after;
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
        StateKind::Invisible => regex!(
            r"(?i)\b(?:becomes?|becoming|gains?|grants?)\s+(?:\w+\s+)?(?:invisible|invisibility|camouflaged|camouflage)\b|\bcamouflages\b"
        ),
        StateKind::CcImmune => {
            regex!(r"(?i)\b(?:unstoppable|immune to crowd control|immunity to crowd control)\b")
        }
        StateKind::SpellShield => regex!(r"(?i)\bspell shield\b"),
        StateKind::AttackReset => return None,
    })
}

fn tagged(spell: Spell, kind: StateKind) -> bool {
    let tags: &[&str] = match kind {
        StateKind::Untargetable => &["Trait_Untargetable"],
        StateKind::Invisible => &["Trait_Invisibility", "Trait_Camouflage"],
        StateKind::CcImmune => &["Trait_CCImmune"],
        StateKind::AttackReset => &["Trait_AttackReset"],
        _ => &[],
    };
    tags.iter().any(|tag| spell.has_tag(tag))
}

fn data_duration(ctx: &Context, kind: StateKind) -> Option<Formula> {
    let words: &[&str] = match kind {
        StateKind::Untargetable => &["untarget"],
        StateKind::Invisible => &["stealth", "invis", "camo"],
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

pub fn read(ctx: &Context, tooltip: &Tooltip, spell: Spell) -> Vec<State> {
    use StateKind::*;
    let kinds = [Untargetable, Invulnerable, Invisible, CcImmune, SpellShield, Stasis, Undying, AttackReset];
    let states = kinds.into_iter().filter_map(|kind| {
        let said = wording(kind).and_then(|w| tooltip.sentences.iter().find(|s| w.is_match(&s.text)));
        if said.is_none() && !tagged(spell, kind) {
            return None;
        }
        let timed = said.and_then(|s| seconds_after(ctx, s, "for|lasting", 0)).map(|(_, s)| s);
        let seconds = (kind != AttackReset).then(|| data_duration(ctx, kind).or(timed)).flatten();
        Some(State { kind, seconds })
    });
    states.collect()
}
