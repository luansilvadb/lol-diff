//! What the notes say of matches really played, from the ten champions alone: who won, and who was
//! ahead in each lane at 14 minutes.
//!
//! The odd matches of a file, by the order they come in, are there to try things on; the even ones
//! are only for telling how good the result is.

use serde::{Deserialize, Serialize};

use super::seats::{Draft, Taken};
use super::table::{DraftTable, Scenes};
use crate::clashes::{Bin, Score};
use crate::known::LANES;
use crate::parallel;

/// A match as it is kept: the five of each side in the order of `LANES`.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Played {
    pub sides: [[String; 5]; 2],
    pub won: usize,
    /// By side and lane, gold and level.
    #[serde(default)]
    pub at14: Option<[[[f64; 2]; 5]; 2]>,
}

/// By how much side 0 is ahead, in whatever its author counts in: in the match, and in each lane.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Guess {
    pub whole: f64,
    pub lanes: [f64; 5],
}

/// Between two who meet in their lane, the lane tells; the junglers meet elsewhere.
fn in_lane([lane, met, _]: Scenes, seat: usize) -> f64 {
    if seat == 1 {
        met
    } else {
        lane
    }
}

fn guess(table: &DraftTable, sides: &[[String; 5]; 2]) -> Option<Guess> {
    let taken = |side: usize, but: Option<usize>| {
        let others = (0..LANES.len()).filter(|&seat| Some(seat) != but);
        let others = others.map(|seat| Taken {
            champion: sides[side][seat].clone(),
            lane: Some(LANES[seat]),
        });
        others.collect::<Vec<_>>()
    };
    let mut out = Guess::default();
    for (side, sign) in [(0, 1.0), (1, -1.0)] {
        for (seat, lane) in LANES.into_iter().enumerate() {
            let draft = Draft {
                lane,
                allies: taken(side, Some(seat)),
                enemies: taken(1 - side, None),
                banned: Vec::new(),
            };
            let note = table.note(&draft, &sides[side][seat])?;
            out.whole += sign * note.seconds;
            out.lanes[seat] += sign * in_lane(note.scenes, seat);
        }
    }
    Some(out)
}

/// What the table says of each match. `None` for one with somebody it does not know.
pub fn guesses(table: &DraftTable, all: &[Played], threads: usize) -> Vec<Option<Guess>> {
    parallel::map(threads, all, |one| guess(table, &one.sides))
}

#[derive(Clone, Debug, Serialize)]
pub struct Proof {
    /// How often the side the guess prefers won the match. Chance is one half.
    pub won: Score,
    /// How often the one it prefers in each lane had more gold at 14 minutes.
    pub ahead: [Score; 5],
    /// From the surest matches to the least sure, in parts of the same size: the chance it gave to
    /// the side it prefers, and how often that one won.
    pub curve: Vec<Bin>,
    /// Logarithm of the odds that each unit of `Guess::whole` is worth.
    pub worth: f64,
}

/// How often a guess was right. One that prefers nobody is half right.
fn right(all: impl Iterator<Item = (f64, bool)>) -> Score {
    let all = all.map(|(said, happened)| match said {
        0.0 => 0.5,
        _ => f64::from(u8::from((said > 0.0) == happened)),
    });
    let all: Vec<f64> = all.collect();
    let count = all.len();
    let mean = all.iter().sum::<f64>() / count.max(1) as f64;
    let spread: f64 = all.iter().map(|one| (one - mean).powi(2)).sum();
    Score {
        mean,
        doubt: 1.96 * spread.sqrt() / count.max(1) as f64,
        count,
    }
}

fn chance(said: f64, worth: f64) -> f64 {
    1.0 / (1.0 + (-said * worth).exp())
}

/// The one number that turns what a guess counts in into chances, as the matches to try things on
/// bear out: Newton's steps, which cannot get lost with a single weight.
fn worth(all: &[(Guess, &Played)]) -> f64 {
    let mut worth = 0.0;
    for _ in 0..25 {
        let (mut slope, mut bend) = (0.0, f64::MIN_POSITIVE);
        for (guess, played) in all {
            let said = chance(guess.whole, worth);
            slope += guess.whole * (f64::from(u8::from(played.won == 0)) - said);
            bend += guess.whole * guess.whole * said * (1.0 - said);
        }
        worth += slope / bend;
    }
    worth
}

/// Parts the matches are told in.
const PARTS: usize = 5;

/// Each match is looked at from the side the guess favours: the other one says the same thing.
fn curve(mut all: Vec<(f64, bool)>) -> Vec<Bin> {
    for (said, won) in &mut all {
        if *said < 0.5 {
            (*said, *won) = (1.0 - *said, !*won);
        }
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    let parts = all.chunks(all.len().div_ceil(PARTS).max(1));
    let told = parts.map(|part| Bin {
        said: part.iter().map(|(said, _)| said).sum::<f64>() / part.len() as f64,
        happened: right(part.iter().map(|&(_, won)| (1.0, won))),
    });
    told.collect()
}

/// How good the guesses are for the matches of `judged`, once `tried` has told what they are worth.
pub fn prove(tried: &[(Guess, &Played)], judged: &[(Guess, &Played)]) -> Proof {
    let worth = worth(tried);
    let lane = |seat: usize| {
        let told = judged.iter().filter_map(|(guess, played)| {
            let [mine, theirs] = played.at14.as_ref()?.map(|side| side[seat][0]);
            Some((guess.lanes[seat], mine > theirs))
        });
        right(told)
    };
    let chances = judged.iter();
    let chances = chances.map(|(guess, played)| (chance(guess.whole, worth), played.won == 0));
    Proof {
        won: right(
            judged
                .iter()
                .map(|(guess, played)| (guess.whole, played.won == 0)),
        ),
        ahead: std::array::from_fn(lane),
        curve: curve(chances.collect()),
        worth,
    }
}
