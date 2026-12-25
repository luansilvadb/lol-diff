//! A passive that waits between procs is no "every attack": what it does moves into a piece that
//! says the wait, unless a complement already says how it works.

use gamedata::kit::{Ability, Control, ControlKind, Mechanic, Slot, Timing, Trigger, When};
use lazy_regex::regex;

use crate::text::{About, Wait};

fn procs(timing: &Timing, when: When) -> bool {
    matches!(timing, Timing::PerAttack | Timing::Instant | Timing::NextAttack)
        && !matches!(when, When::Total | When::AtBest)
}

fn named(control: &Control, words: &str) -> bool {
    use ControlKind::*;
    let word = match control.kind {
        KnockUp | KnockBack => "knock".to_string(),
        kind => format!("{kind:?}").to_lowercase(),
    };
    words.contains(&word)
}

// What counts towards the effect, from the nearest words that say it.
fn counted(sentences: &[About]) -> Vec<Trigger> {
    let found = sentences.iter().map(|s| {
        let mut counted = Vec::new();
        if s.words.contains("attack") {
            counted.push(Trigger::Attack);
        }
        if regex!(r"\b(?:after|upon) (?:using|casting)\b").is_match(&s.words) {
            counted.push(Trigger::AnyCast);
        } else if s.words.replace("this ability's cooldown", "").contains("abilit") {
            counted.push(Trigger::AbilityHit);
        }
        counted
    });
    found.into_iter().find(|c| !c.is_empty()).unwrap_or_default()
}

pub fn limit_passive(abilities: &mut [Ability], mechanics: &mut Vec<Mechanic>, wait: Wait) {
    let Some(passive) = abilities.iter_mut().find(|a| a.slot == Slot::P && a.form.is_none()) else {
        return;
    };
    // A sentence with no effect of its own is about the one before it.
    let effect = |about: &About| {
        passive.hits.iter().any(|h| procs(&h.timing, h.when) && about.values.contains(&h.source))
            || passive.controls.iter().any(|c| named(c, &about.words))
    };
    let Some(at) = wait.sentences.iter().position(effect) else { return };
    let Some(about) = wait.sentences.get(at) else { return };
    let counted = counted(wait.sentences.get(at..).unwrap_or_default());
    if counted.is_empty() {
        return;
    }
    let gated = regex!(r"\bbelow\b[^.]{0,40}\bhealth\b").is_match(&about.words);
    let mut hits = Vec::new();
    passive.hits.retain(|hit| {
        if !procs(&hit.timing, hit.when) || !about.values.contains(&hit.source) {
            return true;
        }
        let mut hit = hit.clone();
        (hit.timing, hit.when) = (Timing::Instant, if gated { When::IfCondition } else { When::Always });
        hits.push(hit);
        false
    });
    let (controls, kept): (Vec<Control>, Vec<Control>) =
        std::mem::take(&mut passive.controls).into_iter().partition(|c| named(c, &about.words));
    passive.controls = kept;
    passive.unresolved.retain(|u| u.what != "trigger");
    mechanics.push(Mechanic::OnCooldown { counted, cooldown: wait.cooldown, hits, controls });
}
