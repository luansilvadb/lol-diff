//! One effect as the rules read it: its English text with and without the markup, and the numbers
//! behind each `#N`.

use lazy_regex::regex;

use crate::text::{Amount, Markup, Scope, Stat, Value};

pub(super) struct Effect<'a> {
    pub name: &'a str,
    /// Without icons, keeping the tags, which say what kind of thing a number is.
    pub tagged: String,
    /// Words and numbers only.
    pub bare: String,
    values: &'a [Value],
}

impl<'a> Effect<'a> {
    pub fn of(markup: &'a Markup) -> Self {
        let tagged = regex!(r"%i:\w+%").replace_all(&markup.text, "");
        let tagged = regex!(r"<br\s*/?>|<li>").replace_all(&tagged, " ");
        let tagged = regex!(r"\s+").replace_all(&tagged, " ").trim().to_string();
        let bare = regex!(r"<[^<>]*>").replace_all(&tagged, "");
        let bare = regex!(r"\s+").replace_all(&bare, " ").into_owned();
        Self { name: &markup.name, tagged, bare, values: &markup.values }
    }

    fn value(&self, index: &str) -> Option<&Value> {
        self.values.get(index.parse::<usize>().ok()?)
    }

    /// What `#index` is worth without the owner's stats: the mean of melee and ranged, and of the
    /// first and last level.
    pub fn number(&self, index: &str) -> f64 {
        self.value(index).map_or(0.0, |value| value.mean(|amount| amount.flat.mean()))
    }

    /// The ratio `#index` adds of a stat, in percent; the same mean.
    pub fn ratio(&self, index: &str, stat: Stat, scope: Scope) -> f64 {
        let of = |amount: &Amount| {
            let terms = amount.terms.iter().filter(|term| term.stat == stat && term.scope == scope);
            terms.map(|term| term.ratio.mean() * 100.0).sum()
        };
        self.value(index).map_or(0.0, |value| value.mean(of))
    }

    /// The sentences of one of the two texts.
    pub fn sentences(text: &str) -> impl Iterator<Item = &str> {
        text.split(". ")
    }
}
