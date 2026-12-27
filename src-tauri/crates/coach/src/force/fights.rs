//! What comes of the fights one seat of a match gets into at a moment.

use combat::{simulate, Contribution, Fighter, SimError};

use super::draws::Teams;
use super::field::{Field, MINUTES};
use crate::facts::{margins, own, Own};

/// What of a fight is counted. The first is what is kept; the others tell whether it is a poor one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Measure {
    /// Fights won, in 100: those that cost the other side more.
    Won,
    /// By how much, in the seconds of `combat`.
    Worth,
    /// Survivors over theirs, in 100 fights. A kill between players of usual gold is always worth
    /// the same, so this is also the gold of a fight.
    Left,
    /// Fights won, of one kind only: they tell where the engine goes wrong.
    WonInLane,
    WonInEncounters,
    WonInTeamFights,
}

impl Measure {
    pub const ALL: [Measure; 6] = [
        Measure::Won,
        Measure::Worth,
        Measure::Left,
        Measure::WonInLane,
        Measure::WonInEncounters,
        Measure::WonInTeamFights,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Measure::Won => "won",
            Measure::Worth => "worth",
            Measure::Left => "left",
            Measure::WonInLane => "won in lane",
            Measure::WonInEncounters => "won in encounters",
            Measure::WonInTeamFights => "won in team fights",
        }
    }
}

/// Part of the minute under which a fight is not simulated: lane trades never quite end.
const RARE: f64 = 0.005;

/// By `Measure`.
pub(super) type Came = [f64; Measure::ALL.len()];

/// What a fight came to: whether it was won, in 100, by how much, and survivors over theirs.
type Ended = [f64; 3];

/// Closer than this is even: two alike are never told apart by the last digit of a sum.
const EVEN: f64 = 1e-6;

fn came(margin: f64, mine: &[Contribution], theirs: &[Contribution]) -> Ended {
    let deaths = |side: &[Contribution]| side.iter().map(|one| one.deaths).sum::<f64>();
    let won = match margin {
        _ if margin.abs() < EVEN => 50.0,
        _ if margin > 0.0 => 100.0,
        _ => 0.0,
    };
    [won, margin, 100.0 * (deaths(theirs) - deaths(mine))]
}

/// Who is looked at: the side and the place in it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Seat {
    pub side: usize,
    pub lane: usize,
}

struct There<'a> {
    field: &'a Field,
    teams: &'a Teams,
    moment: usize,
}

impl There<'_> {
    fn one(&self, side: usize, lane: usize, alone: bool) -> &Fighter {
        self.field.lanes[lane][self.teams[side][lane]].at(self.moment, alone)
    }

    fn team(&self, side: usize, places: &[usize]) -> Vec<Fighter> {
        let alone = places.len() == 1;
        let there = places.iter().map(|&lane| self.one(side, lane, alone));
        there.cloned().collect()
    }

    fn fought(&self, side: usize, fight: &Own) -> Result<Ended, SimError> {
        let mine = self.team(side, &fight.mine);
        let theirs = self.team(1 - side, &fight.theirs);
        // For `combat` the second side is always the one that finds the first.
        if fight.finds {
            let done = simulate(fight.scene, &theirs, &mine)?;
            return Ok(came(-done.margin, &done.theirs, &done.mine));
        }
        let done = simulate(fight.scene, &mine, &theirs)?;
        Ok(came(done.margin, &done.mine, &done.theirs))
    }
}

/// Figures of fights, each as often as it comes up.
#[derive(Clone, Copy, Default)]
struct Sum {
    all: Ended,
    often: f64,
}

impl Sum {
    fn add(&mut self, ended: Ended, often: f64) {
        for (sum, one) in self.all.iter_mut().zip(ended) {
            *sum += often * one;
        }
        self.often += often;
    }

    /// Nothing, where there was no fight.
    fn mean(&self) -> Ended {
        self.all.map(|sum| sum / self.often.max(f64::MIN_POSITIVE))
    }
}

/// The mean over the fights of the seat and how many they were.
pub(super) fn fought(
    field: &Field,
    teams: &Teams,
    seat: Seat,
    moment: usize,
) -> Result<(Came, u32), String> {
    let there = There {
        field,
        teams,
        moment,
    };
    let Seat { side, lane } = seat;
    let enemies = (0..5).map(|lane| there.one(1 - side, lane, true).clone());
    let enemies: Vec<Fighter> = enemies.collect();
    let margins = margins(there.one(side, lane, true), &enemies)?;
    let fights = own(lane, &margins, &[], MINUTES[moment], field.usual.clone());
    let often: f64 = fights.iter().map(|fight| fight.often).sum();
    let (mut whole, mut kinds, mut many) = (Sum::default(), [Sum::default(); 3], 0);
    for fight in fights.iter().filter(|fight| fight.often > RARE * often) {
        let ended = there.fought(side, fight).map_err(|why| why.to_string())?;
        whole.add(ended, fight.often);
        kinds[fight.scene as usize].add(ended, fight.often);
        many += 1;
    }
    let ([won, worth, left], [lane, encounters, teams]) =
        (whole.mean(), kinds.map(|kind| kind.mean()[0]));
    Ok(([won, worth, left, lane, encounters, teams], many))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fight_is_won_by_whom_it_costs_less() {
        let fell = |deaths| Contribution {
            deaths,
            ..Contribution::default()
        };
        assert_eq!(came(3.0, &[fell(0.25)], &[fell(0.5)]), [100.0, 3.0, 25.0]);
        assert_eq!(came(-3.0, &[fell(0.5)], &[fell(0.25)]), [0.0, -3.0, -25.0]);
        assert_eq!(came(1e-9, &[fell(0.5)], &[fell(0.5)])[0], 50.0);
    }
}
