//! Whether a note is honest: what it said of each pick, beside what came of it.

use super::super::damage::Damage;
use super::super::seats::{Draft, Taken};
use super::super::strength::{Measured, Strength};
use super::played::Played;
use crate::known::LANES;

/// Picks that were told the same, and what became of them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Told {
    pub said: f64,
    pub happened: Measured,
    pub picks: usize,
}

/// What was said of a pick, and what came of it.
pub(super) type Came = (f64, f64);

impl Told {
    pub(super) fn of(these: impl Iterator<Item = Came>) -> Told {
        let these: Vec<Came> = these.collect();
        let said = these.iter().map(|(said, _)| said).sum::<f64>();
        Told {
            said: said / these.len().max(1) as f64,
            happened: Measured::mean(these.iter().map(|(_, came)| *came)),
            picks: these.len(),
        }
    }
}

/// The team without one of its seats.
fn team(played: &Played, side: usize, but: Option<usize>) -> Vec<Taken> {
    let seats = LANES.into_iter().zip(&played.sides[side]).enumerate();
    let others = seats.filter(|(seat, _)| Some(*seat) != but);
    let taken = others.map(|(_, (lane, champion))| Taken {
        champion: champion.clone(),
        lane: Some(lane),
    });
    taken.collect()
}

/// The note of each of the ten, the other nine being known, and wins in 100 over the usual that
/// came of it. `first`: how often the first side wins, whoever plays.
pub(super) fn picks(table: &Strength, first: f64, one: &Played, damage: Damage) -> Vec<Came> {
    let mut out = Vec::with_capacity(10);
    for (side, usual) in [(0, first), (1, 100.0 - first)] {
        for (seat, lane) in LANES.into_iter().enumerate() {
            let draft = Draft {
                lane,
                allies: team(one, side, Some(seat)),
                enemies: team(one, 1 - side, None),
                banned: Vec::new(),
            };
            let note = table.note(&draft, &one.sides[side][seat], damage);
            out.push((note.wins, one.wins(side) - usual));
        }
    }
    out
}

/// The furthest whole note told by itself.
const FURTHEST: i32 = 4;

pub(super) fn curve(notes: &[Vec<Came>]) -> Vec<Told> {
    let furthest = f64::from(FURTHEST);
    let whole = |said: f64| said.round().clamp(-furthest, furthest);
    let told = (-FURTHEST..=FURTHEST).map(f64::from).map(|step| {
        let these = notes
            .iter()
            .flatten()
            .filter(|(said, _)| whole(*said) == step);
        Told::of(these.copied())
    });
    told.filter(|one| one.picks > 0).collect()
}

/// Wins that each one said brought. The ten of a match win or lose together, so a match pulls the
/// line once, not ten times.
pub(super) fn slope(notes: &[Vec<Came>]) -> Measured {
    let count = notes.iter().flatten().count().max(1) as f64;
    let mean = notes.iter().flatten().map(|(said, _)| said).sum::<f64>() / count;
    let over = |one: &Came| (one.0 - mean, one.1);
    let all = || notes.iter().flatten().map(over);
    let squares: f64 = all().map(|(said, _)| said * said).sum();
    let worth = all().map(|(said, came)| said * came).sum::<f64>() / squares;
    let pull = |(said, came): Came| said * (came - worth * said);
    let pulls = notes
        .iter()
        .map(|one| one.iter().map(over).map(pull).sum::<f64>().powi(2));
    Measured {
        worth,
        margin: 1.96 * pulls.sum::<f64>().sqrt() / squares,
    }
}
