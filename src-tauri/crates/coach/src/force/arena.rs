//! Where everyone who plays a lane is tried in the same seats of the same matches.

use fighters::Sheets;

use super::draws::{drawn, Teams};
use super::field::{Field, MINUTES};
use super::fights::{fought, Came, Measure, Seat};
use super::tally::Tally;
use crate::book::Book;
use crate::parallel;
use crate::typical::Typical;

pub(super) const MOMENTS: usize = MINUTES.len();
/// Ten of a match are all different, and one may be played in every lane.
const FEWEST: usize = 10;

pub struct Arena {
    patch: String,
    field: Field,
    threads: usize,
}

/// A champion in a seat of a match.
#[derive(Clone, Copy)]
pub(super) struct Tried {
    pub game: u32,
    /// Who holds the seat across, by place among those of the lane.
    pub against: usize,
    /// Over the mean of all who were tried in that seat.
    pub over: [Came; MOMENTS],
    pub fights: u32,
}

/// Takes from everyone what they all have on average: the usual pick.
fn over_usual(all: &mut [Tried]) {
    for moment in 0..MOMENTS {
        for measure in 0..Measure::ALL.len() {
            let sum: f64 = all.iter().map(|one| one.over[moment][measure]).sum();
            let usual = sum / all.len().max(1) as f64;
            for one in all.iter_mut() {
                one.over[moment][measure] -= usual;
            }
        }
    }
}

impl Arena {
    /// Everybody the table has a build for, in the lanes it has one for.
    pub fn new(sheets: &Sheets, typical: &Typical, threads: usize) -> Result<Arena, String> {
        let field = Field::new(&Book::new(sheets, typical), threads);
        if field.lanes.iter().any(|pool| pool.len() < FEWEST) {
            return Err("a lane that too few champions of the table play".to_string());
        }
        Ok(Arena {
            patch: typical.patch.clone(),
            field,
            threads,
        })
    }

    pub fn drawn(&self, matches: usize, seed: u64) -> Vec<Teams> {
        let pools = self.field.lanes.each_ref();
        let names = pools.map(|pool| pool.iter().map(|one| one.champion.as_str()).collect());
        drawn(&names, matches, seed)
    }

    fn try_all(&self, game: u32, teams: &Teams, seat: Seat) -> Result<Vec<Tried>, String> {
        let mut all = Vec::new();
        for (at, one) in self.field.lanes[seat.lane].iter().enumerate() {
            let mut teams = *teams;
            teams[seat.side][seat.lane] = at;
            let mut tried = Tried {
                game,
                against: teams[1 - seat.side][seat.lane],
                over: Default::default(),
                fights: 0,
            };
            for (moment, over) in tried.over.iter_mut().enumerate() {
                let done = fought(&self.field, &teams, seat, moment);
                let (came, fights) = done.map_err(|why| format!("{}: {why}", one.champion))?;
                *over = came;
                tried.fights += fights;
            }
            all.push(tried);
        }
        over_usual(&mut all);
        Ok(all)
    }

    /// Fights them all. `Err` tells whose fight the simulator would not run: a fault in a sheet.
    pub fn count(&self, matches: &[Teams]) -> Result<Tally, String> {
        let seats = (0..matches.len()).flat_map(|game| (0..10).map(move |at| (game, at)));
        let seats: Vec<(usize, Seat)> = seats
            .map(|(game, at)| {
                let (side, lane) = (at / 5, at % 5);
                (game, Seat { side, lane })
            })
            .collect();
        let done = parallel::map(self.threads, &seats, |&(game, seat)| {
            self.try_all(game as u32, &matches[game], seat)
        });
        let mut lanes = self.field.lanes.each_ref().map(|pool| {
            let all = pool.iter().map(|one| (one.champion.clone(), Vec::new()));
            all.collect::<Vec<(String, Vec<Tried>)>>()
        });
        for ((_, seat), all) in seats.iter().zip(done) {
            for ((_, tried), one) in lanes[seat.lane].iter_mut().zip(all?) {
                tried.push(one);
            }
        }
        Ok(Tally {
            patch: self.patch.clone(),
            lanes,
        })
    }
}
