//! Damage, healing and shields: the tagged spans of a tooltip and the numbers in them.

use std::ops::Range;

use gamedata::kit::{Formula, Hit, HitKind, Unresolved, When};
use lazy_regex::regex;

use super::span::{following, not_against_champions, numbers, shared_words};
use super::tokens::{Sentence, Tag, Tooltip};
use super::{count, qualifiers, spent, subject, timing, when};
use crate::formula::{self, algebra, Context};

fn kind(tag: Tag) -> Option<HitKind> {
    Some(match tag {
        Tag::Physical => HitKind::Physical,
        Tag::Magic => HitKind::Magic,
        Tag::True => HitKind::True,
        Tag::Healing => HitKind::Heal,
        Tag::Shield => HitKind::Shield,
        _ => return None,
    })
}

#[derive(Default)]
pub struct Reading {
    pub hits: Vec<Hit>,
    pub unresolved: Vec<Unresolved>,
    /// The sentence, standing and end of the span read before.
    last: Option<(usize, When, usize)>,
}

impl Reading {
    fn one_span(&mut self, ctx: &Context, tooltip: &Tooltip, index: usize, kind: HitKind, span: &Range<usize>) {
        let Some(sentence) = tooltip.sentences.get(index) else {
            return;
        };
        let previous = self.last.filter(|(at, ..)| *at == index).map(|(_, standing, end)| (standing, end));
        let found_here = when::carried(sentence, span, previous).or_else(|| when::of(sentence, span));
        let Some(mut standing) = found_here else { return };
        self.last = Some((index, standing, span.end));
        if standing != When::Total && subject::bystanders(sentence, span) {
            standing = When::IfCondition;
        }
        let span_text = sentence.text.get(span.clone()).unwrap_or_default().to_lowercase();
        let found = numbers(sentence, span);
        let mut parts: Vec<(Formula, When, &str)> = Vec::new();
        let mut previous_end = None;
        for (i, marker) in found.iter().enumerate() {
            let after = following(sentence, &found, i, span.end);
            // "@Min@ to @Max@": the second is the same hit at its best.
            let between = previous_end.and_then(|end| sentence.text.get(end..marker.range.start));
            let best = between.is_some_and(|b| match b.trim().trim_start_matches('%').trim() {
                "to" | "-" => true,
                "and" => ranged(sentence, span),
                _ => false,
            });
            previous_end = Some(marker.range.end);
            if not_against_champions(marker.name) || spent::no_hit(sentence, marker.range.start, kind) {
                continue;
            }
            let value = match formula::shown(ctx, marker.name) {
                Ok(value) => value,
                Err(why) => {
                    self.unresolved.push(Unresolved { what: format!("{kind:?} {}", marker.name), why });
                    continue;
                }
            };
            let lead = sentence.text.get(span.start..marker.range.start).unwrap_or_default().to_lowercase();
            let amplifies =
                ["healing by ", "shielding by ", "damage is increased by "].iter().any(|w| lead.ends_with(w));
            if amplifies {
                continue;
            }
            let named = shared_words(sentence, marker.range.end, span.end).unwrap_or_else(|| after.clone());
            let amount = match qualifiers::amount(&value, &named, &span_text, kind) {
                qualifiers::Amount::Of(amount) => amount,
                qualifiers::Amount::NotAHit => continue,
                qualifiers::Amount::UnnamedShare => {
                    let why = "a percentage of something the sheet does not express".to_string();
                    self.unresolved.push(Unresolved { what: format!("{kind:?} {}", marker.name), why });
                    continue;
                }
            };
            // "… per Fury (max: @X@)": the cap is another number, not more of the first.
            let capped = between.is_some_and(|b| b.to_lowercase().contains("(max"));
            let standing = if best || capped { When::AtBest } else { standing };
            // What each point of the resource adds is already in the cap the span names.
            if span_text.contains("(max") && regex!(r"^[^.,(]{0,30}\bper fury\b").is_match(&after) {
                continue;
            }
            match parts.iter_mut().find(|(_, s, _)| *s == standing) {
                Some((sum, ..)) => *sum = algebra::add(std::mem::take(sum), amount),
                None => parts.push((amount, standing, marker.name)),
            }
        }
        for (amount, standing, source) in parts {
            if amount.terms.is_empty() {
                let why = "the game's value is zero at every rank".to_string();
                self.unresolved.push(Unresolved { what: format!("{kind:?} {source}"), why });
                continue;
            }
            let timing = timing::of(ctx, sentence, span);
            let counted = count::Counted { index, span, standing, timing: &timing, source };
            let (count, ranked) = count::of(ctx, tooltip, counted);
            self.hits.push(Hit {
                kind,
                formula: match ranked {
                    Some(many) => algebra::mul(amount, many),
                    None => amount,
                },
                timing,
                when: standing,
                count,
                on_hit: false,
                crit: false,
                magic_only: false,
                seconds: None,
                replaces_attack: false,
                on_attack: false,
                source: source.to_string(),
                ranks_of: None,
            });
        }
    }
}

// "between @Min@ and @Max@": one hit, somewhere in that range.
fn ranged(sentence: &Sentence, span: &Range<usize>) -> bool {
    sentence.text.get(..span.end).is_some_and(|t| t.to_lowercase().contains("between"))
}

pub fn read(ctx: &Context, tooltip: &Tooltip) -> Reading {
    let mut reading = Reading::default();
    for (index, sentence) in tooltip.sentences.iter().enumerate() {
        for span in &sentence.spans {
            if let Some(kind) = kind(span.tag) {
                reading.one_span(ctx, tooltip, index, kind, &span.range);
            }
        }
    }
    reading
}
