//! Real matches as they are kept: who played what, what they ended with and what they did. No
//! names and no accounts.

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct Played {
    pub minutes: f64,
    pub players: Vec<Player>,
}

/// Totals of the whole match. Fields nobody here reads are skipped, so files that say more than
/// this are read just the same.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Player {
    pub team: u32,
    /// As the client names it, which is often wrong: see `lanes`.
    #[serde(default)]
    pub lane: String,
    pub champion: String,
    pub level: u8,
    pub items: Vec<u32>,
    #[serde(default)]
    pub keystone: u32,
    pub spells: Vec<u32>,
    pub gold: f64,
    /// Deaths.
    pub d: f64,
    pub damage_to_champions: f64,
    /// From everything, minions and monsters included.
    pub damage_taken: f64,
    #[serde(default)]
    pub physical_to_champions: Option<f64>,
    #[serde(default)]
    pub magic_to_champions: Option<f64>,
    #[serde(default)]
    pub true_to_champions: Option<f64>,
}

impl Player {
    /// Physical, magic and true damage to champions, where the file tells them apart.
    pub(super) fn kinds(&self) -> Option<[f64; 3]> {
        Some([
            self.physical_to_champions?,
            self.magic_to_champions?,
            self.true_to_champions?,
        ])
    }
}
