//! What a tooltip's sentences say, for the shapes the game keeps writing. The sentence only tells
//! what each number is for: the number itself is always the record's.

mod links;
mod sentences;
mod spread;
mod words;

pub use links::Links;
pub use sentences::{at_health, per_takedown, read, steps};
pub use spread::with_missing_health;

use gamedata::kit::Formula;

use crate::calc::scale;
use crate::make::{Read, Reader};
use crate::text::{plain, value_name};

/// The text on one line, without tags: a sentence runs across colours and line ends.
fn told(text: &str) -> String {
    plain(text).split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A number as the text shows it: `@Name*100@%`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    raw: String,
    percent: bool,
}

impl Shown {
    fn new(raw: &str, percent: &str) -> Self {
        Self { raw: raw.to_string(), percent: percent == "%" }
    }

    pub fn name(&self) -> String {
        value_name(&self.raw)
    }

    /// As the sheets keep it: what is shown as a percentage is a share.
    pub fn read(&self, r: &Reader) -> Read<Formula> {
        let name = self.name();
        let value = if r.record.calc(&name).is_some() { r.calc(&name)? } else { r.num(&name)? };
        // "@X*100@%" is a share already, and so is a calculation the game shows as a percentage by
        // itself; "@X@%" is in points.
        let points = self.percent && !self.raw.contains("*100");
        Ok(if points { scale(value, 0.01) } else { value })
    }

    /// The same where it is one figure at every level.
    pub fn number(&self, r: &Reader) -> Read<f64> {
        Ok(self.read(r)?.value(1, 1, &|_| 0.0))
    }
}

/// For a recipe whose effect is one sentence: an error once the text no longer has it.
pub fn said(names: Vec<String>) -> Read<()> {
    if names.is_empty() {
        return Err("the text no longer says it in the words it is read by".to_string());
    }
    Ok(())
}
