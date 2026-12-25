//! Deaths by lane, minute and kind of fight, from files that tell every kill.

use fighters::Sheets;
use serde::Serialize;

use super::super::Played;
use super::fights::{fights, Fight};
use super::{place, seats, Seats};
use crate::book::Book;
use crate::known::LANES;
use crate::typical::{lane_name, Typical};

/// Minutes put together in one row.
pub const SPAN: f64 = 5.0;

/// A lane over `SPAN` minutes.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Told {
    pub lane: String,
    pub from: f64,
    /// Minutes of play it was seen for.
    pub played: f64,
    /// Deaths per minute in the lane, in encounters and in team fights.
    pub deaths: [f64; 3],
    /// Encounters and team fights it was in.
    pub fights: [f64; 2],
    /// People on a side of the team fights it was in.
    pub size: Option<f64>,
    /// Shares of the encounters it was in: one against one, alone against more, two or more
    /// against one, and two against two.
    pub met: Option<[f64; 4]>,
    /// Share of all its deaths that came one against one.
    pub duels: Option<f64>,
}

#[derive(Clone, Default)]
struct Sum {
    played: f64,
    deaths: [f64; 3],
    duels: f64,
    /// Sum and count over team fights.
    size: [f64; 2],
    met: [f64; 4],
}

fn share(part: f64, whole: f64) -> Option<f64> {
    (whole > 0.0).then(|| part / whole)
}

/// `scene` by its place in `Scene::ALL`.
fn count(sums: &mut [Sum; 5], fight: &Fight, seats: &Seats, scene: usize) {
    for &who in &fight.people {
        let sum = &mut sums[place(seats.lanes[who])];
        let side = seats.side[who];
        let (mine, theirs) = (fight.sizes[side], fight.sizes[1 - side]);
        if scene == 2 {
            sum.size[0] += fight.size();
            sum.size[1] += 1.0;
        } else if scene == 1 {
            let kind = match (mine, theirs) {
                (1, 1) => 0,
                (1, _) => 1,
                (_, 1) => 2,
                _ => 3,
            };
            sum.met[kind] += 1.0;
        }
    }
}

/// Empty when no file tells its kills one by one.
pub fn by_kill(sheets: &Sheets, typical: &Typical, all: &[Played]) -> Vec<Told> {
    let book = Book::new(sheets, typical);
    let mut sums: Vec<[Sum; 5]> = Vec::new();
    for played in all.iter().filter(|played| !played.kills.is_empty()) {
        let Some(seats) = seats(&book, played) else {
            continue;
        };
        let rows = (played.minutes / SPAN).ceil().max(1.0) as usize;
        if sums.len() < rows {
            sums.resize(rows, Default::default());
        }
        for (row, sum) in sums.iter_mut().enumerate().take(rows) {
            let here = (played.minutes - row as f64 * SPAN).clamp(0.0, SPAN);
            // Two players of each lane.
            sum.iter_mut().for_each(|sum| sum.played += 2.0 * here);
        }
        let row = |minute: f64| ((minute / SPAN).max(0.0) as usize).min(rows - 1);
        for fight in fights(&played.kills, &seats) {
            let scene = fight.scene(&seats.lanes).index();
            count(&mut sums[row(fight.last)], &fight, &seats, scene);
            for &(minute, victim) in &fight.deaths {
                let sum = &mut sums[row(minute)][place(seats.lanes[victim])];
                sum.deaths[scene] += 1.0;
                sum.duels += f64::from(u8::from(fight.sizes == [1, 1]));
            }
        }
    }
    let told = |at: usize, row: usize, sum: &Sum| {
        let met: f64 = sum.met.iter().sum();
        Told {
            lane: lane_name(LANES[at]).to_string(),
            from: row as f64 * SPAN,
            played: sum.played,
            deaths: sum.deaths.map(|deaths| deaths / sum.played.max(1e-9)),
            fights: [met, sum.size[1]],
            size: share(sum.size[0], sum.size[1]),
            met: (met > 0.0).then(|| sum.met.map(|kind| kind / met)),
            duels: share(sum.duels, sum.deaths.iter().sum()),
        }
    };
    let rows = || sums.iter().enumerate();
    let lane = |at: usize| rows().map(move |(row, sums)| told(at, row, &sums[at]));
    (0..LANES.len()).flat_map(lane).collect()
}
