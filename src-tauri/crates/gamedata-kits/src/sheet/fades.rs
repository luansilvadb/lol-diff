//! Slows and speeds that wear off little by little: the sheet holds what they average.

use gamedata::kit::{Boost, BoostStat, Control, ControlKind};
use lazy_regex::regex;

use crate::formula::algebra;

/// Of something that goes evenly from all of it to nothing.
const AVERAGE: f64 = 0.5;

/// Whether the slow the words give first decays; one they give later is a stronger one that some
/// get, and the sheet holds the first.
fn slow_fades(text: &str) -> bool {
    let said = regex!(r"\bslow(?:s|ed|ing)?\b((?:[^.]|\.\d)*)");
    let Some(found) = said.captures(text) else { return false };
    let after = found.get(1).map_or("", |m| m.as_str());
    let Some(at) = regex!(r"\bdecay(?:s|ing)\b").find(after).map(|m| m.start()) else { return false };
    // Past a speed or a shield, the decay is theirs.
    !["speed", "shield", "health"].iter().any(|other| after[..at].contains(other))
}

/// Which speeds of the ability decay.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fading {
    None,
    /// Only one the words give after another.
    Later,
    First,
}

fn speed_fades(text: &str) -> Fading {
    let any = regex!(r"\bmove(?:ment)? speed\b");
    let fades = regex!(
        r"\bdecaying (?:bonus )?(?P<a>move(?:ment)? speed)|\b(?P<b>move(?:ment)? speed),? (?:that |which )?decay(?:s|ing)\b"
    );
    let Some(found) = fades.captures(text) else { return Fading::None };
    let at = found.name("a").or_else(|| found.name("b")).map(|m| m.start());
    if any.find(text).map(|m| m.start()) == at {
        Fading::First
    } else {
        Fading::Later
    }
}

/// Cuts to its average what the words of the ability say decays.
pub fn average(text: &str, controls: &mut [Control], boosts: &mut [Boost]) {
    let text = text.to_lowercase();
    if slow_fades(&text) {
        for control in controls.iter_mut().filter(|control| control.kind == ControlKind::Slow) {
            control.strength = control.strength.take().map(|strength| algebra::scale(strength, AVERAGE));
        }
    }
    let fading = speed_fades(&text);
    if fading == Fading::None {
        return;
    }
    // What has no end does not decay.
    let speed = |b: &Boost| matches!(b.stat, BoostStat::MoveSpeed | BoostStat::FlatMoveSpeed) && b.duration.is_some();
    let only = boosts.iter().filter(|boost| speed(boost)).count() == 1;
    for boost in boosts.iter_mut().filter(|boost| speed(boost)) {
        if only || fading == Fading::First || boost.conditional {
            boost.amount = algebra::scale(std::mem::take(&mut boost.amount), AVERAGE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{slow_fades, speed_fades, Fading};

    #[test]
    fn what_decays_is_told_from_what_stands_beside_it() {
        let volibear = "nearby enemies are slowed by 50%, decaying over 1 second.";
        assert!(slow_fades(volibear) && speed_fades(volibear) == Fading::None);
        let ahri = "she also gains 40% move speed decaying over 2 seconds.";
        assert!(speed_fades(ahri) == Fading::First && !slow_fades(ahri));
        // The slow holds; only the speed goes away.
        let orianna = "slowing enemies by 30% and granting allies 30% move speed, decaying over 2 seconds.";
        assert!(speed_fades(orianna) == Fading::First && !slow_fades(orianna));
        assert!(!slow_fades("slows by 40% for 1.5 seconds. keg health decays every 2 seconds."));
        assert!(slow_fades("slowing them by 99.5% decaying over 1.5 seconds."));
    }

    #[test]
    fn a_stronger_one_that_decays_is_not_the_one_everybody_gets() {
        // Xerath's Eye of Destruction and Rakan's The Quickness.
        assert!(!slow_fades(
            "slowing by 25%. enemies in the center are slowed by 80% instead, decaying over 2 seconds."
        ));
        let rakan = "gains 75% move speed. the first champion touched grants him 150% decaying move speed.";
        assert_eq!(speed_fades(rakan), Fading::Later);
    }
}
