//! What a `utility` entry of gear answers for: only words that speak of nothing a fight between
//! champions meets. One sentence about minions never stands for another about whoever is hit.

use gamedata_kits::{promises, Promise};

use super::atoms::Atoms;

// The entries that may answer a promise, and the places away from champions that can govern it:
// being out of combat tells when one moves faster, never whom a hit lands on.
fn entries(promise: Promise) -> (&'static [&'static str], &'static [&'static str]) {
    use Promise::*;
    match promise {
        Physical | Magic | TrueDamage => (
            &["utility Structures", "utility Waveclear", "utility Jungle"],
            &["minion", "monster", "turret", "tower", "structure"],
        ),
        MoveSpeed => (&["utility OutOfCombatSpeed"], &["out of combat", "out-of-combat"]),
        _ => (&[], &[]),
    }
}

// Where the next clause starts, with its own subject and whom it reaches.
const JOINTS: [&str; 4] = [", and ", ", then ", ", but ", " and your "];

// What a kill, or anything "after" it, only sets off: no target of the hit that follows.
fn sets_off(part: &str, promise: Promise) -> bool {
    let trigger = part.starts_with("after ") || part.contains("killing ") || part.contains("you kill ");
    promise != Promise::MoveSpeed && trigger
}

// A comma does not part what is done from whom it is done to: the whole sentence must reach no
// champion, and each clause name the other place before or with each part of it that promises,
// for what follows may only add to it ("increased against minions").
fn only_elsewhere(sentence: &str, promise: Promise, makes: impl Fn(&str) -> bool) -> bool {
    let said = sentence.to_lowercase();
    let places = entries(promise).1;
    let names = |text: &str| places.iter().any(|word| text.contains(word));
    let mut reached = said.clone();
    for theirs in ["enemy minion", "enemy monster", "enemy turret", "enemy tower", "enemy structure"] {
        reached = reached.replace(theirs, "");
    }
    if !names(&said) || ["champion", "enem", "target"].iter().any(|word| reached.contains(word)) {
        return false;
    }
    let clauses = JOINTS.iter().fold(said, |text, joint| text.replace(joint, "\n"));
    clauses.lines().all(|clause| {
        let mut so_far = String::new();
        clause.split(", ").all(|part| {
            if !sets_off(part, promise) || makes(part) {
                so_far.push_str(part);
                so_far.push(' ');
            }
            !makes(part) || names(&so_far)
        })
    })
}

/// Whether the sheet sets aside, with a reason, every part of `words` that makes `promise`.
pub(super) fn answers(promise: Promise, atoms: &Atoms, words: &str) -> bool {
    if !atoms.iter().any(|atom| entries(promise).0.contains(&atom.what.as_str())) {
        return false;
    }
    let cut = ["<br>", ". ", "; "].iter().fold(words.to_string(), |text, at| text.replace(at, "\n"));
    let makes = |clause: &str| promises(clause).iter().any(|(made, _)| *made == promise);
    let mut sentences = cut.lines().filter(|sentence| makes(sentence)).peekable();
    sentences.peek().is_some() && sentences.all(|sentence| only_elsewhere(sentence, promise, makes))
}
