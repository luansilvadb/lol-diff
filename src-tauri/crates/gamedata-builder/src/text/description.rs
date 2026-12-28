//! Where the client's export could not work a value out, its descriptions state "0" (in English,
//! often nothing). The game's own tooltip has the value, so it speaks for those.

use lazy_regex::regex;

use super::{html, sentences};

/// How many values `text` states as nothing: a number that is a zero ("0s", "0%", "0.0"; not "10",
/// "0,5" nor the "00" of a time such as "14:00"), or a percent sign that no number comes before.
pub fn missing_values(text: &str) -> usize {
    let visible = regex!(r"<[^<>]*>").replace_all(text, " ");
    let numbers = regex!(r"[0-9]+(?:[.,:][0-9]+)*").find_iter(&visible);
    let zeros = numbers.filter(|n| n.as_str().bytes().all(|digit| matches!(digit, b'0' | b'.' | b',')));
    zeros.count() + regex!(r"(?:^|[^0-9\s])\s*%").find_iter(&visible).count()
}

// What comes before the passives and actives, and them. The stats lines are the record's own
// numbers: an item whose critical strike chance only comes from stacks does give 0% of it.
fn parts(description: &str) -> (&str, &str) {
    let inside = description.strip_suffix("</maintext>").unwrap_or(description);
    let stats = inside.find("</stats>").map(|at| at + "</stats>".len());
    let at = stats.unwrap_or_else(|| inside.strip_prefix("<maintext>").map_or(0, |rest| inside.len() - rest.len()));
    inside.split_at(at)
}

fn joined(head: &str, body: &str) -> String {
    let body = regex!(r"^(?:\s|<br>)+|(?:\s|<br>)+$").replace_all(body, "");
    let gap = if head.ends_with("</stats>") && !body.is_empty() { "<br><br>" } else { "" };
    let end = if head.starts_with("<maintext>") { "</maintext>" } else { "" };
    format!("{head}{gap}{body}{end}")
}

/// Whether the passives or actives of the client's description lack a value.
pub fn lacks_value(description: &str) -> bool {
    missing_values(parts(description).1) > 0
}

/// The description with its passives and actives as `game` tells them, the game's tooltip with its
/// numbers filled in.
pub fn from_game(description: &str, game: &str) -> String {
    joined(parts(description).0, &html::sanitize_html(game))
}

/// The description without the sentences that lack a value, when it lacks more of them than the
/// game's own text writes: those have no value anywhere. None when there is nothing to refuse.
pub fn refuse_missing(description: &str, game: &str) -> Option<String> {
    let (head, body) = parts(description);
    let lacks = |sentence: &str| missing_values(sentence) > 0;
    (missing_values(body) > missing_values(game)).then(|| joined(head, &sentences::without(body, lacks)))
}
