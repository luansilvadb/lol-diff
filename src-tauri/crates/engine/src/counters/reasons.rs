//! A note as the screens tell it: a few words and the number for each thing that is in it.

use gamedata::DamageType;

use crate::draft::Note;
use crate::js::descending;
use crate::Reason;

/// Wins in 100 under which a champion is not worth a word.
const LEAST: f64 = 0.3;
/// Champions in one reason: more do not fit in a card.
const NAMED: usize = 2;

/// Wins in 100 as they are told.
pub(super) fn tenth(wins: f64) -> f64 {
    // No minus zero on the screen.
    (wins * 10.0).round() / 10.0 + 0.0
}

/// Gold as it is told, in whole tens: its margin is some tens wide.
pub(super) fn tens(gold: f64) -> f64 {
    (gold / 10.0).round() * 10.0 + 0.0
}

/// Those the pick gains by, or loses by with `side` below zero: the ones that weigh most.
fn named(met: &[(String, f64)], side: f64, key: &str) -> Option<Reason> {
    let mut all: Vec<&(String, f64)> = met.iter().filter(|(_, wins)| wins * side >= LEAST).collect();
    all.sort_by(|a, b| descending(a.1 * side, b.1 * side));
    all.truncate(NAMED);
    let champions: Vec<&str> = all.iter().map(|(id, _)| id.as_str()).collect();
    let wins = all.iter().map(|(_, wins)| wins).sum();
    (!all.is_empty()).then(|| Reason::with(tenth(wins), key, [("champs", champions.join(",").as_str().into())]))
}

pub(super) fn reasons(note: &Note) -> Vec<Reason> {
    let met = [
        named(&note.against, 1.0, "reason.goodAgainst"),
        named(&note.beside, 1.0, "reason.goodWith"),
        named(&note.against, -1.0, "reason.badAgainst"),
        named(&note.beside, -1.0, "reason.badWith"),
    ];
    let one_type = note.one_type.map(|(damage, wins)| {
        let key = match damage {
            DamageType::Ad => "reason.onlyPhysical",
            DamageType::Ap => "reason.onlyMagic",
        };
        Reason::new(tenth(wins), key)
    });
    met.into_iter().flatten().chain(one_type).collect()
}
