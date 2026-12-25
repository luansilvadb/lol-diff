//! Crowd control: what, for how long and how strong.

use std::ops::Range;

use gamedata::kit::{Control, ControlKind, Formula, Unresolved};
use lazy_regex::regex;

use super::control_kind::{kind, mention};
use super::control_values::{duration, strength};
use super::subject;
use super::tokens::{Sentence, Tag, Tooltip};
use super::words::lower;
use crate::formula::Context;

#[derive(Default)]
pub struct Controls {
    pub controls: Vec<Control>,
    pub unresolved: Vec<Unresolved>,
}

// A displacement lasts as long as its flight, which the tooltip does not time.
fn timed(found: ControlKind) -> bool {
    !matches!(found, ControlKind::KnockBack | ControlKind::Pull | ControlKind::Berserk)
}

fn conditional(sentence: &Sentence, span: &Range<usize>) -> bool {
    let whole = lower(sentence, 0..sentence.text.len());
    let before = lower(sentence, 0..span.start);
    let lands = regex!(r"\bif (?:\S+ ){0,3}(?:hits?|strikes?|damages?)\b[^,]*\bchampion").is_match(&whole);
    let against = regex!(r"\b(?:hit|hits|collide with) (?:a )?(?:wall|terrain)\b").is_match(&before);
    sentence.upgraded || against || (regex!(r"\bif\b").is_match(&before) && !lands)
}

impl Controls {
    fn one(&mut self, ctx: &Context, tooltip: &Tooltip, sentence: &Sentence, span: &Range<usize>) {
        let end = floor(sentence, span.end + 30);
        let Some(found) = kind(lower(sentence, span.start..end).trim_start()) else {
            return;
        };
        // Said of others, or paid by the champion: no control on the one being fought.
        let elsewhere = subject::bystanders(sentence, span) || subject::non_champions(sentence, span);
        if mention(sentence, span) || elsewhere || subject::self_inflicted(sentence, span) {
            return;
        }
        let (length, longest) = duration(ctx, tooltip, sentence, span, found);
        let amount = (found == ControlKind::Slow).then(|| strength(ctx, sentence, span)).flatten();
        let control = Control {
            kind: found,
            duration: length.unwrap_or_else(Formula::default),
            longest,
            strength: amount,
            conditional: conditional(sentence, span),
        };
        self.keep(control);
    }

    // "Slows them, the slow ..." names one control twice; the second may add what the first lacked.
    fn keep(&mut self, control: Control) {
        let same = |c: &&mut Control| {
            c.kind == control.kind && (c.duration == control.duration || control.duration.terms.is_empty())
        };
        if let Some(known) = self.controls.iter_mut().find(same) {
            known.longest = known.longest.take().or(control.longest);
            known.strength = known.strength.take().or(control.strength);
            return;
        }
        self.controls.retain(|c| c.kind != control.kind || !c.duration.terms.is_empty());
        self.controls.push(control);
    }

    fn missing(&mut self) {
        for control in &self.controls {
            let found = control.kind;
            if control.duration.terms.is_empty() {
                let why = match timed(found) {
                    true => "no duration in the text or the data values",
                    false => "the game does not time this displacement",
                };
                self.unresolved.push(Unresolved { what: format!("control {found:?}"), why: why.to_string() });
            }
            if found == ControlKind::Slow && control.strength.is_none() {
                let why = "no strength in the text or the data values".to_string();
                self.unresolved.push(Unresolved { what: "control Slow strength".to_string(), why });
            }
        }
    }
}

fn floor(sentence: &Sentence, at: usize) -> usize {
    (0..=at.min(sentence.text.len())).rev().find(|i| sentence.text.is_char_boundary(*i)).unwrap_or(0)
}

pub fn read(ctx: &Context, tooltip: &Tooltip) -> Controls {
    let mut controls = Controls::default();
    for sentence in &tooltip.sentences {
        for span in sentence.spans.iter().filter(|s| s.tag == Tag::Status) {
            controls.one(ctx, tooltip, sentence, &span.range);
        }
    }
    controls.missing();
    controls
}
