//! Bonuses the ability gives the champion or an ally, for how long.

use std::ops::Range;

use gamedata::kit::{Boost, BoostStat, Formula, Slot, Unresolved};
use lazy_regex::regex;

use super::subject;
use super::tokens::{Sentence, Tooltip};
use super::words::{clause_before, lower, markers, seconds_after, Marker};
use super::{lasting, named};
use crate::formula::{self, algebra, Context};

fn gives(sentence: &Sentence, at: usize) -> bool {
    let whole = lower(sentence, 0..at);
    let taking = regex!(r"\b(?:takes|taking|receives|receiving|reduc(?:es?|ing) (?:incoming )?damage (?:taken )?by)\b");
    let giving = regex!(r"\b(?:gains?|gaining|grants?|granting|gives?|giving|with|has|bonus|increas\w+)\b|\bgain\b");
    let losing = regex!(r"\b(?:loses?|losing|reduces their|shred|steals?)\b");
    let clause = clause_before(sentence, at);
    // A shield that softens what hits it.
    let blocking = regex!(r"\b(?:projectiles|missiles)\b[^.]*$").is_match(&whole);
    (giving.is_match(&whole) || taking.is_match(&whole) || blocking) && !losing.is_match(&clause)
}

/// Whether the bonus is another champion's: said of an ally, and not of the champion with it.
fn allied(sentence: &Sentence, at: usize) -> bool {
    let whole = lower(sentence, 0..sentence.text.len());
    let ally = regex!(r"\b(?:ally|allies|allied|oathsworn)\b|\bgrants? the target\b");
    let own = regex!(r"\b(?:himself|herself|themselves|themself|itself|both)\b");
    if !ally.is_match(&whole) {
        return false;
    }
    let before = lower(sentence, 0..at);
    let verb = regex!(r"\b(?:gains?|gaining|grants?|granting|gives?|giving)\b").find_iter(&before).last();
    let Some(verb) = verb else { return !own.is_match(&whole) };
    // Who gains, then who is given to.
    let subject = &before[before[..verb.start()].rfind([',', ';', '.', ':']).map_or(0, |i| i + 1)..verb.start()];
    let object = &before[verb.end()..];
    let them = regex!(r"\b(?:ally|allies|allied|oathsworn|them|they|the target)\b");
    let theirs = them.is_match(subject) || them.is_match(object);
    theirs && !own.is_match(subject) && !own.is_match(object)
}

/// A bonus of a place or a direction that a fight does not assume.
fn situational(whole: &str) -> bool {
    regex!(
        r"\bout of combat\b|\btowards? (?:an? )?(?:ally|allies|allied champions?|scoundrels)\b|\bnear (?:terrain|turrets|walls|a wall)\b|\bin (?:brush|grass|the river)\b|\bwhile (?:below|above)\b"
    )
    .is_match(whole)
}

// A threshold of health conditions only what is said after it.
fn low_health(before: &str) -> bool {
    regex!(r"\bbelow (?:@[^@]+@|\d+)% health\b").is_match(before)
}

// Held until something ends it, not for a time: a form, a mount, a hunt "until death".
fn held(whole: &str) -> bool {
    regex!(
        r"\buntil (?:death|(?:he|she|it|they) (?:dies?|remounts?))\b|\benters? (?:his|her|their|its) [\w ]{0,20}form\b"
    )
    .is_match(whole)
}

// "Each point of Fury grants": as much as is stacked, which a fight does not assume.
fn stacked(whole: &str) -> bool {
    regex!(r"\b(?:each (?:point|stack)|per (?:point|stack)|for (?:each|every))\b").is_match(whole)
}

// Something starts the bonus: it cannot be there for the whole fight.
fn triggered(whole: &str) -> bool {
    regex!(r"\b(?:after|when|whenever|upon|on[- ]hit|hits?|hitting|casting|takedowns?|kills?|killing)\b")
        .is_match(whole)
}

// Only a lost resist is told: walking slower while casting is no bonus.
fn loses(before: &str, named: &[BoostStat]) -> bool {
    regex!(r"\b(?:but loses|(?:he|she) loses)\b").is_match(before)
        && named.iter().all(|stat| matches!(stat, BoostStat::Armor | BoostStat::MagicResist))
}

pub struct Boosts<'a> {
    ctx: &'a Context<'a>,
    slot: Slot,
    pub boosts: Vec<Boost>,
    pub unresolved: Vec<Unresolved>,
    /// The sentence before said the bonus holds until something ends it.
    holding: bool,
    /// The whole ability is what happens after death.
    posthumous: bool,
}

impl Boosts<'_> {
    // Whether it ends by itself: a bonus of a place or a state lasts as long as that does.
    fn runs_out(&self, sentence: &Sentence, whole: &str) -> bool {
        let permanent = (sentence.passive || self.slot == Slot::P) && !triggered(whole);
        let idle = whole.contains("not taking damage") && sentence.passive;
        !(permanent || idle || situational(whole) || self.holding || held(whole))
    }

    // Whether it takes something a fight does not assume.
    fn unassumed(&self, sentence: &Sentence, before: &str, whole: &str) -> bool {
        sentence.upgraded || situational(whole) || low_health(before) || stacked(whole) || self.posthumous
    }

    fn keep(&mut self, mut boost: Boost, runs_out: bool) {
        let known = |b: &Boost| b.stat == boost.stat && b.amount == boost.amount;
        if boost.amount.terms.is_empty() || self.boosts.iter().any(known) {
            return;
        }
        if runs_out && boost.duration.is_none() {
            boost.duration = lasting::of(self.ctx, boost.stat, self.slot);
        }
        // Without a duration it must not pass for permanent: a fight assumes none of it.
        if runs_out && boost.duration.is_none() {
            let why = "it is not permanent, and the game gives no duration".to_string();
            self.unresolved.push(Unresolved { what: format!("boost {:?}", boost.stat), why });
            boost.conditional = true;
        }
        self.boosts.push(boost);
    }

    fn one(&mut self, sentence: &Sentence, marker: &Marker, timed: Option<&Formula>) {
        let Range { start, end } = marker.range;
        let after = lower(sentence, end..sentence.text.len());
        let before = lower(sentence, 0..start);
        let mut named = named::near(&before, &after, &clause_before(sentence, start));
        let lost = loses(&before, &named);
        if named.is_empty() || !(lost || gives(sentence, start)) || subject::summoned(&before) {
            return;
        }
        let Ok(value) = formula::shown(self.ctx, marker.name) else { return };
        let percent = value.percent || after.trim_start().starts_with('%');
        named.retain(|stat| *stat != BoostStat::DamageReduction || percent);
        let whole = lower(sentence, 0..sentence.text.len());
        // "10% bonus Health from all sources" raises what is bought, not the whole.
        let bonus = regex!(r"^\s*%?\s*of (?:(?:his|her|their|its) )?bonus\b").is_match(&after)
            || whole.contains("from all sources")
            || lost;
        // The words after the number time it; an earlier "for" belongs to something else.
        let own = seconds_after(self.ctx, sentence, "for|over|lasts|lasting", end).map(|(_, s)| s);
        let duration = own.or_else(|| timed.cloned());
        let runs_out = self.runs_out(sentence, &whole);
        let conditional = self.unassumed(sentence, &before, &whole);
        let ally = allied(sentence, start);
        for stat in named {
            let (stat, amount) = named::amount(&value, stat, percent, bonus);
            let amount = if lost { algebra::scale(amount, -1.0) } else { amount };
            self.keep(Boost { stat, amount, duration: duration.clone(), ally, conditional }, runs_out);
        }
    }
}

/// `claimed` names the values that are something else (what the target loses).
pub fn read<'a>(ctx: &'a Context<'a>, tooltip: &Tooltip, slot: Slot, claimed: &[String]) -> Boosts<'a> {
    let posthumous =
        tooltip.sentences.first().is_some_and(|s| lower(s, 0..s.text.len()).starts_with("after being killed"));
    let (boosts, unresolved) = (Vec::new(), Vec::new());
    let mut found = Boosts { ctx, slot, boosts, unresolved, holding: false, posthumous };
    let mut last = None;
    // An empowered part's bonus comes after the plain ones, so it never stands in for them.
    let plain = tooltip.sentences.iter().filter(|s| !s.upgraded);
    let mut before = String::new();
    for sentence in plain.chain(tooltip.sentences.iter().filter(|s| s.upgraded)) {
        let whole = lower(sentence, 0..sentence.text.len());
        let timed = seconds_after(ctx, sentence, "for|over|lasts|lasting", 0).map(|(_, s)| s);
        let timed = timed.or_else(|| whole.contains("same duration").then(|| last.clone()).flatten());
        last = timed.clone().or(last);
        found.holding = held(&before) && whole.trim_start().starts_with("during this time");
        before.clone_from(&whole);
        for marker in markers(sentence) {
            if !claimed.iter().any(|name| name == marker.name) {
                found.one(sentence, &marker, timed.as_ref());
            }
        }
    }
    found
}
