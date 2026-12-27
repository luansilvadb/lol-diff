//! An effect's markup as the player reads it: plain text, numbers filled in, icons as words.

use lazy_regex::{regex, Captures};

use super::words::Words;
use super::{format, marker, Unsolved};
use crate::model::GameItem;
use crate::text::sentences;

// Stands where the game has nothing to state: no string of its own has this character.
const NOTHING: &str = "\u{1}";

// A number the game counts during the match ("@f2@"), alone in parentheses, says nothing outside.
fn without_live(text: &str) -> String {
    let live = regex!(r"\s*\((?:\s|<[^>]+>)*@f[0-9]+@(?:\s|<[^>]+>)*\)");
    live.replace_all(text, "").into_owned()
}

// Parentheses left with nothing but markup, which some strings have.
fn without_empty(text: &str) -> String {
    regex!(r"\(\s*(?:<[^<>]*>\s*)*\)").replace_all(text, "").into_owned()
}

// "(cooldown: 30s) per target" on a line of its own would run into the sentence after it.
fn joined_cooldown(text: &str) -> String {
    let line = regex!(r"^((?:\s|<[^<>]*>)*)\(([^()]*)\)\s*([a-zà-ú][^<>().]{0,20}?)\s*\.?\s*<br\s*/?>");
    line.replace(text, "$1($2 $3) ").into_owned()
}

// Icons that carry meaning become words; the others only decorate the word after them.
fn icons(text: &str, words: &Words) -> String {
    let cooldown = format!("({}: ", words.cooldown);
    let text = regex!(r"\(\s*%i:cooldown%\s*|%i:cooldown%\s*\(").replace_all(text, cooldown.as_str());
    let text = regex!(r"%i:cooldown%").replace_all(&text, words.cooldown);
    let text = regex!(r"%i:scaleLevel%").replace_all(&text, words.level);
    let range = |c: &Captures| format!("{}: ", if &c[1] == "melee" { words.melee } else { words.ranged });
    let text = regex!(r"%i:(melee|ranged)(?:Active|Inactive)%\s*").replace_all(&text, range);
    // A space, as some strings have nothing else between two words but an icon; not after the
    // "+" of "+%i:scaleCrit% 25%".
    let text = regex!(r"\+%i:\w+% ?").replace_all(&text, "+");
    regex!(r"%i:\w+%").replace_all(&text, " ").into_owned()
}

/// Replaces every `@marker@`, with the unit written after it, by what `write` makes of them.
pub(super) fn markers(
    text: &str,
    mut write: impl FnMut(&str, &str) -> Result<String, Unsolved>,
) -> Result<String, Unsolved> {
    let pattern = regex!(r"@([^@\s<>]+)@(\s?%|s\b)?");
    let text = without_live(text);
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    for found in pattern.captures_iter(&text) {
        let (Some(whole), Some(name)) = (found.get(0), found.get(1)) else { continue };
        let unit = found.get(2).map_or("", |unit| unit.as_str().trim_start());
        out.push_str(&text[copied..whole.start()]);
        out.push_str(&write(name.as_str(), unit)?);
        copied = whole.end();
    }
    out.push_str(&text[copied..]);
    Ok(out)
}

fn plain(text: &str, words: &Words) -> String {
    let text = regex!(r"<li>").replace_all(text, " • ");
    let text = regex!(r"<br\s*/?>").replace_all(&text, " ");
    let text = regex!(r"<[^<>]*>").replace_all(&text, "");
    // Literal numbers of the strings are written with a dot in every language.
    let decimal = |c: &Captures| format!("{}{}{}", &c[1], words.decimal, &c[2]);
    let text = regex!(r"([0-9])\.([0-9])").replace_all(&text, decimal);
    let text = regex!(r"\s+").replace_all(&text, " ");
    let text = regex!(r" ([.,;:!?)])").replace_all(&text, "$1");
    let text = text.replace("( ", "(");
    let text = text.trim();
    let text = text.strip_prefix('•').unwrap_or(text).trim();
    let mut letters = text.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first.chain(letters).collect()
}

// A value of nothing is not stated: a data value the record leaves out reads as 0.
fn number(record: &GameItem, name: &str, unit: &str, words: &Words) -> Result<String, Unsolved> {
    let value = marker::value(record, name)?;
    Ok(if value.is_nothing() { NOTHING.to_string() } else { format::value(&value, unit, words) })
}

// What holds nothing goes: the parentheses around it ("a cooldown of 0s"), else its sentence.
fn without_nothing(text: String) -> String {
    if !text.contains(NOTHING) {
        return text;
    }
    let text = regex!(r"\s*\([^()]*\x01[^()]*\)").replace_all(&text, "");
    sentences::without(&text, |sentence| sentence.contains(NOTHING))
}

fn filled(
    text: &str,
    words: &Words,
    write: impl FnMut(&str, &str) -> Result<String, Unsolved>,
) -> Result<String, Unsolved> {
    let text = joined_cooldown(&icons(&without_empty(text), words));
    Ok(without_nothing(markers(&text, write)?))
}

pub(super) fn render(text: &str, record: &GameItem, words: &Words) -> Result<String, Unsolved> {
    let filled = filled(text, words, |name, unit| number(record, name, unit, words))?;
    Ok(plain(&filled, words))
}

/// The string with its numbers filled in and its markup kept; a value that cannot be worked out
/// takes its sentence with it.
pub(super) fn render_markup(text: &str, record: &GameItem, words: &Words) -> Result<String, Unsolved> {
    let filled = filled(text, words, |name, unit| {
        Ok(number(record, name, unit, words).unwrap_or_else(|_| NOTHING.to_string()))
    })?;
    let text = regex!(r"\s+").replace_all(&filled, " ");
    let text = regex!(r" ([.,;:!?)])").replace_all(&text, "$1");
    Ok(regex!(r"^(?:\s|<br\s*/?>)+|(?:\s|<br\s*/?>)+$").replace_all(&text, "").into_owned())
}
