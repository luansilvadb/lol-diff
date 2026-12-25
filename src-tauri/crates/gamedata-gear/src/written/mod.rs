//! The numbers written by hand, and the check that tells when the game's text comes to quote
//! another one. The list itself is in `list.rs`.

mod list;

pub use list::*;

use crate::detect::Finding;

/// A number no record of the game holds.
#[derive(Clone, Copy, Debug)]
pub struct Written {
    /// The piece, growth or utility that counts with it.
    pub effect: &'static str,
    pub value: f64,
    /// The words the game's text would quote it with, `{}` standing where the number does.
    pub words: &'static str,
    /// Whether today's text has those words; one that does not is only checked once it does.
    pub quoted: bool,
    pub source: &'static str,
}

// An ordinal comes before the cardinal it starts with.
const WORDS: [(&str, f64); 12] = [
    ("half", 0.5),
    ("one", 1.0),
    ("two", 2.0),
    ("second", 2.0),
    ("three", 3.0),
    ("third", 3.0),
    ("fourth", 4.0),
    ("four", 4.0),
    ("fifth", 5.0),
    ("five", 5.0),
    ("tenth", 10.0),
    ("ten", 10.0),
];

// Tags carry no words; dropping them lets a phrase run across a colour change.
fn plain(text: &str) -> String {
    let mut inside = false;
    let kept: String = text
        .chars()
        .filter(|c| {
            inside = (inside || *c == '<') && *c != '>';
            !inside && *c != '>'
        })
        .collect();
    kept.to_lowercase()
}

/// The number the text starts with, and what comes after it.
fn number(text: &str) -> Option<(f64, &str)> {
    let digits = text.len() - text.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.').len();
    if let Ok(value) = text[..digits].trim_end_matches('.').parse() {
        return Some((value, &text[digits..]));
    }
    WORDS.iter().find_map(|(word, value)| text.strip_prefix(word).map(|rest| (*value, rest)))
}

// A share is quoted either as such or as a percent.
fn agrees(written: f64, quoted: f64) -> bool {
    (written - quoted).abs() < 1e-9 || (written * 100.0 - quoted).abs() < 1e-9
}

/// Every figure the text puts in the place `words` holds for one.
fn quotes(text: &str, words: &str) -> Vec<f64> {
    let words = words.to_lowercase();
    let Some((before, after)) = words.split_once("{}") else {
        return Vec::new();
    };
    let found = text.match_indices(before).filter_map(|(at, _)| {
        let (value, rest) = number(&text[at + before.len()..])?;
        rest.starts_with(after).then_some(value)
    });
    found.collect()
}

impl Written {
    fn complaint(&self, text: &str) -> Option<String> {
        let figures = quotes(text, self.words);
        if let Some(other) = figures.iter().find(|quoted| !agrees(self.value, **quoted)) {
            return Some(format!(
                "the text now quotes {other} where {} counts with {}, written by hand",
                self.effect, self.value
            ));
        }
        let gone = if self.words.contains("{}") {
            figures.is_empty()
        } else {
            !text.contains(&self.words.to_lowercase())
        };
        (self.quoted && gone).then(|| format!("the text no longer says \"{}\" for {}", self.words, self.effect))
    }
}

/// What the text of one effect says against the numbers written for it.
pub fn check(subject: &str, effect: &str, text: &str) -> Vec<Finding> {
    let text = plain(text);
    let mine = ALL.iter().filter(|written| written.effect == effect);
    mine.filter_map(|written| written.complaint(&text)).map(|what| Finding::new(subject, what)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn complaints(effect: &str, text: &str) -> Vec<String> {
        check("x", effect, text).into_iter().map(|finding| finding.what).collect()
    }

    #[test]
    fn a_text_that_agrees_is_silent() {
        assert!(complaints("Seething Strike", "While fully stacked, every third <b>Attack</b> counts").is_empty());
        assert!(complaints("Now and Forever", "While above half Health, deal more").is_empty());
        assert!(complaints("Spellblade", "your next Attack deals damage").is_empty());
        assert!(complaints("Manaflow", "max Mana (doubled vs. champions)").is_empty());
    }

    #[test]
    fn another_figure_is_reported() {
        let other = complaints("Seething Strike", "every fourth Attack applies");
        assert!(other[0].contains("quotes 4"), "{other:?}");
        let unquoted = complaints("Spellblade", "your next Attack within 8 seconds");
        assert!(unquoted[0].contains("quotes 8"), "{unquoted:?}");
    }

    #[test]
    fn words_that_left_the_text_are_reported() {
        let gone = complaints("Intervention", "strikes after a moment");
        assert!(gone[0].contains("no longer says"), "{gone:?}");
    }

    #[test]
    fn every_written_number_names_its_effect_and_source() {
        assert!(ALL.iter().all(|w| !w.effect.is_empty() && !w.source.is_empty() && !w.words.is_empty()));
    }
}
