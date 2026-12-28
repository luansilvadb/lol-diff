//! What only the words of gear tell about a promise: one the sheet keeps in a shape the promise has
//! no name for, and one the game took out of them.

use gamedata_kits::{promises, Promise};

use super::atoms::Atoms;
use super::delivered;

fn cuts_shields(said: &str) -> bool {
    ["damage to shields", "damage against shields"].iter().any(|words| said.contains(words))
}

// "0.7% damage as true damage": a share of the damage dealt, not of health or of a stat.
fn share_dealt_as_true(said: &str) -> bool {
    const WHICH: [&str; 6] = ["of", "the", "your", "bonus", "extra", "additional"];
    let before = said.split_once(" damage as true damage").map(|(before, _)| before);
    let share = before.and_then(|before| before.split(' ').rev().find(|word| !WHICH.contains(word)));
    share.is_some_and(|word| word.ends_with('%'))
}

type Said = fn(&str) -> bool;

/// The atom that keeps `promise` too, where the words say it this way.
fn shape(promise: Promise) -> Option<(&'static str, Said)> {
    match promise {
        // Shields that take more are shields that hold less, and no bonus on the damage says it.
        Promise::Amplify => Some(("effect ShieldBreak", cuts_shields)),
        // That much more damage, whatever its kind.
        Promise::TrueDamage => Some(("effect Amplify", share_dealt_as_true)),
        _ => None,
    }
}

// One sentence a line: what one sentence takes back, the next one may still promise.
fn sentences(words: &str) -> String {
    ["<br>", ". ", "; "].iter().fold(words.to_string(), |text, at| text.replace(at, "\n"))
}

fn makes(words: &str, promise: Promise) -> bool {
    promises(words).iter().any(|(made, _)| *made == promise)
}

/// Whether the sheet keeps `promise` in the shape every sentence that makes it speaks of.
pub(super) fn answers(promise: Promise, atoms: &Atoms, words: &str) -> bool {
    let Some((atom, said)) = shape(promise) else { return false };
    if !atoms.iter().any(|known| known.counted && known.what == atom) {
        return false;
    }
    let cut = sentences(words);
    let mut sentences = cut.lines().filter(|sentence| makes(sentence, promise)).peekable();
    sentences.peek().is_some() && sentences.all(|sentence| said(&sentence.to_lowercase()))
}

/// Whether `what`, which a sheet counted and counts no more, served only promises that the words
/// `before` made and the words `after` take back.
pub(super) fn taken_back(what: &str, before: &str, after: &str) -> bool {
    let told = |sentence: &str| promises(sentence).iter().any(|(made, _)| delivered::serves(*made, what));
    let serves = |words: &str| sentences(words).lines().any(told);
    serves(before) && !serves(after)
}
