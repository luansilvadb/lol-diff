//! Leaving a sentence out of a description, for one that has no value to state.

use lazy_regex::regex;

/// Stands where the game has nothing to state: no string of its own has this character.
pub(super) const NOTHING: &str = "\u{1}";

// Where each sentence of a paragraph starts: after a point that a capital or a tag follows ("máx.
// de" goes on), after a line break, and at a list entry.
fn starts(text: &str) -> Vec<usize> {
    let ends = regex!(r"<br\s*/?>|[.!?](?:</[^<>]*>)*(?:\s|<br\s*/?>)+|<li>");
    let mut starts = vec![0];
    for end in ends.find_iter(text) {
        let next = text[end.end()..].chars().next();
        if end.as_str() == "<li>" {
            starts.push(end.start());
        } else if end.as_str().starts_with("<br") || next.is_some_and(|c| c.is_uppercase() || c == '<') {
            starts.push(end.end());
        }
    }
    starts.push(text.len());
    starts.dedup();
    starts
}

// Names, cooldowns and markup say nothing of what an effect does.
fn says_nothing(paragraph: &str) -> bool {
    let names = regex!(r"<(?:passive|active)>[^<]*</(?:passive|active)>|\([^()]*\)|<[^<>]*>");
    !names.replace_all(paragraph, "").chars().any(char::is_alphanumeric)
}

// An effect's paragraph without the sentences `left_out` names; None when nothing is left to say.
fn kept(paragraph: &str, left_out: &impl Fn(&str) -> bool) -> Option<String> {
    let sentences: Vec<&str> = starts(paragraph).windows(2).map(|at| &paragraph[at[0]..at[1]]).collect();
    if !sentences.iter().any(|sentence| left_out(sentence)) {
        return Some(paragraph.to_string());
    }
    let kept: String = sentences.into_iter().filter(|sentence| !left_out(sentence)).collect();
    let trailing = regex!(r"(?:\s|<br\s*/?>|<li>)+$");
    (!says_nothing(&kept)).then(|| trailing.replace(&kept, "").into_owned())
}

/// What holds `NOTHING` goes: the parentheses around it ("a cooldown of 0s"), else its sentence.
pub(super) fn without_nothing(text: String) -> String {
    if !text.contains(NOTHING) {
        return text;
    }
    let text = regex!(r"\s*\([^()]*\x01[^()]*\)").replace_all(&text, "");
    without(&text, |sentence| sentence.contains(NOTHING))
}

/// `html` without the sentences `left_out` names, and without the effects that leaves bare.
pub(super) fn without(html: &str, left_out: impl Fn(&str) -> bool) -> String {
    let paragraphs = regex!(r"(?:<br\s*/?>\s*){2,}").split(html);
    let kept: Vec<String> = paragraphs.filter_map(|paragraph| kept(paragraph, &left_out)).collect();
    kept.join("<br><br>")
}
