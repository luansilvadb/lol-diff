//! Tables of strength written by hand, where only what a test is about changes anything.

use coach::draft::{Counted, Draft, Measured, Own, Pair, Pairs, Strength, Taken};
use coach::Lane;
use gamedata::{DamageType, ROLES};

const LANES: [Lane; 5] = [
    Lane::Top,
    Lane::Jungle,
    Lane::Middle,
    Lane::Bottom,
    Lane::Support,
];

fn sure(worth: f64) -> Measured {
    Measured { worth, margin: 0.1 }
}

/// Two of each lane, `TOP1` and `TOP2` and so on, worth as much as the usual pick, and whoever a test
/// adds. 100 gold in a lane go with one win in 100 more, everywhere.
pub struct Hand {
    pub table: Strength,
}

impl Hand {
    pub fn new() -> Hand {
        let mut table = Strength {
            patches: vec![("16.1".to_string(), 1000)],
            half_life: 12.0,
            ..Strength::default()
        };
        for lane in &mut table.lanes {
            lane.lead = sure(1.0);
        }
        let mut out = Hand { table };
        for (lane, role) in LANES.into_iter().zip(ROLES) {
            for name in ["1", "2"] {
                out = out.with(&format!("{role}{name}"), lane, 0.0, 0.0);
            }
        }
        out
    }

    /// Another champion, by its wins in 100 and its gold over the usual pick.
    pub fn with(mut self, champion: &str, lane: Lane, wins: f64, gold: f64) -> Hand {
        let own = Own {
            matches: 500,
            wins: sure(wins),
            gold: sure(gold),
        };
        let lane = &mut self.table.lanes[lane as usize];
        lane.champions.insert(champion.to_string(), own);
        self
    }

    /// The gold left over for `me` against another, and half the width of what it may be.
    pub fn against(mut self, me: &str, other: &str, lane: Lane, gold: Measured) -> Hand {
        let pairs = self.table.lanes[lane as usize].pairs.get_or_insert(Pairs {
            worth: Some(sure(1.0)),
            ..Pairs::default()
        });
        let turned = me > other;
        let (first, second) = if turned { (other, me) } else { (me, other) };
        let worth = if turned { -gold.worth } else { gold.worth };
        let pair = Pair {
            matches: 100,
            gold: Measured { worth, ..gold },
        };
        let met = pairs.met.entry(first.to_string()).or_default();
        met.insert(second.to_string(), pair);
        self
    }

    /// Wins in 100 a team is short of for dealing only this.
    pub fn one_type(mut self, damage: DamageType, wins: f64) -> Hand {
        let counted = Counted {
            matches: 1000,
            wins: sure(wins),
        };
        match damage {
            DamageType::Ad => self.table.physical = counted,
            DamageType::Ap => self.table.magic = counted,
        }
        self
    }
}

pub fn proven(gold: f64) -> Measured {
    Measured {
        worth: gold,
        margin: 50.0,
    }
}

/// Whoever has "Mage" in the name deals magic damage, and nobody knows what a "New" one deals.
pub fn damage(champion: &str) -> Option<DamageType> {
    match champion {
        _ if champion.contains("New") => None,
        _ if champion.contains("Mage") => Some(DamageType::Ap),
        _ => Some(DamageType::Ad),
    }
}

pub fn team(all: &[(&str, Lane)]) -> Vec<Taken> {
    let taken = |(champion, lane): &(&str, Lane)| Taken {
        champion: champion.to_string(),
        lane: Some(*lane),
    };
    all.iter().map(taken).collect()
}

/// A draft of the middle lane.
pub fn middle(allies: &[(&str, Lane)], enemies: &[(&str, Lane)]) -> Draft {
    Draft {
        lane: Lane::Middle,
        allies: team(allies),
        enemies: team(enemies),
        banned: Vec::new(),
    }
}
