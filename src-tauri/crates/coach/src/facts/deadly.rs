//! How deadly each kind of fight is between the usual ten, by the simulator as it is today.
//!
//! `advisor` makes fights of the deaths counted in real matches with it. It is worked out again
//! with every table, so that a change of the simulator cannot leave it behind; `coach facts` prints
//! it next to the same figure of matches really played.

// The app runs this one, with every table it makes.
#![deny(clippy::indexing_slicing)]

use advisor::economy::income::gold_at;
use advisor::{Deadly, Scene, DEADLY_AT};
use combat::Tuning;
use fighters::Sheets;

use super::deeds::{tuned, Deeds};
use super::moment::Moment;
use crate::book::Book;
use crate::future::Actor;
use crate::judge::{How, Refusal};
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
            let drawn = draws(cast, side * LANES.len() + at, LINEUPS);
            let name = drawn.get(lineup).copied().flatten()?;
            let turn = at + lineup / 2 * (1 + side);
            let lead = team + APART.iter().cycle().nth(turn)?;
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
    deadly_by(sheets, typical, threads, &How::default())
}

/// `deadly`, telling `how` of the fights that are refused.
pub(crate) fn deadly_by(
    sheets: &Sheets,
    typical: &Typical,
    threads: usize,
    how: &How,
) -> Option<Deadly> {
    let book = &Book::new(sheets, typical);
    let cast = LANES.map(|lane| everyone(sheets, lane));
    let all: Vec<(usize, f64)> = (0..LINEUPS)
        .flat_map(|lineup| DEADLY_AT.map(|minute| (lineup, minute)))
        .collect();
    let parts = parallel::map(threads, &all, |&(lineup, minute)| {
        let teams = teams(book, &cast, lineup, minute);
        if how.stop.pulled() || teams.iter().any(|team| team.len() < LANES.len()) {
            return None;
        }
        let mut scenes = [(Deeds::default(), 0.0); 3];
        let usual = Tuning::default();
        let deeds = &mut Default::default();
        let fought = Moment::new(book, &teams, minute).and_then(|moment| {
            let done = moment.fight(&tuned(&usual), deeds, &mut scenes);
            done.map_err(|why| why.to_string())
        });
        if let Err(why) = fought {
            let [mine, theirs] =
                teams.map(|team| team.into_iter().map(|one| one.champion).collect());
            how.refused.tell(|| Refusal { mine, theirs, why });
            return None;
        }
        Some(scenes)
    });
    // Deaths over the fights they came in.
    let chance = |scene: Scene, minute: f64| {
        let there = all.iter().zip(&parts).filter(|((_, at), _)| *at == minute);
        let mut sums = (0.0, 0.0);
        for (done, fights) in there.flat_map(|(_, part)| part).map(|part| scene.of(part)) {
            sums = (sums.0 + done.deaths, sums.1 + fights);
        }
        let (died, fights) = sums;
        (died > 0.0 && fights > 0.0).then(|| died / fights)
    };
    let all = Scene::ALL.map(|scene| DEADLY_AT.map(|minute| chance(scene, minute)));
    let known = all.iter().flatten().all(Option::is_some);
    known.then(|| all.map(|scene| scene.map(Option::unwrap_or_default)))
}
