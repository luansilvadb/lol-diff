//! Matches as they are kept: one player a line, the ten of a match one after the other, the first
//! five on one side. No names and no accounts.

use serde::Deserialize;

/// A player at one of the minutes that were kept.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(from = "(f64, f64, f64, u8, [u32; 3], Vec<u32>)")]
pub struct Seen {
    pub minute: f64,
    /// Earned so far.
    pub gold: f64,
    pub minions: f64,
    pub level: u8,
    /// Kills, deaths and assists.
    pub score: [u32; 3],
    pub items: Vec<u32>,
}

impl From<(f64, f64, f64, u8, [u32; 3], Vec<u32>)> for Seen {
    fn from(one: (f64, f64, f64, u8, [u32; 3], Vec<u32>)) -> Seen {
        let (minute, gold, minions, level, score, items) = one;
        Seen {
            minute,
            gold,
            minions,
            level,
            score,
            items,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Played {
    #[serde(default)]
    pub tier: String,
    pub champion: String,
    /// As `gamedata::ROLES` names it.
    pub lane: String,
    /// Length of the match.
    pub minutes: f64,
    pub win: bool,
    /// Earned in the whole match.
    pub gold: f64,
    pub at: Vec<Seen>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Game {
    pub players: Vec<Played>,
}

pub const TEAM: usize = 5;

impl Game {
    /// Whether these ten lines are one match: five and five, one side won, and everyone of a side
    /// in a lane of their own.
    pub fn whole(&self) -> bool {
        let sides: Vec<&[Played]> = self.players.chunks(TEAM).collect();
        let [one, other] = sides.as_slice() else {
            return false;
        };
        let apart = |side: &[Played]| {
            let mut lanes: Vec<&str> = side.iter().map(|one| one.lane.as_str()).collect();
            lanes.sort_unstable();
            lanes.dedup();
            lanes.len() == TEAM
        };
        let won = |side: &[Played], won: bool| side.iter().all(|one| one.win == won);
        apart(one)
            && apart(other)
            && (won(one, true) && won(other, false) || won(one, false) && won(other, true))
    }

    /// What two copies of a match have in common, and two matches never do.
    pub fn key(&self) -> Vec<(&str, u32)> {
        let one = |one: &'_ Played| one.gold as u32;
        let all = self.players.iter();
        all.map(|player| (player.champion.as_str(), one(player)))
            .collect()
    }
}
