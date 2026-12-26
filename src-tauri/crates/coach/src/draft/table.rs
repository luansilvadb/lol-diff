//! What every pair of picks comes to, worked out once for each patch: the answer to any draft is
//! read off it at once.

use advisor::Lane;
use serde::{Deserialize, Serialize};

use crate::typical::lane_name;

/// Seconds of fighting a minute by scene (`advisor::Scene::index`): lane, encounters, team fights.
pub type Scenes = [f64; 3];

/// A champion in a lane it is played in.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pick {
    pub champion: String,
    pub lane: String,
    /// Percent of the games of the lane it was played in.
    pub rate: f64,
}

impl Pick {
    pub fn lane(&self) -> Lane {
        Lane::from_role(&self.lane).unwrap_or_default()
    }
}

/// Hundredths of a second, three scenes for each of the other picks. Whole numbers take a third of
/// the room, and no fight is known any better.
type Row = Vec<i32>;

const HUNDREDTHS: f64 = 100.0;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DraftTable {
    /// The patch of the sheets it was worked out from.
    pub patch: String,
    pub picks: Vec<Pick>,
    /// Each pick among the people usual in every lane, and then in the fights it shares with each
    /// other one, as an enemy and as an ally: by me, in the order of `picks`.
    base: Vec<[i32; 3]>,
    against: Vec<Row>,
    beside: Vec<Row>,
}

fn rounded(seconds: Scenes) -> [i32; 3] {
    seconds.map(|one| (one * HUNDREDTHS).round() as i32)
}

fn exact(hundredths: &[i32]) -> Scenes {
    let mut out = Scenes::default();
    for (out, one) in out.iter_mut().zip(hundredths) {
        *out = f64::from(*one) / HUNDREDTHS;
    }
    out
}

/// An empty table for so many picks.
impl DraftTable {
    pub(super) fn of(patch: String, picks: Vec<Pick>) -> DraftTable {
        let count = picks.len();
        DraftTable {
            patch,
            picks,
            base: vec![[0; 3]; count],
            against: vec![vec![0; 3 * count]; count],
            beside: vec![vec![0; 3 * count]; count],
        }
    }

    pub(super) fn set_base(&mut self, me: usize, seconds: Scenes) {
        self.base[me] = rounded(seconds);
    }

    pub(super) fn set(&mut self, ally: bool, me: usize, other: usize, seconds: Scenes) {
        let rows = if ally {
            &mut self.beside
        } else {
            &mut self.against
        };
        rows[me][3 * other..3 * other + 3].copy_from_slice(&rounded(seconds));
    }

    pub(super) fn base(&self, me: usize) -> Scenes {
        self.base
            .get(me)
            .map_or(Scenes::default(), |row| exact(row))
    }

    /// Seconds of the fights `me` has with the other in them. A table cut short tells nothing.
    pub(super) fn with(&self, ally: bool, me: usize, other: usize) -> Scenes {
        let rows = if ally { &self.beside } else { &self.against };
        let row = rows
            .get(me)
            .and_then(|row| row.get(3 * other..3 * other + 3));
        row.map_or(Scenes::default(), exact)
    }

    /// Whether every pick has all its numbers.
    pub fn is_whole(&self) -> bool {
        let count = self.picks.len();
        let whole =
            |rows: &[Row]| rows.len() == count && rows.iter().all(|row| row.len() == 3 * count);
        self.base.len() == count && whole(&self.against) && whole(&self.beside)
    }

    pub(super) fn find(&self, champion: &str, lane: Lane) -> Option<usize> {
        let same = |pick: &Pick| {
            pick.lane == lane_name(lane) && pick.champion.eq_ignore_ascii_case(champion)
        };
        self.picks.iter().position(same)
    }

    /// The lane a champion is played in most, by the games counted here.
    pub fn main_lane(&self, champion: &str) -> Option<Lane> {
        let same = |pick: &&Pick| pick.champion.eq_ignore_ascii_case(champion);
        let most = |a: &&Pick, b: &&Pick| a.rate.total_cmp(&b.rate);
        self.picks.iter().filter(same).max_by(most).map(Pick::lane)
    }

    /// Where the champion is; for a lane it is never seen in, where it is played most.
    pub(crate) fn nearest(&self, champion: &str, lane: Lane) -> Option<usize> {
        let elsewhere = || self.find(champion, self.main_lane(champion)?);
        self.find(champion, lane).or_else(elsewhere)
    }

    /// The picks of a lane, by place in `picks`.
    pub(super) fn of_lane(&self, lane: Lane) -> impl Iterator<Item = (usize, &Pick)> {
        let all = self.picks.iter().enumerate();
        all.filter(move |(_, pick)| pick.lane == lane_name(lane))
    }
}
