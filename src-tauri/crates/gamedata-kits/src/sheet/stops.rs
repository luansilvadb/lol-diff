//! Shots that go no farther than the first they meet.

use lazy_regex::regex;

/// Said of an area around whoever was met, or of those behind: the shot stops, what it does goes on.
fn spreads(text: &str) -> bool {
    regex!(r"surrounding|nearby|explo|enemies|splash|subsequent|area|others|behind|erupt").is_match(text)
}

/// Whether the words of a skill shot, all of them, say that it hurts or holds only the first in its
/// way. The records have the same shape for a spear that pierces and for a hook that does not.
pub fn at_the_first(text: &str) -> bool {
    let text = text.to_lowercase();
    let met = regex!(
        r"\bfirst (?:enemy champion|enemy|champion|target|unit)(?: or [a-z ]+?)?(?:,? (?:hit|struck|it (?:hits|strikes))\b|,)"
    );
    let Some(at) = met.find(&text).map(|found| found.start()) else { return false };
    // Hurting comes earlier for a strike that goes through, of which only the first one hit gives
    // something back.
    let before = text[..at].rsplit_once(". ").map_or("", |(before, _)| before);
    !before.contains("damage") && !spreads(&text)
}

#[cfg(test)]
mod tests {
    use super::at_the_first;

    #[test]
    fn a_hook_stops_and_a_spear_goes_on() {
        assert!(at_the_first(
            "Fires their right hand, pulling the first enemy hit towards them and dealing magic damage."
        ));
        assert!(!at_the_first("Fires a bolt that deals magic damage to enemies it passes through."));
        // The orb stops, and all around it are hurt.
        assert!(!at_the_first("Fires an orb, dealing damage to the first enemy hit and all surrounding enemies."));
        // The thrust goes through; the first one it hits is what counts for something else.
        assert!(!at_the_first("Thrusts, dealing physical damage. The first enemy hit takes the effects of an attack."));
    }
}
