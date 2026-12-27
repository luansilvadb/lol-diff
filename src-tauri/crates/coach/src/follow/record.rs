//! The purchases of real matches as they are kept, one a line: who the ten were at that second, which
//! finished item came next, and what became of the match. No names and no accounts.

use advisor::Lane;
use serde::Deserialize;

pub const TEAM: usize = 5;

/// One of the ten at the second of a decision.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(from = "(String, String, f64, u8, Vec<u32>)")]
pub struct Someone {
    pub champion: String,
    /// As `gamedata::ROLES` names it.
    pub lane: String,
    /// Earned so far.
    pub gold: f64,
    pub level: u8,
    pub items: Vec<u32>,
}

impl From<(String, String, f64, u8, Vec<u32>)> for Someone {
    fn from(one: (String, String, f64, u8, Vec<u32>)) -> Someone {
        let (champion, lane, gold, level, items) = one;
        Someone {
            champion,
            lane,
            gold,
            level,
            items,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Decision {
    /// The match, as a number in base 16.
    #[serde(rename = "k")]
    pub game: String,
    #[serde(rename = "v")]
    pub patch: String,
    pub tier: String,
    /// My place among `people`: the first five are one side, from top to support.
    pub me: usize,
    /// Which finished item of the match comes next, from 1.
    pub slot: usize,
    /// The second it was decided at, and the one the item was finished at.
    pub at: f64,
    pub done: f64,
    pub people: Vec<Someone>,
    pub runes: Vec<u32>,
    pub spells: Vec<u32>,
    /// The keys ranked up over the whole match, 1 to 4.
    pub skill: String,
    pub pick: u32,
    pub win: u8,
    /// Gold over the lane opponent at the decision, when done and 8 minutes later. None where the
    /// match was over by then.
    pub lead: [Option<f64>; 3],
    /// Kills, deaths and assists before the decision, until done, and in the 8 minutes after.
    pub before: [u32; 3],
    pub until: [u32; 3],
    pub after: [u32; 3],
}

impl Decision {
    /// Whether the ten are there, and something was bought.
    pub fn whole(&self) -> bool {
        let seated = self.people.iter().all(|one| one.lane().is_some());
        self.people.len() == 2 * TEAM && self.me < 2 * TEAM && self.pick > 0 && seated
    }

    pub fn won(&self) -> bool {
        self.win == 1
    }

    /// A number for the match, the same in every file.
    pub fn key(&self) -> u64 {
        u64::from_str_radix(&self.game, 16).unwrap_or_default()
    }

    pub fn minute(&self) -> f64 {
        self.at / 60.0
    }

    pub fn mine(&self) -> &Someone {
        &self.people[self.me]
    }

    pub fn lane(&self) -> Lane {
        self.mine().lane().unwrap_or_default()
    }

    /// My side, and the other one.
    pub fn sides(&self) -> [&[Someone]; 2] {
        let (one, two) = self.people.split_at(TEAM);
        if self.me < TEAM {
            [one, two]
        } else {
            [two, one]
        }
    }

    /// Gold of my team over the other.
    pub fn team_lead(&self) -> f64 {
        let [mine, theirs] = self
            .sides()
            .map(|side| side.iter().map(|one| one.gold).sum::<f64>());
        mine - theirs
    }
}

impl Someone {
    pub fn lane(&self) -> Option<Lane> {
        Lane::from_role(&self.lane)
    }
}
