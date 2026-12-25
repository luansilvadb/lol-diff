//! What a condition leaves of a bonus: a value is what an effect yields on average in a fight,
//! not its maximum.

use lazy_regex::regex;

use super::reading::Effect;

/// A bonus that grows from nothing with a condition ("up to 15% bonus damage based on their
/// bonus Health") yields half of its maximum on average. One that stacks up stays at its maximum
/// for the fight and counts whole. `before` is the text that leads to the percentage.
pub(super) fn growth_share(sentence: &str, before: &str) -> f64 {
    if before.ends_with("up to ") && sentence.contains("based on") {
        0.5
    } else {
        1.0
    }
}

/// A bonus against targets below a share of their health works for that part of their health
/// bar. The owner's own health is another matter: only a condition on the target counts.
pub(super) fn low_health_share(effect: &Effect, sentence: &str) -> f64 {
    let below = regex!(
        r"(?i)\b(?:enemy|enemies|champions?|targets?)(?: (?:that|who) (?:is|are))? below #([0-9]+)% (?:(?:max|maximum) )?Health"
    );
    let health = below.captures(sentence).and_then(|found| found.get(1));
    health.map_or(1.0, |index| effect.number(index.as_str()) / 100.0)
}
