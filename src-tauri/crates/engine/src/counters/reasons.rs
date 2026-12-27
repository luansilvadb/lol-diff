//! A note as the screens tell it: a few words and the number for each thing that is in it, and
//! nothing that is not.

use coach::draft::{Note, Part, Source};
use gamedata::DamageType;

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

fn told(part: &Part) -> Option<Reason> {
    let delta = tenth(part.wins);
    let either = |good, bad| if delta > 0.0 { good } else { bad };
    let reason = match &part.from {
        Source::Lane { gold } => {
            let key = either("reason.laneAhead", "reason.laneBehind");
            Reason::with(delta, key, [("gold", tens(gold.abs()).into())])
        }
        Source::Later => Reason::new(delta, either("reason.laterStronger", "reason.laterWeaker")),
        Source::Against { champion, gold } => {
            let key = either("reason.goodAgainst", "reason.badAgainst");
            Reason::with(delta, key, [("champ", champion.as_str().into()), ("gold", tens(gold.abs()).into())])
        }
        Source::OneType(DamageType::Ad) => Reason::new(delta, "reason.onlyPhysical"),
        Source::OneType(DamageType::Ap) => Reason::new(delta, "reason.onlyMagic"),
    };
    (delta.abs() >= LEAST).then_some(reason)
}

pub(super) fn reasons(note: &Note) -> Vec<Reason> {
    let few = note.own.is_none().then(|| Reason::new(0.0, "reason.fewMatches"));
    note.parts.iter().filter_map(told).chain(few).collect()
}
