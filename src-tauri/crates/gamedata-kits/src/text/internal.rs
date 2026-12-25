//! Cooldowns written in the words: an effect's own ("this effect has a 10 second cooldown") and
//! the one each target keeps ("40 second per-target cooldown").

use gamedata::kit::Formula;
use lazy_regex::regex;

use super::tokens::{Sentence, Tooltip};
use super::words::{markers, number};
use crate::formula::Context;

/// A wait between two procs, and the sentences it may be about, the nearest first.
pub struct Wait {
    pub cooldown: Formula,
    pub sentences: Vec<About>,
}

pub struct About {
    /// The values the sentence names, by the game's names.
    pub values: Vec<String>,
    /// Its words, in lower case.
    pub words: String,
}

fn sentences(tooltip: &Tooltip) -> impl Iterator<Item = (usize, &Sentence)> {
    tooltip.sentences.iter().enumerate().filter(|(_, s)| !s.upgraded && !s.text.to_lowercase().contains("revive"))
}

fn said(ctx: &Context, tooltip: &Tooltip, pattern: &lazy_regex::Regex) -> Option<(usize, Formula)> {
    sentences(tooltip).find_map(|(i, s)| {
        let captured = pattern.captures(&s.text)?;
        Some((i, number(ctx, captured.get(1).or_else(|| captured.get(2))?.as_str())?))
    })
}

fn per_target_words() -> &'static lazy_regex::Regex {
    regex!(
        r"(?i)(@[^@]+@|\b\d+(?:\.\d+)?)[- ]second (?:per[- ]target cooldown|cooldown (?:per|on the same) (?:target|champion|enemy|unit))|(?:same (?:enemy|target|champion) (?:more than )?once every) (@[^@]+@|\d+(?:\.\d+)?) seconds"
    )
}

/// How long the same enemy cannot be affected again.
pub fn per_target(ctx: &Context, tooltip: &Tooltip) -> Option<Formula> {
    said(ctx, tooltip, per_target_words()).map(|(_, f)| f)
}

// Written in the words, or the passive spell's own list where they only say it can be shortened.
fn stated(ctx: &Context, tooltip: &Tooltip, listed: Option<Formula>) -> Option<(usize, Formula)> {
    let own = regex!(
        r"(?i)(?:this (?:effect|passive) has an? |this has an? |\(|\bonce every |\bonly (?:occur|trigger) once every )(@[^@]+@|\d+(?:\.\d+)?)(?:[- ]?s(?:econds?)?(?: static)? cooldown| seconds)|^\s*every (@[^@]+@|\d+) seconds\b[^.]*\bnext (?:basic )?(?:attack|ability)"
    );
    said(ctx, tooltip, own).or_else(|| said(ctx, tooltip, per_target_words())).or_else(|| {
        let shortened = regex!(r"(?i)\b(?:reduces?|refresh(?:es)?) (?:the|this) (?:ability's )?cooldown\b");
        let (at, _) = sentences(tooltip).find(|(_, s)| shortened.is_match(&s.text))?;
        Some((at, listed?))
    })
}

/// The wait of the passive's own effect, per target or not.
pub fn own(ctx: &Context, tooltip: &Tooltip, listed: Option<Formula>) -> Option<Wait> {
    let (at, cooldown) = stated(ctx, tooltip, listed)?;
    let about = |s: &Sentence| About {
        values: markers(s).into_iter().map(|m| m.name.to_string()).collect(),
        words: s.text.to_lowercase(),
    };
    let sentences = tooltip.sentences.get(..=at).unwrap_or_default().iter().rev().map(about).collect();
    Some(Wait { cooldown, sentences })
}
