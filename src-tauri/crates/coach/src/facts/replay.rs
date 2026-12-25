//! A real match put on the field again: the same ten, with what they had, at a few minutes.

use combat::Tuning;
use fighters::Sheets;

use super::deeds::{by_kind, tuned, Deeds, Ring};
use super::moment::Moment;
use super::people::{actor, seated};
use super::shares::{errors, even, real, simulated, Shares};
use super::{Played, Player};
use crate::book::Book;
use crate::future::Actor;
use crate::known::LANES;
use crate::parallel;
use crate::typical::Typical;

/// The minutes looked at, as parts of the match: the middle of each third of it.
const MOMENTS: [f64; 3] = [1.0 / 6.0, 3.0 / 6.0, 5.0 / 6.0];
/// A shorter match was given up before anything happened.
const SHORTEST: f64 = 12.0;
/// Range up to which someone fights in front.
const FRONT: f64 = 325.0;

/// By side and place in the team, what each did a minute; and by kind of fight, what was done in
/// how many of them.
type Fought = ([[Deeds; 5]; 2], [(Deeds, f64); 3]);

/// A match ready to be fought as often as needed: only the knobs of the model change.
pub struct Replay {
    moments: Vec<Moment>,
    pub(super) champions: [String; 10],
    pub(super) front: [bool; 10],
    pub(super) real: Shares,
    /// Damage to champions by kind, as shares of each player's own.
    pub(super) kinds: Option<[[f64; 3]; 10]>,
    /// Deaths of each team, and the share of the damage it took that no champion dealt.
    pub(super) deaths: [f64; 2],
    pub(super) elsewhere: [f64; 2],
    /// Deaths and damage to champions of each player, a minute.
    pub(super) each_minute: [[f64; 2]; 10],
}

fn sum(team: &[&Player], figure: fn(&Player) -> f64) -> f64 {
    team.iter().map(|player| figure(player)).sum()
}

fn shared(kinds: [f64; 3]) -> [f64; 3] {
    let total: f64 = kinds.iter().sum();
    kinds.map(|kind| kind / total.max(1.0))
}

impl Replay {
    fn new(book: &Book, played: &Played) -> Result<Replay, String> {
        if played.minutes.is_nan() || played.minutes < SHORTEST {
            return Err("too short".to_string());
        }
        let mut teams: Vec<u32> = played.players.iter().map(|p| p.team).collect();
        teams.sort_unstable();
        teams.dedup();
        let [one, two] = teams[..] else {
            return Err("not two teams".to_string());
        };
        let sides = [seated(book, played, one)?, seated(book, played, two)?];
        let moments = MOMENTS.iter().map(|part| {
            let minute = part * played.minutes;
            let team = |side: &[&Player; 5]| -> Vec<Actor> {
                let seats = side.iter().zip(LANES);
                seats
                    .map(|(p, lane)| actor(book, played, p, lane, minute))
                    .collect()
            };
            Moment::new(book, &[team(&sides[0]), team(&sides[1])], minute)
        });
        let moments = moments.collect::<Result<Vec<Moment>, String>>()?;
        let players: [&Player; 10] = std::array::from_fn(|seat| sides[seat / 5][seat % 5]);
        let kinds: Vec<[f64; 3]> = players.iter().filter_map(|p| p.kinds()).collect();
        let from_champions =
            [1, 0].map(|other: usize| sum(&sides[other], |p| p.damage_to_champions));
        let replay = Replay {
            moments,
            champions: players.map(|p| p.champion.clone()),
            front: players.map(|p| {
                let range = book
                    .champion(&p.champion)
                    .and_then(|c| c.stats.get("attackrange"));
                range.is_some_and(|range| *range <= FRONT)
            }),
            real: real(&players),
            each_minute: players.map(|p| [p.d, p.damage_to_champions].map(|v| v / played.minutes)),
            kinds: kinds
                .try_into()
                .ok()
                .map(|all: [[f64; 3]; 10]| all.map(shared)),
            deaths: [0, 1].map(|side: usize| sum(&sides[side], |p| p.d)),
            elsewhere: [0, 1].map(|side: usize| {
                let taken = sum(&sides[side], |p| p.damage_taken);
                1.0 - from_champions[side] / taken.max(1.0)
            }),
        };
        match replay.fight(&tuned(&Tuning::default())) {
            Some(_) => Ok(replay),
            None => Err("the simulator refused a fight".to_string()),
        }
    }

    /// What everyone did each minute, each moment counting the same, and what was done in lane
    /// trades, encounters and team fights with how many of them there were.
    pub(super) fn fight(&self, ring: &Ring) -> Option<Fought> {
        let mut deeds = [[Deeds::default(); 5]; 2];
        let mut scenes = [(Deeds::default(), 0.0); 3];
        for moment in &self.moments {
            moment.fight(ring, &mut deeds, &mut scenes).ok()?;
        }
        let mut mean = [[Deeds::default(); 5]; 2];
        for (mean, sum) in mean.iter_mut().flatten().zip(deeds.iter().flatten()) {
            mean.add(sum, 1.0 / MOMENTS.len() as f64);
        }
        Some((mean, scenes))
    }

    /// Everyone's shares with these knobs.
    pub fn shares(&self, tuning: &Tuning) -> Option<Shares> {
        self.fight(&tuned(tuning))
            .map(|(deeds, _)| simulated(&deeds))
    }

    /// Damage by kind with the model as it is, as shares of each player's own.
    pub(super) fn simulated_kinds(&self) -> Option<[[f64; 3]; 10]> {
        let (deeds, _) = self.fight(&by_kind)?;
        Some(std::array::from_fn(|seat| {
            shared(deeds[seat / 5][seat % 5].kinds)
        }))
    }

    /// How far these shares are from the real ones, against how far guessing the same for
    /// everyone is on average (`even_errors`): 1 is as bad as that, 0 is exact. The measures count
    /// the same.
    pub fn loss(&self, shares: &Shares, even_errors: &[f64; 3]) -> f64 {
        let errors = errors(shares, &self.real).into_iter().zip(even_errors);
        let against: Vec<f64> = errors
            .filter_map(|(error, even)| Some(error? / even.max(1e-9)))
            .collect();
        against.iter().sum::<f64>() / against.len().max(1) as f64
    }
}

/// The error of guessing the same for everyone, by measure, over all these matches.
pub fn even_errors(replays: &[Replay]) -> [f64; 3] {
    let guess: Shares = std::array::from_fn(|measure| [Some(even(measure)); 10]);
    let all: Vec<[Option<f64>; 3]> = replays.iter().map(|r| errors(&guess, &r.real)).collect();
    std::array::from_fn(|measure| {
        let known: Vec<f64> = all.iter().filter_map(|errors| errors[measure]).collect();
        known.iter().sum::<f64>() / known.len().max(1) as f64
    })
}

/// Every match that can be fought again, and why each of the others cannot.
pub fn replays(
    sheets: &Sheets,
    typical: &Typical,
    all: &[Played],
    threads: usize,
) -> (Vec<Replay>, Vec<String>) {
    let book = Book::new(sheets, typical);
    let made = parallel::map(threads, all, |played| Replay::new(&book, played));
    let (mut good, mut bad) = (Vec::new(), Vec::new());
    for one in made {
        match one {
            Ok(replay) => good.push(replay),
            Err(why) => bad.push(why),
        }
    }
    (good, bad)
}
