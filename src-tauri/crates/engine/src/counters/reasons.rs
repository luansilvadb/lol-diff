//! A note of the simulator as the screens tell it: points and a few words for each thing that
//! moved it.

use coach::draft::{Note, Part, Scenes};

use crate::Reason;

/// Points a second of fighting a minute is worth. The best picks of a draft are some six to eight
/// seconds over the usual one, and that is to read as a very good pick beside the few points that
/// the player's own pool and results give.
const POINTS: f64 = 3.5;
/// A change of fewer points than this is not worth a word.
const LEAST: f64 = 2.0;

pub(super) fn points(seconds: f64) -> f64 {
    seconds * POINTS
}

fn told(seconds: f64) -> Option<f64> {
    let delta = points(seconds).round();
    (delta.abs() >= LEAST).then_some(delta)
}

fn of_part(part: &Part) -> Option<Reason> {
    let delta = told(part.scenes.iter().sum())?;
    let key = match (part.ally, delta > 0.0) {
        (false, true) => "reason.goodAgainst",
        (false, false) => "reason.badAgainst",
        (true, true) => "reason.goodWith",
        (true, false) => "reason.badWith",
    };
    Some(Reason::with(delta, key, [("champ", part.champion.as_str().into())]))
}

const STRONG: [&str; 3] = ["reason.strongLane", "reason.strongSkirmish", "reason.strongTeam"];
const WEAK: [&str; 3] = ["reason.weakLane", "reason.weakSkirmish", "reason.weakTeam"];

// Named after the scene that makes the most of it.
fn of_strength(strength: &Scenes) -> Option<Reason> {
    let delta = told(strength.iter().sum())?;
    let side = if delta > 0.0 { STRONG } else { WEAK };
    let scenes = strength.iter().zip(side).max_by(|a, b| (a.0 * delta).total_cmp(&(b.0 * delta)));
    scenes.map(|(_, key)| Reason::new(delta, key))
}

fn of_answers(seconds: f64) -> Option<Reason> {
    let delta = told(seconds)?;
    Some(Reason::new(delta, if delta > 0.0 { "reason.safeBlind" } else { "reason.riskyBlind" }))
}

pub(super) fn reasons(note: &Note) -> Vec<Reason> {
    let parts = note.parts.iter().filter_map(of_part);
    parts.chain(of_strength(&note.strength)).chain(of_answers(note.answers)).collect()
}
