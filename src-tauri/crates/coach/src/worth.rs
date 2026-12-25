//! What gold put in each stat is worth to a champion, against whoever usually plays. It is the
//! first thing to look at when a build comes out strange: a stat worth too much or too little to
//! someone is a fault of a sheet or of the simulator. For development.

use advisor::{scene_weights, Situation};
use fighters::Sheets;
use serde::Serialize;

use crate::advise::question;
use crate::book::Book;
use crate::known::{Match, Seat};
use crate::lineup::LINEUPS;
use crate::parallel;
use crate::signals::{stats, total};
use crate::typical::Typical;

/// Lanes are still fought, and teams already meet.
const MINUTE: f64 = 14.0;

/// Seconds that 1000 gold of a stat gives.
#[derive(Clone, Debug, Serialize)]
pub struct StatWorth {
    pub stat: String,
    /// In one lane trade, one encounter and one team fight.
    pub scenes: [f64; 3],
    /// In a minute of the match, each scene coming up as often as it does.
    pub total: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Worth {
    pub champion: String,
    pub lane: String,
    /// How often each scene comes up in a minute.
    pub often: [f64; 3],
    pub stats: Vec<StatWorth>,
}

/// One for each seat with a champion some sheet describes.
pub fn worth(sheets: &Sheets, typical: &Typical, seats: &[Seat], threads: usize) -> Vec<Worth> {
    let book = Book::new(sheets, typical);
    let one = |seat: &Seat| {
        let known = Match {
            me: seat.clone(),
            minute: MINUTE,
            ..Match::default()
        };
        let asked = question(&book, &known, combat::simulate, LINEUPS)?;
        let lane = asked.judge.me.lane;
        // Told from the start of the match, when no towers down is what is usual.
        let often = scene_weights(lane, 0.0, &Situation::default(), MINUTE);
        let gains = stats(&asked.judge, often, MINUTE);
        Some(Worth {
            champion: asked.judge.me.champion.clone(),
            lane: crate::typical::lane_name(lane).to_string(),
            often,
            stats: gains
                .iter()
                .map(|(stat, scenes)| StatWorth {
                    stat: format!("{stat:?}"),
                    scenes: *scenes,
                    total: total(scenes, often),
                })
                .collect(),
        })
    };
    let all = parallel::map(threads, seats, one);
    all.into_iter().flatten().collect()
}
