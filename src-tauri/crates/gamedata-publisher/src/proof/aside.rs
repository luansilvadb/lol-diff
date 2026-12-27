//! What a `utility` entry of gear answers for: only words that speak of nothing a fight between
//! champions meets. One clause about minions never stands for another about whoever is hit.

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

fn only_elsewhere(clause: &str) -> bool {
    let mut said = clause.to_lowercase();
    let named = ELSEWHERE.iter().any(|word| said.contains(word));
    for theirs in ["enemy minion", "enemy monster", "enemy turret", "enemy tower", "enemy structure"] {
        said = said.replace(theirs, "");
    }
    named && !["champion", "enem", "target"].iter().any(|word| said.contains(word))
}

/// Whether the sheet sets aside, with a reason, every part of `words` that makes `promise`.
pub(super) fn answers(promise: Promise, atoms: &Atoms, words: &str) -> bool {
    if !atoms.iter().any(|atom| entries(promise).contains(&atom.what.as_str())) {
        return false;
    }
    let cut = ["<br>", ". ", "; ", ", "].iter().fold(words.to_string(), |text, at| text.replace(at, "\n"));
    let makes = |clause: &&str| promises(clause).iter().any(|(made, _)| *made == promise);
    let mut clauses = cut.lines().filter(makes).peekable();
    clauses.peek().is_some() && clauses.all(only_elsewhere)
}
