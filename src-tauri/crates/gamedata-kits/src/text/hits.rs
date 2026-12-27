//! Damage, healing and shields: the tagged spans of a tooltip and the numbers in them.

use std::ops::Range;

use gamedata::kit::{Formula, Hit, HitKind, Unresolved, When};
use lazy_regex::regex;

use super::span::{following, not_against_champions, numbers, second_is_best, shared_words};
use super::tokens::{Sentence, Tag, Tooltip};
use super::words::{lower, Marker};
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
    fn unread(&mut self, kind: HitKind, source: &str, why: String) {
        self.unresolved.push(Unresolved { what: format!("{kind:?} {source}"), why });
    }

    // None when nothing in the span is about a champion.
    fn standing(&mut self, sentence: &Sentence, index: usize, span: &Range<usize>) -> Option<When> {
        let previous = self.last.filter(|(at, ..)| *at == index).map(|(_, standing, end)| (standing, end));
        let standing = when::carried(sentence, span, previous).or_else(|| when::of(sentence, span))?;
        self.last = Some((index, standing, span.end));
        let elsewhere = standing != When::Total && subject::bystanders(sentence, span);
        Some(if elsewhere { When::IfCondition } else { standing })
    }

    // What the span adds up to in each standing, named after its first number there.
    fn amounts<'a>(
        &mut self,
        ctx: &Context,
        sentence: &'a Sentence,
        kind: HitKind,
        span: &Range<usize>,
        standing: When,
    ) -> Vec<(Formula, When, &'a str)> {
        let found = numbers(sentence, span);
        let capped = lower(sentence, span.clone()).contains("(max");
        let mut amounts: Vec<(Formula, When, &str)> = Vec::new();
        let mut previous_end = None;
        for (i, marker) in found.iter().enumerate() {
            let after = following(sentence, &found, i, span.end);
            let between = previous_end.and_then(|end| sentence.text.get(end..marker.range.start));
            previous_end = Some(marker.range.end);
            let amount = match worth(ctx, sentence, kind, span, marker, &after) {
                Ok(Some(amount)) => amount,
                Ok(None) => continue,
                Err(why) => {
                    self.unread(kind, marker.name, why);
                    continue;
                }
            };
            // What each point of the resource adds is already in the cap the span names.
            if capped && regex!(r"^[^.,(]{0,30}\bper fury\b").is_match(&after) {
                continue;
            }
            let best = between.is_some_and(|between| second_is_best(sentence, span, between));
            let standing = if best { When::AtBest } else { standing };
            match amounts.iter_mut().find(|(_, s, _)| *s == standing) {
                Some((sum, ..)) => *sum = algebra::add(std::mem::take(sum), amount),
                None => amounts.push((amount, standing, marker.name)),
            }
        }
        amounts
    }

    fn one_span(&mut self, ctx: &Context, tooltip: &Tooltip, index: usize, kind: HitKind, span: &Range<usize>) {
        let Some(sentence) = tooltip.sentences.get(index) else { return };
        let Some(standing) = self.standing(sentence, index, span) else { return };
        for (amount, standing, source) in self.amounts(ctx, sentence, kind, span, standing) {
            if amount.terms.is_empty() {
                self.unread(kind, source, "the game's value is zero at every rank".to_string());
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
                below: None,
                seconds: None,
                replaces_attack: false,
                on_attack: false,
                source: source.to_string(),
                ranks_of: None,
            });
        }
    }
}

// What one number of the span is worth, None when it is no hit by itself.
fn worth(
    ctx: &Context,
    sentence: &Sentence,
    kind: HitKind,
    span: &Range<usize>,
    marker: &Marker,
    after: &str,
) -> Result<Option<Formula>, String> {
    if not_against_champions(marker.name) || spent::no_hit(sentence, marker.range.start, kind) {
        return Ok(None);
    }
    let value = formula::shown(ctx, marker.name)?;
    let lead = lower(sentence, span.start..marker.range.start);
    let amplifies = ["healing by ", "shielding by ", "damage is increased by "].iter().any(|w| lead.ends_with(w));
    if amplifies {
        return Ok(None);
    }
    let shared = shared_words(sentence, marker.range.end, span.end);
    match qualifiers::amount(&value, shared.as_deref().unwrap_or(after), &lower(sentence, span.clone()), kind) {
        qualifiers::Amount::Of(amount) => Ok(Some(amount)),
        qualifiers::Amount::NotAHit => Ok(None),
        qualifiers::Amount::UnnamedShare => Err("a percentage of something the sheet does not express".to_string()),
    }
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
