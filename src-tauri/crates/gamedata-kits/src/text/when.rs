//! Whether a number counts in a plain fight: always, only on a condition, only at its best, or
//! not at all (a sum of the others, or damage to minions and monsters).

use std::ops::Range;

use gamedata::kit::When;
use lazy_regex::regex;

use super::tokens::Sentence;
use super::words::lower;

// Text that makes the number about something that is not a champion.
fn for_non_champions(before: &str, inside: &str, after: &str, whole: &str) -> bool {
    let named_inside = regex!(r"(?:to|against) (?:non-champions?|minions?|monsters?|structures?|turrets?)\b")
        .is_match(inside)
        && !inside.contains("champions ");
    let used = regex!(r"\b(?:when|if) used (?:against|on) (?:an? )?(?:minion|(?:jungle )?monster|non-champion)");
    named_inside
        || used.is_match(whole)
        || regex!(
            r"^[\s).,]*(?:to|against|on|vs\.?)\s+(?:non-champions?|minions?|monsters?|jungle|structures?|turrets?|epic)"
        )
        .is_match(after)
        || regex!(r"(?:against|to|damage to|on) (?:non-champions?|minions?|monsters?|structures?|turrets?)\b[^,]*$")
            .is_match(before)
        || regex!(r"^\s*(?:damage (?:to|against)|against) (?:non-champions?|minions?|monsters?)\b").is_match(whole)
}

fn conditional(before: &str, whole: &str) -> bool {
    let trigger = regex!(
        r"\bif\b|^\s*when\b|\bevery (?:third|fourth|fifth|\d+(?:rd|th)?|@[^@]+@(?:rd|th)?) (?:consecutive )?(?:basic )?(?:attack|hit)|\bbelow (?:@[^@]+@|\d+)%|\bagainst (?:enemies|targets|champions) (?:hit|affected|afflicted|marked|slowed|rooted|stunned|below)\b|\bafter [^,]*\bthe first (?:target|enemy|unit)\b"
    );
    let state = regex!(r"\b(?:while|when) (?:in|near|above|below|empowered|upgraded)\b");
    (trigger.is_match(whole) || state.is_match(before)) && !plain_case(whole)
}

// Landing on a champion, or going without an upgrade, is the normal case of a duel.
fn plain_case(whole: &str) -> bool {
    regex!(
        r"\bif (?:\S+ ){0,3}(?:hits?|strikes?|damages?|attacks?)\b[^,]*\b(?:champion|that target|the target|them|an enemy)\b"
    )
    .is_match(whole)
        || regex!(r"\bif (?:it|that|the target) is an enemy\b|\bif \S+ does not have\b|\bif it hits(?:,| nothing)").is_match(whole)
        || regex!(r"\bif (?:the )?(?:enemy|target) is poisoned\b").is_match(whole)
        || regex!(r"^\s*when (?:\S+ ){1,3}(?:lands|arrives|ends|expires)\b|\bwhen (?:used|cast) on an enemy\b").is_match(whole)
}

// A cap or a total restates the hits next to it.
fn restates(before: &str, inside: &str) -> bool {
    let summed = regex!(
        r"\b(?:total damage|for a total of|total of|in total|maximum total|up to a (?:max|maximum) of|max(?:imum)? damage(?: per \w+)?:)|\(\s*max(?:imum)?\b"
    );
    summed.is_match(before) || regex!(r"\(\s*total\s*$").is_match(before) || regex!(r"^\s*total\b").is_match(inside)
}

fn at_best(before: &str, inside: &str, after: &str) -> bool {
    regex!(r"\b(?:increased to|increases to|increasing to|up to|max|maximum|enhanced to|rising to|amplified to|(?:critically strikes?|crits?) for)\b").is_match(before)
        || regex!(r"^\s*(?:max|maximum)\b").is_match(inside)
        || regex!(r"^[^.,]{0,25}\binstead\b").is_match(after)
}

/// None when the number is only about minions, monsters or structures.
pub fn of(sentence: &Sentence, span: &Range<usize>) -> Option<When> {
    let previous = sentence.spans.iter().map(|s| s.range.end).filter(|e| *e <= span.start).max();
    let next = sentence.spans.iter().map(|s| s.range.start).filter(|s| *s >= span.end).min();
    let before = lower(sentence, previous.unwrap_or(0)..span.start);
    let inside = lower(sentence, span.clone());
    let after = lower(sentence, span.end..next.unwrap_or(sentence.text.len()));
    let whole = lower(sentence, 0..sentence.text.len());

    if for_non_champions(&before, &inside, &after, &whole) {
        return None;
    }
    if restates(&before, &inside) {
        return Some(When::Total);
    }
    // "Up to 5 times" caps how often, not the number that follows.
    let before = regex!(r"\bup to (?:\d+|@[^@]+@) [a-z]+").replace_all(&before, "").into_owned();
    let second_of_two = match before.trim() {
        // "<tag>Min</tag> to <tag>Max</tag>": the second is the same hit at its best.
        "to" => previous.is_some(),
        "and" => lower(sentence, 0..span.start).contains("between"),
        _ => false,
    };
    if second_of_two || at_best(&before, &inside, &after) {
        return Some(When::AtBest);
    }
    let elsewhere = regex!(
        r"^[^.,]{0,40}\bto (?:all )?(?:subsequent|other|additional) (?:targets|enemies)\b|^[^.,]{0,20}\b(?:subsequent|other) (?:targets|enemies) (?:hit )?(?:take|receive)"
    );
    let others = regex!(r"\b(?:subsequent|other) (?:targets|enemies) (?:hit )?(?:take|are dealt|receive)\b[^,.]*$");
    // A condition said after "increased to" belongs to the raised number, not to this one.
    let raised = regex!(r"\b(?:increased|increases|increasing)\b");
    let cut = raised.find_iter(&whole).map(|found| found.start()).find(|at| *at >= span.end);
    let own = cut.and_then(|at| whole.get(..at)).unwrap_or(&whole);
    let held = sentence.upgraded || elsewhere.is_match(&after) || others.is_match(&before) || conditional(&before, own);
    Some(if held { When::IfCondition } else { When::Always })
}

/// "Max damage: X physical and Y magic": the second is summed like the first.
pub fn carried(sentence: &Sentence, span: &Range<usize>, previous: Option<(When, usize)>) -> Option<When> {
    let (standing, end) = previous?;
    let between = lower(sentence, end..span.start);
    let summed = matches!(standing, When::Total | When::AtBest);
    let added = matches!(between.trim(), "and" | "+" | "plus" | "physical damage and" | "magic damage and");
    (summed && added).then_some(standing)
}
