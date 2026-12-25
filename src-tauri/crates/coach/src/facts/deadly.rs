//! How deadly each kind of fight is between the usual ten, by the simulator as it is today.
//!
//! `advisor` makes fights of the deaths counted in real matches with it. It is worked out again
//! with every table, so that a change of the simulator cannot leave it behind; `coach facts` prints
//! it next to the same figure of matches really played.

use advisor::economy::income::gold_at;
use advisor::{Deadly, DEADLY_AT};
use combat::Tuning;
use fighters::Sheets;

use super::deeds::{tuned, Deeds};
use super::moment::Moment;
use crate::book::Book;
use crate::future::Actor;
use crate::known::{Placed, Seat, LANES};
use crate::lineup::draws;
use crate::parallel;
use crate::typical::{everyone, Extra, Typical};

/// Teams put against each other at each minute. A prime, as `draws` asks for.
const LINEUPS: usize = 31;
/// How far real players are from the usual gold of their lane, as a share of it (2,900 public
/// matches, much the same from minute 5 to 30): the whole team, and each one beside that. Nobody
/// dies in a trade between two who are exactly alike, and real ones hardly ever are.
const TEAM_APART: f64 = 0.09;
const APART: [f64; 5] = [0.0, 0.074, -0.182, 0.182, -0.074];
/// Levels that come with being ahead by the usual gold itself: real ones are 0.6 to 1.1 apart.
const LEVELS: f64 = 5.0;

/// Two teams of anyone who plays each lane, as they are at `minute`, one ahead of the other and
/// everybody ahead or behind in turns.
fn teams(book: &Book, cast: &[Vec<Extra>; 5], lineup: usize, minute: f64) -> [Vec<Actor>; 2] {
    [0, 1].map(|side| {
        let team = if (lineup + side).is_multiple_of(2) {
            TEAM_APART
        } else {
            -TEAM_APART
        };
        let seats = LANES.iter().zip(cast).enumerate();
        let seats = seats.filter_map(|(at, (&lane, cast))| {
            let name = draws(cast, side * LANES.len() + at, LINEUPS)[lineup]?;
            let lead = team + APART[(at + lineup / 2 * (1 + side)) % APART.len()];
            // The runes and spells of the table keep people alive far better than those really
            // taken: with them, only a third as many die in lane as in real matches.
            let seat = Seat {
                earned: Some(gold_at(lane, minute) * (1.0 + lead)),
                runes: Some(Vec::new()),
                spells: Some(Vec::new()),
                ..Seat::default()
            };
            let mut actor = Actor::new(book, &Placed { seat, lane }, name, minute);
            actor.level = (actor.level + LEVELS * lead).clamp(1.0, 18.0);
            Some(actor)
        });
        seats.collect()
    })
}

/// Chance that someone dies in a fight of theirs. `None` when nobody fights some kind of them, as
/// with an empty table.
pub fn deadly(sheets: &Sheets, typical: &Typical, threads: usize) -> Option<Deadly> {
    let book = &Book::new(sheets, typical);
    let cast = LANES.map(|lane| everyone(sheets, lane));
    let all: Vec<(usize, usize)> = (0..LINEUPS)
        .flat_map(|lineup| [0, 1, 2].map(|at| (lineup, at)))
        .collect();
    let parts = parallel::map(threads, &all, |&(lineup, at)| {
        let teams = teams(book, &cast, lineup, DEADLY_AT[at]);
        if teams.iter().any(|team| team.len() < LANES.len()) {
            return None;
        }
        let mut scenes = [(Deeds::default(), 0.0); 3];
        let usual = Tuning::default();
        let moment = Moment::new(book, &teams, DEADLY_AT[at]).ok()?;
        let deeds = &mut Default::default();
        moment.fight(&tuned(&usual), deeds, &mut scenes).ok()?;
        Some(scenes)
    });
    // By scene and minute: deaths, and the fights they came in.
    let mut sums = [[[0.0; 2]; 3]; 3];
    for (&(_, at), part) in all.iter().zip(&parts) {
        for (sum, (done, fights)) in sums.iter_mut().zip(part.iter().flatten()) {
            sum[at] = [sum[at][0] + done.deaths, sum[at][1] + fights];
        }
    }
    let known = sums
        .iter()
        .flatten()
        .all(|[died, fights]| *died > 0.0 && *fights > 0.0);
    known.then(|| sums.map(|scene| scene.map(|[died, fights]| died / fights)))
}
