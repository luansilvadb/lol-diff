//! Fights as they are kept: one a line, with the ten of the match and what each of them had then.
//! No names and no accounts.

use serde::Deserialize;

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Clash {
    /// Fights of one match are not independent of each other: everything is counted by match.
    #[serde(rename = "match")]
    pub game: u32,
    #[serde(default)]
    pub tier: String,
    pub minute: f64,
    /// A tower took part. It fights for one side, and nobody simulates it.
    #[serde(default)]
    pub tower: bool,
    pub players: Vec<Standing>,
}

/// One of the ten as they were when the fight began.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Standing {
    /// 0 or 1.
    pub team: usize,
    pub lane: String,
    pub champion: String,
    pub level: u8,
    #[serde(default)]
    pub items: Vec<u32>,
    #[serde(default)]
    pub keystone: u32,
    #[serde(default)]
    pub spells: Vec<u32>,
    /// Earned in the match so far.
    pub gold: f64,
    /// Distance to the place of the fight, guessed from where they were a minute before and after.
    pub far: f64,
    /// Killed, died, helped, or hurt somebody who died.
    #[serde(default)]
    pub fought: bool,
    /// Probably dead at the time.
    #[serde(default)]
    pub down: bool,
    /// Times they died in this fight.
    #[serde(default)]
    pub deaths: u32,
}

impl Clash {
    /// Deaths of each side.
    pub(super) fn deaths(&self) -> [u32; 2] {
        [0, 1].map(|side| {
            let side = self.players.iter().filter(|p| p.team == side);
            side.map(|p| p.deaths).sum()
        })
    }
}
