//! Meraki Analytics carries the item effects as League wiki markup, the only public source with
//! their numbers ("{{as|9% of the target's '''current''' health}}", "{{rd|9%|6%}}"). This turns
//! the markup into plain English text, which is shown to the player and read by the effect rules.

mod expressions;
mod math;
mod template;

use lazy_regex::{regex, Captures};

use crate::js;

/// Bounded: malformed markup must not loop.
const MAX_ROUNDS: usize = 40;

pub fn wiki_to_plain(markup: &str) -> String {
    let innermost = regex!(r"\{\{([^{}]*)\}\}");
    let mut text = markup.to_string();
    for _ in 0..MAX_ROUNDS {
        if !innermost.is_match(&text) {
            break;
        }
        text = innermost.replace_all(&text, |c: &Captures| template::expand(&c[1])).into_owned();
    }
    let text = regex!(r"\[\[(?:[^\]|]*\|)?([^\]]*)\]\]").replace_all(&text, "$1");
    let text = regex!(r"'{2,}").replace_all(&text, "");
    let text = regex!(r"<[bB][rR][\s\x{FEFF}--\x{85}]*/?>").replace_all(&text, " ");
    let text = regex!(r"<[^>]+>").replace_all(&text, "");
    let text = math::replace_linear(&text.replace(['{', '}'], ""));
    let text = expressions::compute(&text);
    // Radius markers of the wiki ("cr 600 units"). The digit is put back where the TypeScript
    // only looks ahead at it, which the regex crate cannot.
    let text = regex!(r"(?-u:\b)[ce]r ([0-9])").replace_all(&text, "$1");
    let text = regex!(r"[\s\x{FEFF}--\x{85}]+").replace_all(&text, " ");
    let text = regex!(r"[\s\x{FEFF}--\x{85}]+([.,;:)%])").replace_all(&text, "$1");
    let text = regex!(r"\([\s\x{FEFF}--\x{85}]+").replace_all(&text, "(");
    js::trim(&text).to_string()
}
