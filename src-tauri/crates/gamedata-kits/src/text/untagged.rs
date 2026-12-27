//! "Deals @X@ bonus damage": damage the tooltip does not tag. Its type comes from the words or
//! from the formula's own declaration.

use gamedata::kit::{Hit, HitKind, Unresolved};
use lazy_regex::regex;

use super::hits::Reading;
use super::tokens::Tooltip;
use super::words::{lower, markers};
use super::{timing, when};
use crate::formula::{self, Context};

pub fn read(ctx: &Context, tooltip: &Tooltip, reading: &mut Reading) {
    for sentence in &tooltip.sentences {
        for marker in markers(sentence) {
            if sentence.spans.iter().any(|s| s.range.contains(&marker.range.start)) {
                continue;
            }
            let after = lower(sentence, marker.range.end..sentence.text.len());
            let said = regex!(r"^\s*%?\s*(?:bonus |additional )?(physical |magic |true )?damage\b").captures(&after);
            let before = lower(sentence, 0..marker.range.start);
            let dealt = regex!(r"\b(?:deals?|dealing)\b[^,]{0,30}$").is_match(&before);
            let Some(said) = said.filter(|_| dealt) else {
                continue;
            };
            let Ok(value) = formula::shown(ctx, marker.name) else {
                continue;
            };
            let worded = said.get(1).map(|m| match m.as_str().trim() {
                "physical" => HitKind::Physical,
                "magic" => HitKind::Magic,
                _ => HitKind::True,
            });
            let Some(kind) = worded.or(value.damage) else {
                let why = "the tooltip does not say the damage type".to_string();
                reading.unresolved.push(Unresolved { what: format!("damage {}", marker.name), why });
                continue;
            };
            let Some(standing) = when::of(sentence, &marker.range) else {
                continue;
            };
            if value.formula.terms.is_empty() || reading.hits.iter().any(|h| h.source == marker.name) {
                continue;
            }
            reading.hits.push(Hit {
                kind,
                formula: value.formula,
                timing: timing::of(ctx, sentence, &marker.range),
                when: standing,
                count: 1.0,
                on_hit: false,
                crit: false,
                magic_only: false,
                below: None,
                seconds: None,
                replaces_attack: false,
                on_attack: false,
                source: marker.name.to_string(),
                ranks_of: None,
            });
        }
    }
}
