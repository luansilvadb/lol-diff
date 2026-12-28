//! What a `utility` entry of gear answers for: only words that speak of nothing a fight between
//! champions meets. One sentence about minions never stands for another about whoever is hit.

use gamedata_kits::{promises, Promise};

use super::atoms::Atoms;

fn entries(promise: Promise) -> &'static [&'static str] {
    use Promise::*;
    match promise {
        Physical | Magic | TrueDamage => &["utility Structures", "utility Waveclear", "utility Jungle"],
        MoveSpeed => &["utility OutOfCombatSpeed"],
        _ => &[],
    }
}

const ELSEWHERE: [&str; 7] = ["minion", "monster", "turret", "tower", "structure", "out of combat", "out-of-combat"];

// A comma does not part what is done from whom it is done to: the whole sentence must reach no
// champion, and name the other place before or with each part that promises, for what follows may
// only add to it ("increased against minions").
fn only_elsewhere(sentence: &str, makes: impl Fn(&str) -> bool) -> bool {
    let said = sentence.to_lowercase();
    let names = |text: &str| ELSEWHERE.iter().any(|word| text.contains(word));
    let mut reached = said.clone();
    for theirs in ["enemy minion", "enemy monster", "enemy turret", "enemy tower", "enemy structure"] {
        reached = reached.replace(theirs, "");
    }
    if !names(&said) || ["champion", "enem", "target"].iter().any(|word| reached.contains(word)) {
        return false;
    }
    let mut so_far = String::new();
    said.split(", ").all(|part| {
        so_far.push_str(part);
        so_far.push(' ');
        !makes(part) || names(&so_far)
    })
}

/// Whether the sheet sets aside, with a reason, every part of `words` that makes `promise`.
pub(super) fn answers(promise: Promise, atoms: &Atoms, words: &str) -> bool {
    if !atoms.iter().any(|atom| entries(promise).contains(&atom.what.as_str())) {
        return false;
    }
    let cut = ["<br>", ". ", "; "].iter().fold(words.to_string(), |text, at| text.replace(at, "\n"));
    let makes = |clause: &str| promises(clause).iter().any(|(made, _)| *made == promise);
    let mut sentences = cut.lines().filter(|sentence| makes(sentence)).peekable();
    sentences.peek().is_some() && sentences.all(|sentence| only_elsewhere(sentence, makes))
}
