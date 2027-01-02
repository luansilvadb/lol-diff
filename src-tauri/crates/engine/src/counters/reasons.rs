//! A note as the screens tell it: a few words and the number for each thing that is in it.

use gamedata::DamageType;

use crate::draft::Note;
use crate::Reason;

/// Wins in 100 under which a part is not worth a word.
const LEAST: f64 = 0.3;

/// Wins in 100 as they are told.
pub(super) fn tenth(wins: f64) -> f64 {
    // No minus zero on the screen.
    (wins * 10.0).round() / 10.0 + 0.0
}

/// Gold as it is told, in whole tens: its margin is some tens wide.
pub(super) fn tens(gold: f64) -> f64 {
    (gold / 10.0).round() * 10.0 + 0.0
}

pub(super) fn reasons(note: &Note, facing: Option<&str>) -> Vec<Reason> {
    let against = note.against.zip(facing).map(|((meeting, wins), champion)| {
        let key = if wins > 0.0 { "reason.goodAgainst" } else { "reason.badAgainst" };
        Reason::with(tenth(wins), key, [("champ", champion.into()), ("gold", tens(meeting.gold.abs()).into())])
    });
    let one_type = note.one_type.map(|(damage, wins)| {
        let key = match damage {
            DamageType::Ad => "reason.onlyPhysical",
            DamageType::Ap => "reason.onlyMagic",
        };
        Reason::new(tenth(wins), key)
    });
    let told = |reason: &Reason| reason.delta.is_some_and(|delta| delta.abs() >= LEAST);
    against.into_iter().chain(one_type).filter(told).collect()
}
